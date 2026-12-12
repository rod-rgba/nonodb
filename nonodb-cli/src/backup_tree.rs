//! Whole-root backup: walks a mixed data root of single LMDB stores and
//! sharded catalogs, copies each environment consistently and writes one
//! manifest tree. Restore/compression are intentionally out of scope.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use nonodb_core::heed::{CompactionOption, EnvFlags, EnvOpenOptions};
use nonodb_core::shard::read_catalog;
use nonodb_core::verify::sha256_file;
use nonodb_core::{Store, MAX_DBS};
use serde_json::{json, Value};

const MANIFEST: &str = "manifest.json";
const INTERNAL_SKIPPED: &[&str] = &[".node/", "lock.mdb"];

#[derive(Default, Clone)]
pub struct Filters {
    pub db: Option<String>,
    pub collection: Option<String>,
}

pub fn run_filtered(
    data_root: &Path,
    out_root: &Path,
    with_sidecars: bool,
    filters: &Filters,
) -> Result<Value, String> {
    if !data_root.is_dir() {
        return Err(format!(
            "data root is not a directory: {}",
            data_root.display()
        ));
    }
    std::fs::create_dir_all(out_root).map_err(|e| e.to_string())?;

    let mut entries = Vec::new();
    let mut failures = Vec::new();
    if data_root.join("data.mdb").is_file() {
        if filters.db.as_deref().is_some_and(|db| db != "default") {
            return Err(format!(
                "no entries matched --db {}",
                filters.db.as_deref().unwrap_or("")
            ));
        }
        match single_entry(
            data_root,
            out_root,
            "default",
            with_sidecars,
            filters.collection.as_deref(),
        ) {
            Ok(entry) => entries.push(entry),
            Err(error) => {
                let _ = std::fs::remove_dir_all(out_root.join("default"));
                failures.push(json!({"kind": "single", "name": "default", "error": error}));
            }
        }
    } else if data_root.join("catalog.json").is_file() {
        let name = data_root
            .file_name()
            .and_then(|name| name.to_str())
            .filter(|name| !name.is_empty())
            .unwrap_or("sharded");
        if filters.db.as_deref().is_some_and(|db| db != name)
            || !sharded_matches(data_root, name, filters.collection.as_deref())?
        {
            return Err("no entries matched the filters".into());
        }
        match sharded_entry(data_root, out_root, name, with_sidecars) {
            Ok(entry) => entries.push(entry),
            Err(error) => {
                let _ = std::fs::remove_dir_all(out_root.join(name));
                failures.push(json!({"kind": "sharded", "name": name, "error": error}));
            }
        }
    } else {
        let mut children: Vec<_> = std::fs::read_dir(data_root)
            .map_err(|e| e.to_string())?
            .filter_map(Result::ok)
            .filter(|entry| entry.file_type().is_ok_and(|ty| ty.is_dir()))
            .collect();
        children.sort_by_key(|entry| entry.file_name());
        for child in children {
            let source = child.path();
            let name = child.file_name().to_string_lossy().into_owned();
            if name == ".node" {
                continue;
            }
            if filters.db.as_deref().is_some_and(|db| db != name) {
                continue;
            }
            if source.join("data.mdb").is_file() {
                match single_entry(
                    &source,
                    out_root,
                    &name,
                    with_sidecars,
                    filters.collection.as_deref(),
                ) {
                    Ok(entry) => entries.push(entry),
                    Err(error) => {
                        let _ = std::fs::remove_dir_all(out_root.join(&name));
                        failures.push(json!({"kind": "single", "name": name, "error": error}));
                    }
                }
            } else if source.join("catalog.json").is_file() {
                if !sharded_matches(&source, &name, filters.collection.as_deref())? {
                    continue;
                }
                match sharded_entry(&source, out_root, &name, with_sidecars) {
                    Ok(entry) => entries.push(entry),
                    Err(error) => {
                        let _ = std::fs::remove_dir_all(out_root.join(&name));
                        failures.push(json!({"kind": "sharded", "name": name, "error": error}));
                    }
                }
            }
        }
    }

    if entries.is_empty() && failures.is_empty() {
        return Err(format!(
            "no entries matched the filters under {}",
            data_root.display()
        ));
    }

    let manifest = json!({
        "version": 1,
        "kind": "nonodb-root-backup",
        "created_at_ms": now_ms(),
        "source": data_root.display().to_string(),
        "entries_total": entries.len() + failures.len(),
        "entries_succeeded": entries.len(),
        "failed_entries": failures.len(),
        "filters": {
            "db": filters.db,
            "collection": filters.collection,
        },
        "internal": {
            "policy": "skipped",
            "skipped": INTERNAL_SKIPPED,
            "note": "Internal metadata directories and lock files are skipped whole by policy; they are never copied partially."
        },
        "entries": entries,
        "failures": failures,
    });
    write_json(&out_root.join(MANIFEST), &manifest)?;
    let total_docs: u64 = manifest["entries"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| entry["documents"].as_u64())
        .sum();
    eprintln!(
        "backup: {} succeeded, {} failed, {} documents -> {}",
        manifest["entries_succeeded"].as_u64().unwrap_or(0),
        manifest["failed_entries"].as_u64().unwrap_or(0),
        total_docs,
        out_root.join(MANIFEST).display()
    );
    if manifest["failed_entries"].as_u64().unwrap_or(0) > 0 {
        return Err(format!(
            "{} backup entries failed: {}; see {}",
            manifest["failed_entries"].as_u64().unwrap_or(0),
            manifest["failures"],
            out_root.join(MANIFEST).display()
        ));
    }
    Ok(manifest)
}

fn sharded_matches(source: &Path, name: &str, collection: Option<&str>) -> Result<bool, String> {
    let Some(collection) = collection else {
        return Ok(true);
    };
    let catalog = read_catalog(source).map_err(|e| e.to_string())?;
    Ok(catalog.collection == collection || name == collection)
}

fn single_entry(
    source: &Path,
    out_root: &Path,
    name: &str,
    with_sidecars: bool,
    collection: Option<&str>,
) -> Result<Value, String> {
    let target = out_root.join(name);
    std::fs::create_dir_all(&target).map_err(|e| e.to_string())?;
    let data = target.join("data.mdb");
    copy_env(source, &data)?;
    let filtered = if let Some(collection) = collection {
        Some(filter_single_collection(&target, collection)?)
    } else {
        None
    };
    let sidecars = copy_sidecars(source, &target, with_sidecars)?;
    let (documents, collections) = match filtered {
        Some(counts) => counts,
        None => count_single(&target)?,
    };
    remove_internal(&target);
    eprintln!(
        "single: {name} ({} collections, {} documents)",
        collections.len(),
        documents
    );
    Ok(json!({
        "kind": "single",
        "name": name,
        "relative_path": name,
        "collection_filter": collection,
        "data_file": "data.mdb",
        "data_size": file_len(&data)?,
        "sha256": sha256_file(&data).map_err(|e| e.to_string())?,
        "documents": documents,
        "document_count": documents,
        "collections": collections,
        "sidecars": sidecars,
        "catalog_version": Value::Null,
        "shards": [],
    }))
}

fn sharded_entry(
    source: &Path,
    out_root: &Path,
    name: &str,
    with_sidecars: bool,
) -> Result<Value, String> {
    let target = out_root.join(name);
    std::fs::create_dir_all(&target).map_err(|e| e.to_string())?;
    let mut catalog = read_catalog(source).map_err(|e| e.to_string())?;
    let catalog_version = catalog.version;
    let catalog_shards: Vec<(usize, String)> = catalog
        .shards
        .iter()
        .map(|shard| (shard.id, shard.path.clone()))
        .collect();
    let collection_root = source;
    let database_root = source.parent().unwrap_or(source);

    // Copy CATALOG.lock whole. It is an empty advisory lock file; its bytes
    // are useful for layout fidelity, never for restoring the lock state.
    let lock_src = source.join("CATALOG.lock");
    let lock_dst = target.join("CATALOG.lock");
    if lock_src.is_file() {
        std::fs::copy(&lock_src, &lock_dst).map_err(|e| e.to_string())?;
    } else {
        std::fs::write(&lock_dst, b"").map_err(|e| e.to_string())?;
    }

    let mut shards = Vec::with_capacity(catalog.shards.len());
    for index in 0..catalog.shards.len() {
        let mut shard_source = catalog.shard_path(database_root, &catalog.shards[index]);
        if !shard_source.join("data.mdb").is_file() {
            let direct = catalog.shard_path(source, &catalog.shards[index]);
            if direct.join("data.mdb").is_file() {
                shard_source = direct;
            }
        }
        let relative = shard_source
            .strip_prefix(collection_root)
            .map(Path::to_path_buf)
            .unwrap_or_else(|_| PathBuf::from(format!("shard-{index:04}")));
        if !shard_source.join("data.mdb").is_file() {
            return Err(format!(
                "missing_shard entry={name} shard={} path={}",
                catalog.shards[index].id,
                shard_source.display()
            ));
        }
        let shard_target = target.join(&relative);
        std::fs::create_dir_all(&shard_target).map_err(|e| e.to_string())?;
        let data = shard_target.join("data.mdb");
        copy_env(&shard_source, &data)?;
        let sidecars = copy_sidecars(&shard_source, &shard_target, with_sidecars)?;
        let documents = count_shard(&shard_target, &catalog.collection)?;
        remove_internal(&shard_target);
        eprintln!(
            "shard: {name}/{} ({} documents)",
            relative.display(),
            documents
        );
        let id = catalog.shards[index].id;
        catalog.shards[index].path = Path::new(name)
            .join(&relative)
            .to_string_lossy()
            .into_owned();
        shards.push(json!({
            "id": id,
            "path": relative.to_string_lossy(),
            "catalog_version": catalog_version,
            "data_file": "data.mdb",
            "data_size": file_len(&data)?,
            "sha256": sha256_file(&data).map_err(|e| e.to_string())?,
            "documents": documents,
            "document_count": documents,
            "sidecars": sidecars,
        }));
    }
    // A concurrent publish/migration must not produce a manifest that claims
    // one catalog version while containing shards from another.
    let final_catalog = read_catalog(source).map_err(|e| {
        format!("catalog_changed entry={name} expected_version={catalog_version} error={e}")
    })?;
    let final_shards: Vec<(usize, String)> = final_catalog
        .shards
        .iter()
        .map(|shard| (shard.id, shard.path.clone()))
        .collect();
    if final_catalog.version != catalog_version || final_shards != catalog_shards {
        return Err(format!(
            "catalog_changed entry={name} expected_version={catalog_version} actual_version={} shards_changed={}",
            final_catalog.version,
            final_shards != catalog_shards
        ));
    }
    let catalog_path = target.join("catalog.json");
    write_json(
        &catalog_path,
        &serde_json::to_value(&catalog).map_err(|e| e.to_string())?,
    )?;
    let copied_catalog = read_catalog(&target).map_err(|e| {
        format!("catalog_mismatch entry={name} expected_version={catalog_version} error={e}")
    })?;
    if copied_catalog.version != catalog_version
        || copied_catalog.shards.len() != catalog_shards.len()
    {
        return Err(format!(
            "catalog_mismatch entry={name} expected_version={catalog_version} actual_version={} expected_shards={} actual_shards={}",
            copied_catalog.version,
            catalog_shards.len(),
            copied_catalog.shards.len()
        ));
    }
    let catalog_sha = sha256_file(&catalog_path).map_err(|e| e.to_string())?;
    let documents: u64 = shards
        .iter()
        .filter_map(|shard| shard["documents"].as_u64())
        .sum();
    eprintln!(
        "sharded: {name} (catalog v{}, {} shards, {} documents)",
        catalog.version,
        shards.len(),
        documents
    );
    Ok(json!({
        "kind": "sharded",
        "name": name,
        "relative_path": name,
        "collection": catalog.collection,
        "catalog": {
            "file": "catalog.json",
            "version": catalog.version,
            "shard_count": shards.len(),
            "sha256": catalog_sha,
        },
        "catalog_lock": {
            "file": "CATALOG.lock",
            "sha256": sha256_file(&lock_dst).map_err(|e| e.to_string())?,
        },
        "catalog_version": catalog.version,
        "documents": documents,
        "document_count": documents,
        "shards": shards,
    }))
}

pub(crate) fn filter_single_collection(
    path: &Path,
    collection: &str,
) -> Result<(u64, Vec<Value>), String> {
    let store = Store::open(path).map_err(|e| e.to_string())?;
    let names = store.collections().map_err(|e| e.to_string())?;
    if !names.iter().any(|name| name == collection) {
        return Err(format!(
            "collection `{collection}` not found in {}",
            path.display()
        ));
    }
    let documents = store
        .collection(collection)
        .map_err(|e| e.to_string())?
        .count(&json!({}))
        .map_err(|e| e.to_string())? as u64;
    for name in names {
        if name != collection {
            store.drop_collection(&name).map_err(|e| e.to_string())?;
        }
    }
    drop(store);
    remove_internal(path);
    Ok((
        documents,
        vec![json!({"name": collection, "documents": documents})],
    ))
}

fn remove_internal(path: &Path) {
    let _ = std::fs::remove_file(path.join("lock.mdb"));
    let _ = std::fs::remove_dir_all(path.join(".node"));
}

fn copy_env(source: &Path, data: &Path) -> Result<(), String> {
    if !source.join("data.mdb").is_file() {
        return Err(format!("missing data.mdb in {}", source.display()));
    }
    if let Some(parent) = data.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let env = unsafe {
        EnvOpenOptions::new()
            .flags(EnvFlags::READ_ONLY)
            .max_dbs(MAX_DBS)
            .open(source)
            .map_err(|e| format!("open {} read-only: {e}", source.display()))?
    };
    let file = env
        .copy_to_file(data, CompactionOption::Enabled)
        .map_err(|e| format!("copy {}: {e}", source.display()))?;
    file.sync_all().map_err(|e| e.to_string())?;
    env.prepare_for_closing().wait();
    Ok(())
}

fn copy_sidecars(source: &Path, target: &Path, with_search: bool) -> Result<Vec<Value>, String> {
    let mut out = Vec::new();
    let seg = source.join("seg");
    if seg.is_dir() {
        copy_tree(&seg, &target.join("seg"), &mut out, target)?;
    }
    for entry in std::fs::read_dir(source).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.file_type().is_ok_and(|ty| ty.is_file())
            && name.starts_with("colproj-")
            && name.ends_with(".bin")
        {
            let dest = target.join(&name);
            std::fs::copy(entry.path(), &dest).map_err(|e| e.to_string())?;
            out.push(json!({
                "path": name,
                "size": file_len(&dest)?,
                "sha256": sha256_file(&dest).map_err(|e| e.to_string())?,
            }));
        }
    }
    if with_search {
        for name in ["search", "vector-ann"] {
            let from = source.join(name);
            if from.is_dir() {
                copy_tree(&from, &target.join(name), &mut out, target)?;
            }
        }
    }
    out.sort_by(|a, b| a["path"].as_str().cmp(&b["path"].as_str()));
    Ok(out)
}

fn copy_tree(
    source: &Path,
    target: &Path,
    manifest: &mut Vec<Value>,
    backup_root: &Path,
) -> Result<(), String> {
    std::fs::create_dir_all(target).map_err(|e| e.to_string())?;
    for entry in std::fs::read_dir(source).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name == ".node" || name == "lock.mdb" {
            continue;
        }
        let from = entry.path();
        let to = target.join(&name);
        let ty = entry.file_type().map_err(|e| e.to_string())?;
        if ty.is_dir() {
            copy_tree(&from, &to, manifest, backup_root)?;
        } else if ty.is_file() {
            std::fs::copy(&from, &to).map_err(|e| e.to_string())?;
            let relative = to
                .strip_prefix(backup_root)
                .unwrap_or(&to)
                .to_string_lossy()
                .into_owned();
            manifest.push(json!({
                "path": relative,
                "size": file_len(&to)?,
                "sha256": sha256_file(&to).map_err(|e| e.to_string())?,
            }));
        }
    }
    Ok(())
}

fn count_single(path: &Path) -> Result<(u64, Vec<Value>), String> {
    let store = Store::open_read_only(path).map_err(|e| e.to_string())?;
    let mut collections = Vec::new();
    let mut total = 0u64;
    for name in store.collections().map_err(|e| e.to_string())? {
        let collection = store.collection(&name).map_err(|e| e.to_string())?;
        let documents = collection.count(&json!({})).map_err(|e| e.to_string())? as u64;
        total = total.saturating_add(documents);
        collections.push(json!({"name": name, "documents": documents}));
    }
    Ok((total, collections))
}

fn count_shard(path: &Path, collection: &str) -> Result<u64, String> {
    let store = Store::open_read_only(path).map_err(|e| e.to_string())?;
    let collection = store.collection(collection).map_err(|e| e.to_string())?;
    Ok(collection.count(&json!({})).map_err(|e| e.to_string())? as u64)
}

fn write_json(path: &Path, value: &Value) -> Result<(), String> {
    let tmp = path.with_extension("json.tmp");
    let raw = serde_json::to_vec_pretty(value).map_err(|e| e.to_string())?;
    std::fs::write(&tmp, raw).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())?;
    Ok(())
}

fn file_len(path: &Path) -> Result<u64, String> {
    std::fs::metadata(path)
        .map(|meta| meta.len())
        .map_err(|e| e.to_string())
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_sources_have_zero_polish_diacritics() {
        let polish = [
            '\u{105}', '\u{107}', '\u{119}', '\u{142}', '\u{144}', '\u{f3}', '\u{15b}', '\u{17a}',
            '\u{17c}', '\u{104}', '\u{106}', '\u{118}', '\u{141}', '\u{143}', '\u{d3}', '\u{15a}',
            '\u{179}', '\u{17b}',
        ];
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut hits = Vec::new();
        for entry in std::fs::read_dir(src).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|extension| extension == "rs") {
                let text = std::fs::read_to_string(&path).unwrap();
                for (line, content) in text.lines().enumerate() {
                    if content.chars().any(|ch| polish.contains(&ch)) {
                        hits.push(format!("{}:{}", path.display(), line + 1));
                    }
                }
            }
        }
        assert!(hits.is_empty(), "Polish diacritics remain: {hits:?}");
    }
}
