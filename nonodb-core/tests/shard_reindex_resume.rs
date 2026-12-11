//! Sharded reindex restart/resume contract.
//!
//! The stop-after failpoint is compiled only with `debug_assertions`; in a
//! release build the failpoint is inert and only the full pass runs.

use nonodb_core::shard::{ShardOptions, ShardedCollection};
use nonodb_core::VectorMetric;
use serde_json::{json, Value};

fn options(shards: usize) -> ShardOptions {
    ShardOptions {
        shards,
        map_size: 64 * 1024 * 1024,
        ..Default::default()
    }
}

fn build(root: &std::path::Path) -> ShardedCollection {
    let c = ShardedCollection::create(root, "docs", options(3)).unwrap();
    for i in 0..30 {
        c.insert_one(json!({
            "_id": format!("doc-{i:03}"),
            "body": "rust database engine",
            "name": "hello",
            "embedding": [1.0, 0.0],
        }))
        .unwrap();
    }
    c.create_text_index("body").unwrap();
    c.create_fuzzy_index("name").unwrap();
    c.create_vector_index("embedding", 2, VectorMetric::Cosine)
        .unwrap();
    c
}

fn per_shard_status(report: &Value) -> Vec<Value> {
    report["per_shard"].as_array().cloned().unwrap_or_default()
}

#[test]
fn sharded_reindex_resumes_after_restart_with_per_shard_progress() {
    let root = tempfile::tempdir().unwrap();
    let c = build(root.path());

    // Interrupt after two shards: the marker must survive the failure.
    std::env::set_var("NONODB_SHARD_REINDEX_STOP_AFTER", "2");
    let error = c.reindex().unwrap_err();
    std::env::remove_var("NONODB_SHARD_REINDEX_STOP_AFTER");
    assert!(
        error.to_string().contains("stopped after shard"),
        "typed interruption: {error}"
    );

    let progress = c.reindex_progress().unwrap().expect("progress marker");
    assert_eq!(progress["shards"], json!(3));
    assert_eq!(
        progress["completed"],
        json!(2),
        "two shards recorded before the restart"
    );
    let statuses = per_shard_status(&progress);
    assert_eq!(statuses.len(), 3, "one row per shard");
    let done: Vec<&Value> = statuses
        .iter()
        .filter(|row| row["status"] == json!("done"))
        .collect();
    let pending: Vec<&Value> = statuses
        .iter()
        .filter(|row| row["status"] == json!("pending"))
        .collect();
    assert_eq!(done.len(), 2);
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0]["shard"], json!(2), "only shard 2 is pending");
    for row in done {
        assert!(
            row["duration_ms"].as_u64().is_some(),
            "per-shard timing recorded: {row}"
        );
        assert!(
            row["reindexed"].as_u64().unwrap() >= 3,
            "per-shard index count recorded: {row}"
        );
    }

    // Restart: the second pass must skip the two finished shards.
    let report = c.reindex().unwrap();
    assert_eq!(report["shards"], json!(3));
    assert_eq!(report["resumed"], json!(true));
    let rows = per_shard_status(&report);
    assert_eq!(rows.len(), 3, "full per-shard evidence after resume");
    assert!(rows.iter().all(|row| row["status"] == json!("done")));
    assert_eq!(
        report["reindexed"].as_u64().unwrap(),
        rows.iter()
            .map(|row| row["reindexed"].as_u64().unwrap())
            .sum::<u64>(),
        "resume must not re-count or double-add shards"
    );

    // A finished rebuild drops the marker, so the next run is a full pass.
    assert!(
        c.reindex_progress().unwrap().is_none(),
        "marker removed on completion"
    );
    let rerun = c.reindex().unwrap();
    assert_eq!(rerun["resumed"], json!(false));

    // Indexes still answer after the resumed rebuild.
    let status = c.search_index_status().unwrap();
    assert_eq!(status.len(), 3);
    assert!(status.iter().all(|shard| shard["text"] == json!(["body"])));

    // Reopen from disk (process restart) and confirm the collection is intact.
    drop(c);
    let reopened = ShardedCollection::open(root.path(), "docs").unwrap();
    assert_eq!(reopened.search_index_status().unwrap().len(), 3);
    assert_eq!(
        reopened.count(&json!({})).unwrap(),
        30,
        "all documents survive the interrupt/resume cycle"
    );
}
