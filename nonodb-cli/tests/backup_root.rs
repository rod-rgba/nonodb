use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use nonodb_core::shard::{ShardOptions, ShardedCollection};
use nonodb_core::{CollectionProfile, Store};
use serde_json::{json, Value};

fn sha256(path: &Path) -> String {
    nonodb_core::verify::sha256_file(path).unwrap()
}

#[test]
fn backup_walks_mixed_root_with_readers_and_hashes_every_shard() {
    let root = tempfile::tempdir().unwrap();
    let out = tempfile::tempdir().unwrap();
    let single_root = root.path().join("app");
    let expected_counts = [("users", 2usize), ("orders", 3), ("events", 4)];
    let single = Store::open(&single_root).unwrap();
    for (name, count) in expected_counts {
        let collection = single
            .create_collection(name, CollectionProfile::Standard)
            .unwrap();
        for index in 0..count {
            collection
                .insert_one(json!({"name": format!("{name}-{index}")}))
                .unwrap();
        }
    }
    let sharded = ShardedCollection::create(
        root.path(),
        "lookup",
        ShardOptions {
            shards: 10,
            map_size: 32 * 1024 * 1024,
            ..Default::default()
        },
    )
    .unwrap();
    for index in 0..25 {
        sharded
            .insert_one(json!({"_id": format!("doc-{index:04}"), "v": index}))
            .unwrap();
    }
    let fake_seg = root.path().join("lookup/shard-0000/seg");
    std::fs::create_dir_all(&fake_seg).unwrap();
    std::fs::write(fake_seg.join("0000000001-0000000002.seg"), b"seg-bytes").unwrap();
    std::fs::write(
        root.path()
            .join("lookup/shard-0000/colproj-deadbeef-0000000000000001.bin"),
        b"projection",
    )
    .unwrap();

    let stop = AtomicBool::new(false);
    let reads = AtomicU64::new(0);
    let status = std::thread::scope(|scope| {
        scope.spawn(|| {
            while !stop.load(Ordering::Relaxed) {
                assert_eq!(
                    single
                        .collection("users")
                        .unwrap()
                        .count(&json!({}))
                        .unwrap(),
                    2
                );
                assert_eq!(sharded.count(&json!({})).unwrap(), 25);
                reads.fetch_add(1, Ordering::Relaxed);
            }
        });
        let child = Command::new(env!("CARGO_BIN_EXE_nonodb-cli"))
            .arg("backup")
            .arg(root.path())
            .arg(out.path())
            .output()
            .unwrap();
        stop.store(true, Ordering::Relaxed);
        assert!(
            child.status.success(),
            "backup failed: stdout={} stderr={}",
            String::from_utf8_lossy(&child.stdout),
            String::from_utf8_lossy(&child.stderr)
        );
        child
    });
    assert!(status.status.success());
    assert!(reads.load(Ordering::Relaxed) > 0);
    for stream in [&status.stdout, &status.stderr] {
        let text = String::from_utf8_lossy(stream);
        assert!(
            !text.chars().any(|ch| {
                matches!(
                    ch,
                    '\u{105}'
                        | '\u{107}'
                        | '\u{119}'
                        | '\u{142}'
                        | '\u{144}'
                        | '\u{243}'
                        | '\u{155}'
                        | '\u{186}'
                        | '\u{188}'
                        | '\u{104}'
                        | '\u{106}'
                        | '\u{87}'
                        | '\u{141}'
                        | '\u{143}'
                        | '\u{211}'
                        | '\u{154}'
                        | '\u{185}'
                        | '\u{191}'
                )
            }),
            "Polish diacritics in CLI output: {text}"
        );
    }

    let manifest: Value =
        serde_json::from_slice(&std::fs::read(out.path().join("manifest.json")).unwrap()).unwrap();
    assert_eq!(manifest["kind"], "nonodb-root-backup");
    assert_eq!(manifest["entries_total"], 2);
    assert_eq!(manifest["failed_entries"], 0);
    assert_eq!(manifest["internal"]["policy"], "skipped");
    let skipped = manifest["internal"]["skipped"].as_array().unwrap();
    assert!(skipped.iter().any(|item| item == ".node/"));
    assert!(skipped.iter().any(|item| item == "lock.mdb"));
    let entries = manifest["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 2);

    let single_entry = entries
        .iter()
        .find(|entry| entry["kind"] == "single")
        .unwrap();
    assert_eq!(single_entry["documents"], 9);
    for (name, count) in expected_counts {
        let collection = single_entry["collections"]
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| entry["name"] == name)
            .unwrap();
        assert_eq!(collection["documents"], count);
    }

    let sharded_entry = entries
        .iter()
        .find(|entry| entry["kind"] == "sharded")
        .unwrap();
    assert_eq!(
        sharded_entry["documents"],
        sharded.count(&json!({})).unwrap()
    );
    assert_eq!(sharded_entry["catalog_version"], 1);
    let copied_catalog = nonodb_core::shard::read_catalog(&out.path().join("lookup")).unwrap();
    assert_eq!(copied_catalog.version, 1);
    assert_eq!(copied_catalog.shards.len(), 10);
    assert!(copied_catalog
        .shards
        .iter()
        .all(|shard| shard.path.starts_with("shard-")));
    assert_eq!(
        sharded_entry["catalog"]["sha256"].as_str().unwrap(),
        sha256(&out.path().join("lookup/catalog.json"))
    );
    let shards = sharded_entry["shards"].as_array().unwrap();
    assert_eq!(shards.len(), 10);
    assert_eq!(
        shards
            .iter()
            .map(|shard| shard["documents"].as_u64().unwrap())
            .sum::<u64>(),
        25
    );
    for shard in shards {
        let path = out
            .path()
            .join("lookup")
            .join(shard["path"].as_str().unwrap())
            .join("data.mdb");
        assert_eq!(
            shard["sha256"].as_str().unwrap(),
            sha256(&path),
            "sha mismatch for {}",
            path.display()
        );
    }
    assert!(out
        .path()
        .join("lookup/shard-0000/seg/0000000001-0000000002.seg")
        .is_file());
    assert!(out
        .path()
        .join("lookup/shard-0000/colproj-deadbeef-0000000000000001.bin")
        .is_file());
    assert!(!out.path().join("lookup/shard-0000/lock.mdb").exists());
    assert!(!out.path().join("lookup/shard-0000/.node").exists());
    drop(sharded);
    drop(single);
}
