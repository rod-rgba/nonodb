//! End-to-end sharded replication contract tests.
//!
//! These run entirely on local roots: a primary data root and a replica data
//! root, exactly the layout the daemon HTTP pull uses for each shard.

use std::path::Path;

use nonodb_core::replication::ReplicationOp;
use nonodb_core::shard::{read_catalog, write_catalog, ShardKey, ShardOptions, ShardedCollection};
use nonodb_core::shard_replication::{
    apply_shard_txns, discover_catalogs, discover_shards, document_change, sharded_health,
    sharded_status, sync_shard_logs, SyncError, SYNC_CATALOG_AHEAD, SYNC_CATALOG_MISMATCH,
    SYNC_PARTIAL_APPLY,
};
use nonodb_core::Store;
use serde_json::json;

const ORIGIN: &str = "node-a";
const SHARDS: usize = 2;

fn close_store(store: Store) {
    let env = store.env().clone();
    drop(store);
    env.prepare_for_closing().wait();
}

fn create_primary(root: &Path) {
    let collection = ShardedCollection::create(
        root,
        "docs",
        ShardOptions {
            shards: SHARDS,
            map_size: 32 * 1024 * 1024,
            settings: Default::default(),
            key: ShardKey::Hash,
        },
    )
    .unwrap();
    collection.close();
}

fn append(root: &Path, shard: usize, round: u64) {
    let locations = discover_shards(root).unwrap();
    let location = locations
        .iter()
        .find(|location| location.shard == shard)
        .unwrap();
    let store = Store::open(&location.path).unwrap();
    let id = format!("s{shard}-r{round}");
    let mut wtxn = store.write_txn().unwrap();
    store
        .append_replication_txn_ops_with_epoch_in(
            &mut wtxn,
            ORIGIN,
            1,
            vec![document_change(
                "docs",
                "insert",
                &id,
                None,
                Some(json!({"_id": id, "round": round})),
            )],
            vec![ReplicationOp::Document { change: 0 }],
        )
        .unwrap();
    wtxn.commit().unwrap();
    close_store(store);
}

fn replica_shard(root: &Path, shard: usize) -> std::path::PathBuf {
    discover_shards(root)
        .unwrap()
        .into_iter()
        .find(|location| location.shard == shard)
        .unwrap()
        .path
}

#[test]
fn full_sync_copies_catalog_topology_and_data() {
    let dir = tempfile::tempdir().unwrap();
    let primary = dir.path().join("primary");
    let replica = dir.path().join("replica");
    std::fs::create_dir_all(&primary).unwrap();
    create_primary(&primary);
    append(&primary, 0, 0);
    append(&primary, 1, 0);

    let report = sync_shard_logs(&primary, &replica, Some(ORIGIN), 1, 100, true).unwrap();
    assert_eq!(report.max_lag_after, 0);
    assert_eq!(report.copied_shards, SHARDS);
    assert!(report.routing_epoch >= 1);
    assert!(report.catalog_version >= 1);
    assert_eq!(discover_shards(&replica).unwrap().len(), SHARDS);
    let source = read_catalog(&primary.join("docs")).unwrap();
    let replicated = read_catalog(&replica.join("docs")).unwrap();
    assert_eq!(source.version, replicated.version);
    assert_eq!(source.routing_epoch, replicated.routing_epoch);
    assert_eq!(source.shards.len(), replicated.shards.len());
}

#[test]
fn incremental_sync_is_idempotent_and_reconnect_safe() {
    let dir = tempfile::tempdir().unwrap();
    let primary = dir.path().join("primary");
    let replica = dir.path().join("replica");
    std::fs::create_dir_all(&primary).unwrap();
    create_primary(&primary);
    append(&primary, 0, 0);
    append(&primary, 1, 0);
    sync_shard_logs(&primary, &replica, Some(ORIGIN), 1, 100, true).unwrap();

    append(&primary, 0, 1);
    append(&primary, 1, 1);
    let first = sync_shard_logs(&primary, &replica, Some(ORIGIN), 1, 100, false).unwrap();
    assert_eq!(first.applied_transactions, 2);
    assert_eq!(first.max_lag_after, 0);
    assert!(!first.partial);

    // Reconnect: replaying the same source is a no-op, not a duplicate write.
    let second = sync_shard_logs(&primary, &replica, Some(ORIGIN), 1, 100, false).unwrap();
    assert_eq!(second.applied_transactions, 0);
    assert_eq!(second.max_lag_after, 0);
    assert!(second.catalogs.is_empty());

    // Overlapping batch replay at the shard helper is also idempotent.
    let source_path = replica_shard(&primary, 0);
    let source = Store::open(&source_path).unwrap();
    let txns = source.replication_after(0, 100).unwrap();
    close_store(source);
    let replica_path = replica_shard(&replica, 0);
    let applied = apply_shard_txns(&replica_path, ORIGIN, 1, &txns).unwrap();
    assert_eq!(applied, 0);
}

#[test]
fn interrupted_shard_bootstrap_is_redone_on_reconnect() {
    let dir = tempfile::tempdir().unwrap();
    let primary = dir.path().join("primary");
    let replica = dir.path().join("replica");
    std::fs::create_dir_all(&primary).unwrap();
    create_primary(&primary);
    append(&primary, 0, 0);
    append(&primary, 1, 0);
    sync_shard_logs(&primary, &replica, Some(ORIGIN), 1, 100, true).unwrap();

    // Simulate a bootstrap killed after writing the marker: the directory is
    // incomplete and must be redone, not resumed from a partial environment.
    let broken = replica_shard(&replica, 0);
    std::fs::write(broken.join(".bootstrap-incomplete"), b"copying").unwrap();
    std::fs::remove_file(broken.join("data.mdb")).unwrap();
    append(&primary, 0, 1);

    let report = sync_shard_logs(&primary, &replica, Some(ORIGIN), 1, 100, false).unwrap();
    assert!(report.copied_shards >= 1);
    assert!(!broken.join(".bootstrap-incomplete").exists());
    let store = Store::open(&broken).unwrap();
    let applied = store.replication_applied(ORIGIN).unwrap();
    close_store(store);
    assert_eq!(applied, 2);
}

#[test]
fn catalog_ahead_and_topology_mismatch_are_typed_errors() {
    let dir = tempfile::tempdir().unwrap();
    let primary = dir.path().join("primary");
    let replica = dir.path().join("replica");
    std::fs::create_dir_all(&primary).unwrap();
    create_primary(&primary);
    append(&primary, 0, 0);
    sync_shard_logs(&primary, &replica, Some(ORIGIN), 1, 100, true).unwrap();

    let replica_catalog_root = replica.join("docs");
    let source = read_catalog(&primary.join("docs")).unwrap();
    let mut local = read_catalog(&replica_catalog_root).unwrap();
    local.version = source.version + 10;
    write_catalog(&replica_catalog_root, &local).unwrap();
    let error = sync_shard_logs(&primary, &replica, Some(ORIGIN), 1, 100, false).unwrap_err();
    assert_eq!(error.code, SYNC_CATALOG_AHEAD);
    assert_eq!(error.catalog_version, Some(local.version));
    assert!(!error.is_partial());

    // Same catalog version but a different routing map is a mismatch.
    local.version = source.version;
    local.routing_epoch = source.routing_epoch + 1;
    write_catalog(&replica_catalog_root, &local).unwrap();
    append(&primary, 0, 1);
    let error = sync_shard_logs(&primary, &replica, Some(ORIGIN), 1, 100, false).unwrap_err();
    assert_eq!(error.code, SYNC_CATALOG_MISMATCH);
    assert_eq!(error.routing_epoch, Some(source.routing_epoch));
}

#[test]
fn partial_apply_is_reported_instead_of_silent_success() {
    let dir = tempfile::tempdir().unwrap();
    let primary = dir.path().join("primary");
    let replica = dir.path().join("replica");
    std::fs::create_dir_all(&primary).unwrap();
    create_primary(&primary);
    append(&primary, 0, 0);
    append(&primary, 1, 0);
    sync_shard_logs(&primary, &replica, Some(ORIGIN), 1, 100, true).unwrap();

    append(&primary, 0, 1);
    append(&primary, 1, 1);
    // Corrupt the second shard cursor: it claims to be ahead of the source.
    let bad = replica_shard(&replica, 1);
    let store = Store::open(&bad).unwrap();
    store.set_replication_state(ORIGIN, 500, 500, 1).unwrap();
    close_store(store);

    let error = sync_shard_logs(&primary, &replica, Some(ORIGIN), 1, 100, false).unwrap_err();
    assert_eq!(error.code, SYNC_PARTIAL_APPLY);
    assert!(error.to_json()["partial"].as_bool().unwrap());
    let report = *error.partial_report.expect("partial report attached");
    assert!(report.partial);
    assert!(report.applied_transactions >= 1);
}

#[test]
fn status_and_health_show_missing_shards_and_index_status() {
    let dir = tempfile::tempdir().unwrap();
    let primary = dir.path().join("primary");
    let replica = dir.path().join("replica");
    std::fs::create_dir_all(&primary).unwrap();
    create_primary(&primary);
    append(&primary, 0, 0);
    append(&primary, 1, 0);
    sync_shard_logs(&primary, &replica, Some(ORIGIN), 1, 100, true).unwrap();

    let status = sharded_status(&replica, false, Some(ORIGIN)).unwrap();
    assert_eq!(status.len(), 1);
    assert_eq!(status[0].shard_count, SHARDS);
    assert_eq!(status[0].shards.len(), SHARDS);
    assert!(status[0].caught_up);
    assert!(!status[0].degraded);
    assert_eq!(
        status[0].catalog_version,
        status[0].shards[0].catalog_version
    );
    assert_eq!(status[0].routing_epoch, status[0].shards[0].routing_epoch);
    assert!(status[0]
        .indexes
        .iter()
        .all(|index| index.shard_total == SHARDS));

    // Remove one replica shard environment: health/status must say degraded.
    let missing = replica_shard(&replica, 1);
    std::fs::remove_dir_all(&missing).unwrap();
    let health = sharded_health(&replica).unwrap();
    assert_eq!(health.len(), 1);
    assert!(health[0].degraded);
    assert_eq!(health[0].missing_shards, 1);
    let status = sharded_status(&replica, false, Some(ORIGIN)).unwrap();
    assert_eq!(status[0].missing_shards, 1);
    assert_eq!(
        status[0]
            .shards
            .iter()
            .filter(|shard| !shard.replica_present)
            .count(),
        1
    );
    assert!(!status[0].caught_up);
}

#[test]
fn catalog_discovery_reports_routing_epoch_and_version() {
    let dir = tempfile::tempdir().unwrap();
    create_primary(dir.path());
    let catalogs = discover_catalogs(dir.path()).unwrap();
    assert_eq!(catalogs.len(), 1);
    assert_eq!(catalogs[0].collection_root, dir.path().join("docs"));
    assert_eq!(catalogs[0].catalog.routing_epoch, 1);
    assert!(catalogs[0].catalog.version >= 1);
    assert_eq!(catalogs[0].catalog.shards.len(), SHARDS);
}

#[test]
fn sync_error_display_and_json_keep_the_code() {
    let error = SyncError::gap("default/docs/0", "missing seq 4");
    assert!(error.to_string().contains("replication_gap"));
    assert_eq!(error.to_json()["code"], "replication_gap");
    assert_eq!(error.to_json()["partial"], false);
}
