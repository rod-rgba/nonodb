//! All-or-nothing restore of a whole-root backup produced by `backup_tree`.
//!
//! The manifest is validated completely before the target is touched. Files
//! are staged under the target and swapped in only after every selected entry
//! has been copied successfully.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use nonodb_core::verify::sha256_file;
use serde_json::Value;

const MANIFEST: &str = "manifest.json";

pub fn is_root_image(image: &Path) -> bool {
    let raw = match std::fs::read(image.join(MANIFEST)) {
        Ok(raw) => raw,
        Err(_) => return false,
    };
    let manifest: Value = match serde_json::from_slice(&raw) {
        Ok(manifest) => manifest,
        Err(_) => return false,
    };
    manifest.get("kind").and_then(Value::as_str) == Some("nonodb-root-backup")
}

struct Artifact {
    entry: String,
    shard: Option<String>,
    relative: PathBuf,
    source: PathBuf,
    size: Option<u64>,
    sha256: String,
}

struct SelectedEntry {
    name: String,
    artifacts: Vec<Artifact>,
    documents: u64,
}

pub fn run(image: &Path, root: &Path, force: bool, only: &[String]) -> Result<(), String> {
    let manifest_path = image.join(MANIFEST);
    let raw = std::fs::read(&manifest_path).map_err(|e| {
        format!(
            "manifest_invalid path={} error={e}",
            manifest_path.display()
        )
    })?;
    let manifest: Value = serde_json::from_slice(&raw).map_err(|e| {
        format!(
            "manifest_invalid path={} error={e}",
            manifest_path.display()
        )
    })?;

    if manifest.get("kind").and_then(Value::as_str) != Some("nonodb-root-backup") {
        return Err(format!(
            "manifest_invalid path={} error=not a whole-root backup",
            manifest_path.display()
        ));
    }
    if manifest.get("version").and_then(Value::as_u64) != Some(1) {
        return Err(format!(
            "manifest_invalid path={} error=unsupported version",
            manifest_path.display()
        ));
    }
    if manifest
        .get("failed_entries")
        .and_then(Value::as_u64)
        .unwrap_or(0)
        != 0
    {
        return Err(format!(
            "manifest_invalid path={} error=backup contains failed entries",
            manifest_path.display()
        ));
    }

    let entries = manifest
        .get("entries")
        .and_then(Value::as_array)
        .ok_or_else(|| "manifest_invalid error=entries is not an array".to_string())?;

    let mut selected = select_entries(entries, only)?;
    if selected.is_empty() {
        return Err("manifest_invalid error=no entries selected".into());
    }

    for entry in &mut selected {
        validate_sources(image, entry)?;
    }

    let target_state = compare_target(root, &selected)?;
    if target_state.changed_files > 0 {
        for entry in &target_state.changed_entries {
            if root.join(entry).exists() && !force {
                return Err(format!(
                    "target_exists entry={entry} changed_files={} use --force",
                    target_state.changed_files
                ));
            }
        }
    }

    let restore_entries: Vec<&SelectedEntry> = selected
        .iter()
        .filter(|entry| target_state.changed_entries.contains(&entry.name))
        .collect();

    if restore_entries.is_empty() {
        eprintln!(
            "restore: {} entries, {} documents, 0 changed files, 0 bytes -> {}",
            selected.len(),
            selected.iter().map(|entry| entry.documents).sum::<u64>(),
            root.display()
        );
        return Ok(());
    }

    let staging = staging_dir(root)?;
    if let Err(error) = stage_entries(image, &staging, &restore_entries) {
        let _ = std::fs::remove_dir_all(&staging);
        return Err(error);
    }
    if let Err(error) = swap_entries(root, &staging, &restore_entries) {
        let _ = std::fs::remove_dir_all(&staging);
        return Err(error);
    }
    let _ = std::fs::remove_dir_all(&staging);

    eprintln!(
        "restore: {} entries, {} documents, {} changed files, {} bytes -> {}",
        selected.len(),
        selected.iter().map(|entry| entry.documents).sum::<u64>(),
        target_state.changed_files,
        target_state.changed_bytes,
        root.display()
    );
    Ok(())
}

fn select_entries(entries: &[Value], only: &[String]) -> Result<Vec<SelectedEntry>, String> {
    let wanted: BTreeSet<&str> = only.iter().map(String::as_str).collect();
    let mut found = BTreeSet::new();
    let mut selected = Vec::new();
    let mut names = BTreeSet::new();

    for entry in entries {
        let name = entry
            .get("name")
            .and_then(Value::as_str)
            .ok_or_else(|| "manifest_invalid error=entry has no name".to_string())?;
        safe_component(name)
            .map_err(|error| format!("manifest_invalid entry={name} error={error}"))?;
        if !names.insert(name.to_string()) {
            return Err(format!(
                "manifest_invalid entry={name} error=duplicate entry"
            ));
        }
        let relative = entry
            .get("relative_path")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("manifest_invalid entry={name} error=no relative_path"))?;
        if relative != name {
            return Err(format!(
                "manifest_invalid entry={name} error=relative_path {relative:?} does not match name"
            ));
        }
        if !wanted.is_empty() && !wanted.contains(name) {
            continue;
        }
        found.insert(name.to_string());
        let kind = entry
            .get("kind")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("manifest_invalid entry={name} error=no kind"))?;
        let documents = entry
            .get("documents")
            .and_then(Value::as_u64)
            .ok_or_else(|| format!("manifest_invalid entry={name} error=no documents"))?;
        let artifacts = match kind {
            "single" => single_artifacts(name, entry)?,
            "sharded" => sharded_artifacts(name, entry)?,
            other => {
                return Err(format!(
                    "manifest_invalid entry={name} error=unknown kind {other:?}"
                ))
            }
        };
        selected.push(SelectedEntry {
            name: name.to_string(),
            artifacts,
            documents,
        });
    }

    for name in &wanted {
        if !found.contains(*name) {
            return Err(format!("manifest_invalid error=unknown entry {name:?}"));
        }
    }
    Ok(selected)
}

fn single_artifacts(name: &str, entry: &Value) -> Result<Vec<Artifact>, String> {
    let mut artifacts = vec![Artifact {
        entry: name.to_string(),
        shard: None,
        relative: PathBuf::from("data.mdb"),
        source: PathBuf::from(name).join("data.mdb"),
        size: entry.get("data_size").and_then(Value::as_u64),
        sha256: entry
            .get("sha256")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("manifest_invalid entry={name} error=no data sha256"))?
            .to_string(),
    }];
    push_sidecars(name, None, entry, &mut artifacts)?;
    Ok(artifacts)
}

fn sharded_artifacts(name: &str, entry: &Value) -> Result<Vec<Artifact>, String> {
    let catalog = entry
        .get("catalog")
        .ok_or_else(|| format!("manifest_invalid entry={name} error=no catalog"))?;
    let lock = entry
        .get("catalog_lock")
        .ok_or_else(|| format!("manifest_invalid entry={name} error=no catalog_lock"))?;
    let mut artifacts = vec![
        Artifact {
            entry: name.to_string(),
            shard: None,
            relative: PathBuf::from("catalog.json"),
            source: PathBuf::from(name).join("catalog.json"),
            size: None,
            sha256: catalog
                .get("sha256")
                .and_then(Value::as_str)
                .ok_or_else(|| format!("manifest_invalid entry={name} error=no catalog sha256"))?
                .to_string(),
        },
        Artifact {
            entry: name.to_string(),
            shard: None,
            relative: PathBuf::from("CATALOG.lock"),
            source: PathBuf::from(name).join("CATALOG.lock"),
            size: None,
            sha256: lock
                .get("sha256")
                .and_then(Value::as_str)
                .ok_or_else(|| format!("manifest_invalid entry={name} error=no lock sha256"))?
                .to_string(),
        },
    ];

    let shards = entry
        .get("shards")
        .and_then(Value::as_array)
        .ok_or_else(|| format!("manifest_invalid entry={name} error=no shards"))?;
    if shards.is_empty() {
        return Err(format!("manifest_invalid entry={name} error=no shards"));
    }
    let mut paths = BTreeSet::new();
    for shard in shards {
        let path = shard
            .get("path")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("manifest_invalid entry={name} error=shard has no path"))?;
        let relative = safe_relative(path)
            .map_err(|error| format!("manifest_invalid entry={name} shard={path} error={error}"))?;
        if !paths.insert(relative.clone()) {
            return Err(format!(
                "manifest_invalid entry={name} shard={path} error=duplicate shard path"
            ));
        }
        let shard_name = path.to_string();
        artifacts.push(Artifact {
            entry: name.to_string(),
            shard: Some(shard_name.clone()),
            relative: relative.join("data.mdb"),
            source: PathBuf::from(name).join(&relative).join("data.mdb"),
            size: shard.get("data_size").and_then(Value::as_u64),
            sha256: shard
                .get("sha256")
                .and_then(Value::as_str)
                .ok_or_else(|| {
                    format!("manifest_invalid entry={name} shard={path} error=no data sha256")
                })?
                .to_string(),
        });
        push_sidecars(name, Some(&shard_name), shard, &mut artifacts)?;
    }
    Ok(artifacts)
}

fn push_sidecars(
    name: &str,
    shard: Option<&str>,
    value: &Value,
    artifacts: &mut Vec<Artifact>,
) -> Result<(), String> {
    let Some(sidecars) = value.get("sidecars").and_then(Value::as_array) else {
        return Ok(());
    };
    for sidecar in sidecars {
        let path = sidecar
            .get("path")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("manifest_invalid entry={name} error=sidecar has no path"))?;
        let relative = safe_relative(path).map_err(|error| {
            format!(
                "manifest_invalid entry={name}{} error={error}",
                shard
                    .map(|shard| format!(" shard={shard}"))
                    .unwrap_or_default()
            )
        })?;
        let (source, relative) = match shard {
            Some(shard) => {
                let shard = safe_relative(shard).map_err(|error| {
                    format!("manifest_invalid entry={name} shard={shard} error={error}")
                })?;
                (
                    PathBuf::from(name).join(&shard).join(&relative),
                    shard.join(&relative),
                )
            }
            None => (PathBuf::from(name).join(&relative), relative),
        };
        artifacts.push(Artifact {
            entry: name.to_string(),
            shard: shard.map(str::to_string),
            relative,
            source,
            size: sidecar.get("size").and_then(Value::as_u64),
            sha256: sidecar
                .get("sha256")
                .and_then(Value::as_str)
                .ok_or_else(|| {
                    format!(
                        "manifest_invalid entry={name}{} error=sidecar has no sha256",
                        shard
                            .map(|shard| format!(" shard={shard}"))
                            .unwrap_or_default()
                    )
                })?
                .to_string(),
        });
    }
    Ok(())
}

fn validate_sources(image: &Path, entry: &SelectedEntry) -> Result<(), String> {
    for artifact in &entry.artifacts {
        let path = image.join(&artifact.source);
        let label = label(artifact);
        let metadata = std::fs::metadata(&path).map_err(|_| {
            format!(
                "missing_artifact {label} path={}",
                artifact.relative.display()
            )
        })?;
        if !metadata.is_file() {
            return Err(format!(
                "missing_artifact {label} path={} error=not a file",
                artifact.relative.display()
            ));
        }
        if let Some(size) = artifact.size {
            if metadata.len() != size {
                return Err(format!(
                    "size_mismatch {label} path={} expected={size} actual={}",
                    artifact.relative.display(),
                    metadata.len()
                ));
            }
        }
        let actual = sha256_file(&path).map_err(|e| {
            format!(
                "hash_error {label} path={} error={e}",
                artifact.relative.display()
            )
        })?;
        if actual != artifact.sha256 {
            return Err(format!(
                "hash_mismatch {label} path={} expected={} actual={actual}",
                artifact.relative.display(),
                artifact.sha256
            ));
        }
    }
    Ok(())
}

struct TargetState {
    changed_files: u64,
    changed_bytes: u64,
    changed_entries: BTreeSet<String>,
}

fn compare_target(root: &Path, entries: &[SelectedEntry]) -> Result<TargetState, String> {
    let mut changed = BTreeMap::<String, (u64, u64)>::new();
    for entry in entries {
        let mut files = 0u64;
        let mut bytes = 0u64;
        for artifact in &entry.artifacts {
            let target = root.join(&entry.name).join(&artifact.relative);
            let metadata = match std::fs::metadata(&target) {
                Ok(metadata) if metadata.is_file() => metadata,
                _ => {
                    files += 1;
                    bytes = bytes.saturating_add(artifact.size.unwrap_or(0));
                    continue;
                }
            };
            let size_matches = artifact.size.is_none_or(|size| metadata.len() == size);
            if size_matches {
                let actual = sha256_file(&target).map_err(|e| {
                    format!(
                        "target_read_error entry={} path={} error={e}",
                        entry.name,
                        artifact.relative.display()
                    )
                })?;
                if actual == artifact.sha256 {
                    continue;
                }
            }
            files += 1;
            bytes = bytes.saturating_add(artifact.size.unwrap_or(metadata.len()));
        }
        if files > 0 {
            changed.insert(entry.name.clone(), (files, bytes));
        }
    }
    let changed_files = changed.values().map(|(files, _)| files).sum();
    let changed_bytes = changed.values().map(|(_, bytes)| bytes).sum();
    Ok(TargetState {
        changed_files,
        changed_bytes,
        changed_entries: changed.into_keys().collect(),
    })
}

fn staging_dir(root: &Path) -> Result<PathBuf, String> {
    std::fs::create_dir_all(root)
        .map_err(|e| format!("target_write_error path={} error={e}", root.display()))?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let path = root.join(format!(".restore-staging-{}-{stamp}", std::process::id()));
    std::fs::create_dir(&path)
        .map_err(|e| format!("target_write_error path={} error={e}", path.display()))?;
    Ok(path)
}

fn stage_entries(image: &Path, staging: &Path, entries: &[&SelectedEntry]) -> Result<(), String> {
    for entry in entries {
        let target = staging.join(&entry.name);
        std::fs::create_dir_all(&target)
            .map_err(|e| format!("target_write_error path={} error={e}", target.display()))?;
        for artifact in &entry.artifacts {
            let from = image.join(&artifact.source);
            let to = target.join(&artifact.relative);
            if let Some(parent) = to.parent() {
                std::fs::create_dir_all(parent).map_err(|e| {
                    format!("target_write_error path={} error={e}", parent.display())
                })?;
            }
            std::fs::copy(&from, &to).map_err(|e| {
                format!(
                    "copy_error {} path={} error={e}",
                    label(artifact),
                    artifact.relative.display()
                )
            })?;
        }
    }
    Ok(())
}

fn swap_entries(root: &Path, staging: &Path, entries: &[&SelectedEntry]) -> Result<(), String> {
    let mut applied: Vec<(String, Option<PathBuf>)> = Vec::new();
    for entry in entries {
        let staged = staging.join(&entry.name);
        let target = root.join(&entry.name);
        let old = if target.exists() {
            let old = staging.join(format!("old-{}", entry.name));
            if let Err(error) = std::fs::rename(&target, &old) {
                rollback(root, &applied);
                return Err(format!(
                    "swap_error entry={} path={} error={error}",
                    entry.name,
                    target.display()
                ));
            }
            Some(old)
        } else {
            None
        };
        if let Err(error) = std::fs::rename(&staged, &target) {
            if let Some(old) = &old {
                let _ = std::fs::rename(old, &target);
            }
            rollback(root, &applied);
            return Err(format!(
                "swap_error entry={} path={} error={error}",
                entry.name,
                target.display()
            ));
        }
        applied.push((entry.name.clone(), old));
    }
    for (_, old) in applied {
        if let Some(old) = old {
            let _ = std::fs::remove_dir_all(old);
        }
    }
    Ok(())
}

fn rollback(root: &Path, applied: &[(String, Option<PathBuf>)]) {
    for (name, old) in applied.iter().rev() {
        let target = root.join(name);
        let _ = std::fs::remove_dir_all(&target);
        if let Some(old) = old {
            let _ = std::fs::rename(old, &target);
        }
    }
}

fn label(artifact: &Artifact) -> String {
    match &artifact.shard {
        Some(shard) => format!("entry={} shard={}", artifact.entry, shard),
        None => format!("entry={}", artifact.entry),
    }
}

fn safe_component(name: &str) -> Result<(), String> {
    if name.is_empty() || name == "." || name == ".." || name.contains('/') || name.contains('\\') {
        return Err(format!("unsafe name {name:?}"));
    }
    Ok(())
}

fn safe_relative(raw: &str) -> Result<PathBuf, String> {
    let path = Path::new(raw);
    if raw.is_empty() {
        return Err("empty path".into());
    }
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => out.push(part),
            _ => return Err(format!("unsafe path {raw:?}")),
        }
    }
    if out.as_os_str().is_empty() {
        return Err(format!("unsafe path {raw:?}"));
    }
    Ok(out)
}
