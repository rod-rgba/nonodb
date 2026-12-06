//! Appendix B parity driver.
//!
//! This is deliberately one table-driven file rather than a framework. Each
//! supported row runs the same operation against a single columnar collection
//! and a 3-shard columnar collection seeded with identical documents and
//! compares the JSON result. Unsupported API names are checked against the
//! exact typed error builder used by the daemon preflight path.
use crate::protocol::Request;
use crate::sharding::{unsupported_for_op, unsupported_op_error};
use nonodb_core::shard::{ShardOptions, ShardedCollection};
use nonodb_core::{Collection, CollectionProfile, FindQuery, IndexSpec, Store};
use serde_json::{json, Value};

type PairFn = fn(&Collection<'_>, &ShardedCollection) -> Value;

struct Case {
    id: &'static str,
    run: PairFn,
}

fn canonical(value: &Value) -> Value {
    match value {
        Value::Number(number) => number
            .as_f64()
            .and_then(serde_json::Number::from_f64)
            .map(Value::Number)
            .unwrap_or(Value::Null),
        Value::Array(items) => Value::Array(items.iter().map(canonical).collect()),
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(key, value)| (key.clone(), canonical(value)))
                .collect(),
        ),
        other => other.clone(),
    }
}

fn seeded_doc(i: usize) -> Value {
    json!({
        "_id": format!("d{i:04}"),
        "g": format!("g{:02}", i % 20),
        "status": if i % 2 == 0 { "paid" } else { "other" },
        "v": i,
    })
}

fn open_pair() -> (tempfile::TempDir, Collection<'static>, ShardedCollection) {
    let dir = tempfile::tempdir().unwrap();
    let store: &'static Store = Box::leak(Box::new(Store::open(dir.path().join("single")).unwrap()));
    let single = store
        .create_columnar_collection("docs", &nonodb_core::columnar::Settings::default())
        .unwrap();
    let sharded = ShardedCollection::create(
        &dir.path().join("sharded"),
        "docs",
        ShardOptions {
            shards: 3,
            map_size: 64 * 1024 * 1024,
            ..Default::default()
        },
    )
    .unwrap();
    for i in 0..120 {
        let doc = seeded_doc(i);
        single.insert_one(doc.clone()).unwrap();
        sharded.insert_one(doc).unwrap();
    }
    let _ = store;
    (dir, single, sharded)
}

fn find_by_id(single: &Collection<'_>, sharded: &ShardedCollection) -> Value {
    json!({
        "single": single.find_by_key("d0007").unwrap(),
        "sharded": sharded.find_by_key("d0007").unwrap(),
    })
}

fn find_limited(single: &Collection<'_>, sharded: &ShardedCollection) -> Value {
    let query = FindQuery {
        filter: json!({"status": "paid"}),
        sort: vec![("v".into(), -1)],
        skip: 3,
        limit: Some(7),
        ..Default::default()
    };
    json!({
        "single": single.find(&query).unwrap(),
        "sharded": sharded.find(&query).unwrap(),
    })
}

fn count_all(single: &Collection<'_>, sharded: &ShardedCollection) -> Value {
    json!({
        "single": single.count(&json!({})).unwrap(),
        "sharded": sharded.count(&json!({})).unwrap(),
    })
}

fn update_exact(single: &Collection<'_>, sharded: &ShardedCollection) -> Value {
    json!({
        "single": single.update(&json!({"_id": "d0011"}), &json!({"$set": {"v": 9001}}), false).unwrap(),
        "sharded": sharded.update(&json!({"_id": "d0011"}), &json!({"$set": {"v": 9001}}), false).unwrap(),
    })
}

fn delete_exact(single: &Collection<'_>, sharded: &ShardedCollection) -> Value {
    json!({
        "single": single.delete(&json!({"_id": "d0012"}), false).unwrap(),
        "sharded": sharded.delete(&json!({"_id": "d0012"}), false).unwrap(),
    })
}

fn aggregate_group(single: &Collection<'_>, sharded: &ShardedCollection) -> Value {
    std::env::set_var("NONODB_AGGREGATE_ALLOW_SCAN", "1");
    let pipeline = [
        json!({"$match": {}}),
        json!({"$group": {"_id": "$status", "n": {"$sum": 1}, "total": {"$sum": "$v"}}}),
        json!({"$sort": {"_id": 1}}),
    ];
    json!({
        "single": single.aggregate(&pipeline).unwrap(),
        "sharded": sharded.aggregate(&pipeline).unwrap(),
    })
}

fn index_roundtrip(single: &Collection<'_>, sharded: &ShardedCollection) -> Value {
    let spec = IndexSpec {
        fields: vec!["g".into()],
        name: String::new(),
        directions: Vec::new(),
        unique: false,
        sparse: false,
        partial_filter_expression: None,
        include: Vec::new(),
        geo: false,
    };
    single.create_index("g", false).unwrap();
    sharded.create_index(&spec).unwrap();
    let mut single_listed: Vec<_> = single.list_indexes().unwrap().into_iter().map(|(n, _)| n).collect();
    let mut sharded_listed: Vec<_> = sharded.list_indexes().unwrap().into_iter().map(|(n, _)| n).collect();
    single_listed.sort();
    sharded_listed.sort();
    let listed = json!({
        "single": single_listed,
        "sharded": sharded_listed,
    });
    single.drop_index("g").unwrap();
    sharded.drop_index("g").unwrap();
    listed
}

const SUPPORTED: &[Case] = &[
    Case { id: "s01-003", run: find_by_id },
    Case { id: "s01-004", run: find_by_id },
    Case { id: "s01-005", run: update_exact },
    Case { id: "s01-007", run: delete_exact },
    Case { id: "s01-008", run: count_all },
    Case { id: "s02-004", run: find_limited },
    Case { id: "s03-001", run: aggregate_group },
    Case { id: "s04-001", run: index_roundtrip },
    Case { id: "s04-002", run: index_roundtrip },
    Case { id: "s04-003", run: index_roundtrip },
    Case { id: "s04-004", run: index_roundtrip },
    Case { id: "s04-021", run: index_roundtrip },
];

#[test]
fn appendix_b_supported_table_matches_single_and_sharded_json() {
    let (_dir, single, sharded) = open_pair();
    for case in SUPPORTED {
        let out = (case.run)(&single, &sharded);
        assert_eq!(
            canonical(&out["single"]),
            canonical(&out["sharded"]),
            "{} parity mismatch: {out}",
            case.id
        );
    }
}

#[test]
fn appendix_b_unsupported_table_returns_exact_typed_error_prefix() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let plan = crate::sharding::ValidatedShardedCreate {
        shards: 3,
        shard_key: nonodb_core::shard::ShardKey::Hash,
        map_size: 64 * 1024 * 1024,
        profile: CollectionProfile::Columnar,
    };
    crate::sharding::create_sharded(&store, "docs", &plan, Default::default()).unwrap();
    let catalog = store.sharded_catalog("docs").unwrap().unwrap();

    let unsupported = [
        "batch", "find_and_modify", "write_batch", "lookup", "explain_lookup",
        "explain", "cursor_aggregate", "watch", "sql", "explain_sql",
        "create_text_index", "drop_text_index", "list_text_indexes",
        "create_fuzzy_index", "drop_fuzzy_index", "list_fuzzy_indexes",
        "create_vector_index", "drop_vector_index", "list_vector_indexes",
        "vector_search", "search", "search_all", "fuzzy", "hybrid_search",
        "reindex", "index_status", "history", "get_version",
        "set_collection_history", "get_collection_history",
        "set_collection_ttl", "set_collection_ttl_after", "get_collection_ttl",
        "backfill_collection_ttl", "retain_timeseries", "set_collection_events",
        "get_collection_events", "create_subscription", "renew_subscription",
        "delete_subscription", "list_subscriptions", "create_webhook",
        "delete_webhook", "list_webhooks", "list_webhook_deliveries",
        "retry_webhook_delivery", "create_stream", "drop_stream", "get_stream",
        "list_streams", "create_stream_group", "reset_stream_group",
        "delete_stream_group", "stream_stats", "commit_stream_group",
        "claim_stream_group", "nack_stream_group", "stream_dead",
        "retry_stream_dead", "prune_stream", "drop_stream_dead",
        "set_graph", "drop_graph", "get_graph", "reindex_graph",
        "graph_rebuild_status", "cancel_graph_rebuild", "start_graph_job",
        "graph_job_status", "graph_job_result", "cancel_graph_job",
        "export_graph_job", "traverse", "shortest_path", "all_shortest_paths",
        "graph_match", "graph_algorithm", "neighbors", "cypher",
    ];
    for op in unsupported {
        assert!(unsupported_for_op(op).is_some(), "{op} must be guarded");
        let error = unsupported_op_error(op, &catalog);
        assert!(
            error.message.starts_with(&format!("sharded: {op} not supported")),
            "{op}: {}",
            error.message
        );
    }

    let _ = serde_json::from_value::<Request>(json!({"op": "find", "coll": "docs"}));
}
