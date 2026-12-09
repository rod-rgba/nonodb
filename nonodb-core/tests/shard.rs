use nonodb_core::shard::{ShardOptions, ShardedCollection};
use nonodb_core::{CollectionProfile, Error, FindQuery, IndexSpec, Store};
use serde_json::{json, Value};

fn options(shards: usize) -> ShardOptions {
    ShardOptions {
        shards,
        map_size: 64 * 1024 * 1024,
        ..Default::default()
    }
}

fn doc(id: &str, value: i64) -> Value {
    json!({"_id": id, "v": value, "nested": {"n": value % 7}})
}

#[test]
fn sharded_point_ops_and_scatter_find() {
    let root = tempfile::tempdir().unwrap();
    let docs = ShardedCollection::create(root.path(), "docs", options(3)).unwrap();
    assert_eq!(docs.shard_count(), 3);

    for index in 0..30 {
        docs.insert_one(doc(&format!("d{index:03}"), index))
            .unwrap();
    }
    assert_eq!(docs.count(&json!({})).unwrap(), 30);
    assert_eq!(docs.find_by_key("d007").unwrap().unwrap()["v"], 7);

    let found = docs
        .find(&FindQuery {
            filter: json!({}),
            sort: vec![("v".into(), -1)],
            limit: Some(5),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(found.len(), 5);
    assert_eq!(found[0]["v"], 29);
    assert_eq!(found[4]["v"], 25);

    let page = docs
        .find(&FindQuery {
            filter: json!({}),
            sort: vec![("v".into(), 1)],
            skip: 5,
            limit: Some(5),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(page.len(), 5);
    assert_eq!(page[0]["v"], 5);
    assert_eq!(page[4]["v"], 9);

    let mut streamed = Vec::new();
    docs.find_stream(
        &FindQuery {
            filter: json!({}),
            limit: Some(5),
            ..Default::default()
        },
        |doc| {
            streamed.push(doc);
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(streamed.len(), 5);

    assert_eq!(
        docs.update(&json!({"_id": "d007"}), &json!({"$set": {"v": 700}}), false)
            .unwrap(),
        1
    );
    assert_eq!(docs.find_by_key("d007").unwrap().unwrap()["v"], 700);
    assert_eq!(docs.delete(&json!({"_id": "d007"}), false).unwrap(), 1);
    assert!(docs.find_by_key("d007").unwrap().is_none());
    assert_eq!(docs.count(&json!({})).unwrap(), 29);
}

#[test]
fn sharded_limited_find_stays_bounded_after_deletes() {
    let root = tempfile::tempdir().unwrap();
    let docs = ShardedCollection::create(root.path(), "docs", options(3)).unwrap();
    for index in 0..120 {
        docs.insert_one(doc(&format!("b{index:03}"), index))
            .unwrap();
    }
    for index in (0..120).step_by(2) {
        assert_eq!(
            docs.delete(&json!({"_id": format!("b{index:03}")}), false)
                .unwrap(),
            1
        );
    }
    assert_eq!(docs.count(&json!({})).unwrap(), 60);

    // Raw/open/deleted bookkeeping disables the natural-limit cache. The
    // bounded fallback must still stop at the limit instead of collecting all
    // matching rows.
    let page = docs
        .find(&FindQuery {
            filter: json!({}),
            limit: Some(10),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(page.len(), 10);

    // Cursor-style `_id` keyset paging with an explicit global order.
    let first = docs
        .find(&FindQuery {
            filter: json!({}),
            sort: vec![("_id".into(), 1)],
            limit: Some(5),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(first.len(), 5);
    let last = first.last().unwrap()["_id"].clone();
    let second = docs
        .find(&FindQuery {
            filter: json!({"_id": {"$gt": last}}),
            sort: vec![("_id".into(), 1)],
            limit: Some(5),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(second.len(), 5);
    assert!(second[0]["_id"].as_str() > first[4]["_id"].as_str());
}

#[test]
fn sharded_aggregation_merges_groups_across_shards() {
    std::env::set_var("NONODB_AGGREGATE_ALLOW_SCAN", "1");
    let root = tempfile::tempdir().unwrap();
    let docs = ShardedCollection::create(root.path(), "docs", options(3)).unwrap();
    for index in 0..60 {
        docs.insert_one(json!({
            "_id": format!("a{index:03}"),
            "status": if index % 2 == 0 { "paid" } else { "other" },
            "amount": index,
        }))
        .unwrap();
    }
    let rows = docs
        .aggregate(&[
            json!({"$match": {}}),
            json!({"$group": {
                "_id": "$status",
                "n": {"$sum": 1},
                "total": {"$sum": "$amount"},
                "min": {"$min": "$amount"},
                "max": {"$max": "$amount"},
                "avg": {"$avg": "$amount"},
            }}),
            json!({"$sort": {"_id": 1}}),
            json!({"$limit": 2}),
        ])
        .unwrap();
    assert_eq!(rows.len(), 2);
    let paid = rows.iter().find(|row| row["_id"] == "paid").unwrap();
    assert_eq!(paid["n"].as_f64(), Some(30.0));
    assert_eq!(paid["total"].as_f64(), Some(870.0));
    assert_eq!(paid["min"].as_f64(), Some(0.0));
    assert_eq!(paid["max"].as_f64(), Some(58.0));
    assert_eq!(paid["avg"].as_f64(), Some(29.0));

    for stage in ["$unwind", "$lookup", "$facet", "$bucket"] {
        let error = docs.aggregate(&[json!({stage: {}})]).unwrap_err();
        assert!(
            matches!(error, Error::ShardedUnsupported { .. }),
            "stage {stage}: {error}"
        );
    }
    for op in [
        "$push",
        "$first",
        "$last",
        "$addToSet",
        "$percentile",
        "$stdDevPop",
    ] {
        let error = docs
            .aggregate(&[json!({"$group": {"_id": "$status", "x": {op: "$amount"}}})])
            .unwrap_err();
        assert!(
            matches!(error, Error::ShardedUnsupported { .. }),
            "accumulator {op}: {error}"
        );
    }
}

#[test]
fn sharded_secondary_index_fanout_and_sorted_find() {
    let root = tempfile::tempdir().unwrap();
    let docs = ShardedCollection::create(root.path(), "docs", options(3)).unwrap();
    for index in 0..60 {
        docs.insert_one(json!({
            "_id": format!("i{index:03}"),
            "status": if index % 3 == 0 { "paid" } else { "other" },
            "ts": index,
        }))
        .unwrap();
    }
    let spec = IndexSpec {
        fields: vec!["status".into(), "ts".into()],
        name: "by_status_ts".into(),
        directions: vec![1, -1],
        unique: false,
        sparse: false,
        partial_filter_expression: None,
        include: Vec::new(),
        geo: false,
    };
    docs.create_index(&spec).unwrap();
    assert!(docs
        .list_indexes()
        .unwrap()
        .iter()
        .any(|(name, unique)| name == "by_status_ts" && !unique));

    // The compound index covers the equality prefix (`status`) and the
    // descending sort (`ts`), so every shard reads only its bounded prefix.
    let rows = docs
        .find(&FindQuery {
            filter: json!({"status": "paid"}),
            sort: vec![("ts".into(), -1)],
            skip: 2,
            limit: Some(3),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0]["ts"], 51);
    assert_eq!(rows[1]["ts"], 48);
    assert_eq!(rows[2]["ts"], 45);

    // Recreating an identical index is a no-op on every shard.
    docs.create_index(&spec).unwrap();
    assert_eq!(docs.list_indexes().unwrap().len(), 1);

    assert!(docs.drop_index("by_status_ts").unwrap());
    assert!(docs.list_indexes().unwrap().is_empty());
    assert!(!docs.drop_index("by_status_ts").unwrap());
}

#[test]
fn sharded_insert_assigns_ids_like_the_single_collection_path() {
    let root = tempfile::tempdir().unwrap();
    let docs = ShardedCollection::create(root.path(), "docs", options(2)).unwrap();
    let id = docs.insert_one(json!({"v": 1})).unwrap();
    assert!(!id.is_empty());
    assert_eq!(docs.find_by_key(&id).unwrap().unwrap()["v"], 1);

    let ids = docs
        .insert_many(&[json!({"v": 2}), json!({"v": 3})])
        .unwrap();
    assert_eq!(ids.len(), 2);
    assert_eq!(docs.count(&json!({})).unwrap(), 3);
    for id in ids {
        assert!(docs.find_by_key(&id).unwrap().is_some());
    }
}

#[test]
fn sharded_duplicate_and_multi_writes_are_applied() {
    let root = tempfile::tempdir().unwrap();
    let docs = ShardedCollection::create(root.path(), "docs", options(2)).unwrap();
    docs.insert_one(doc("same", 1)).unwrap();
    let error = docs.insert_one(doc("same", 2)).unwrap_err();
    assert!(matches!(error, Error::DuplicateKey(_)), "{error}");

    let updated = docs
        .update(&json!({"v": {"$gte": 0}}), &json!({"$set": {"v": 3}}), true)
        .unwrap();
    assert_eq!(updated, 1);
    let deleted = docs.delete(&json!({"v": 3}), true).unwrap();
    assert_eq!(deleted, 1);
}

#[test]
fn sharded_catalog_reopens_and_keeps_shards() {
    let root = tempfile::tempdir().unwrap();
    {
        let docs = ShardedCollection::create(root.path(), "docs", options(4)).unwrap();
        for index in 0..40 {
            docs.insert_one(doc(&format!("r{index:03}"), index))
                .unwrap();
        }
        assert_eq!(docs.catalog_version(), 1);
    }
    let docs = ShardedCollection::open(root.path(), "docs").unwrap();
    assert_eq!(docs.shard_count(), 4);
    assert_eq!(docs.count(&json!({})).unwrap(), 40);
    assert_eq!(docs.find_by_key("r019").unwrap().unwrap()["v"], 19);
}

#[test]
fn unsharded_standard_collection_stays_default() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::open(root.path()).unwrap();
    let collection = store
        .create_collection("plain", CollectionProfile::Standard)
        .unwrap();
    collection.insert_one(doc("plain-1", 1)).unwrap();
    assert_eq!(collection.count(&json!({})).unwrap(), 1);
    assert_eq!(collection.profile(), CollectionProfile::Standard);
}

fn ids_of(rows: &[Value]) -> Vec<String> {
    rows.iter()
        .map(|row| {
            row.get("_id")
                .and_then(Value::as_str)
                .expect("document _id")
                .to_string()
        })
        .collect()
}

#[test]
fn sharded_skip_and_limit_are_applied_globally() {
    let root = tempfile::tempdir().unwrap();
    let docs = ShardedCollection::create(root.path(), "docs", options(3)).unwrap();
    for index in 0..40 {
        docs.insert_one(doc(&format!("p{index:03}"), index))
            .unwrap();
    }

    let ascending = docs
        .find(&FindQuery {
            filter: json!({}),
            sort: vec![("v".into(), 1)],
            skip: 7,
            limit: Some(8),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(ascending.len(), 8);
    assert_eq!(ascending[0]["v"], 7);
    assert_eq!(ascending[7]["v"], 14);

    let descending = docs
        .find(&FindQuery {
            filter: json!({}),
            sort: vec![("v".into(), -1)],
            skip: 6,
            limit: Some(5),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(descending.len(), 5);
    assert_eq!(descending[0]["v"], 33);
    assert_eq!(descending[4]["v"], 29);

    // Without a global sort the result order is unspecified, but `skip` is
    // still global: two disjoint pages must cover the whole collection once.
    let first_page = docs
        .find(&FindQuery {
            filter: json!({}),
            skip: 0,
            limit: Some(25),
            ..Default::default()
        })
        .unwrap();
    let second_page = docs
        .find(&FindQuery {
            filter: json!({}),
            skip: 25,
            limit: Some(15),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(first_page.len(), 25);
    assert_eq!(second_page.len(), 15);

    let mut seen = ids_of(&first_page);
    seen.extend(ids_of(&second_page));
    let unique: std::collections::BTreeSet<_> = seen.iter().cloned().collect();
    assert_eq!(unique.len(), 40, "pages overlapped: {seen:?}");
}

#[test]
fn sharded_limit_is_capped_after_the_merge() {
    let root = tempfile::tempdir().unwrap();
    let docs = ShardedCollection::create(root.path(), "docs", options(4)).unwrap();
    for index in 0..50 {
        docs.insert_one(doc(&format!("l{index:03}"), index))
            .unwrap();
    }

    // No shard may contribute more than `skip + limit`, and the merged result
    // must still honour the global `limit`.
    let rows = docs
        .find(&FindQuery {
            filter: json!({}),
            skip: 41,
            limit: Some(4),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(rows.len(), 4);
    let ids = ids_of(&rows);
    let unique: std::collections::BTreeSet<_> = ids.iter().cloned().collect();
    assert_eq!(
        unique.len(),
        ids.len(),
        "duplicate rows after merge: {ids:?}"
    );

    // A small limit must not silently scan/return one row per shard.
    let small = docs
        .find(&FindQuery {
            filter: json!({}),
            limit: Some(2),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(small.len(), 2);

    let exhausted = docs
        .find(&FindQuery {
            filter: json!({}),
            skip: 50,
            limit: Some(10),
            ..Default::default()
        })
        .unwrap();
    assert!(exhausted.is_empty());
}

#[test]
fn sharded_find_stream_honours_skip_and_limit() {
    let root = tempfile::tempdir().unwrap();
    let docs = ShardedCollection::create(root.path(), "docs", options(3)).unwrap();
    for index in 0..30 {
        docs.insert_one(doc(&format!("s{index:03}"), index))
            .unwrap();
    }

    let mut streamed = Vec::new();
    docs.find_stream(
        &FindQuery {
            filter: json!({}),
            skip: 11,
            limit: Some(6),
            ..Default::default()
        },
        |document| {
            streamed.push(document);
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(streamed.len(), 6);
    let ids = ids_of(&streamed);
    let unique: std::collections::BTreeSet<_> = ids.iter().cloned().collect();
    assert_eq!(unique.len(), ids.len(), "stream repeated a row: {ids:?}");

    // Sorted streams take the bounded find fallback; `skip` must still be
    // applied exactly once, after the global merge.
    let mut sorted = Vec::new();
    docs.find_stream(
        &FindQuery {
            filter: json!({}),
            sort: vec![("v".into(), 1)],
            skip: 10,
            limit: Some(4),
            ..Default::default()
        },
        |document| {
            sorted.push(document);
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(sorted.len(), 4);
    assert_eq!(sorted[0]["v"], 10);
    assert_eq!(sorted[3]["v"], 13);

    let mut none = Vec::new();
    docs.find_stream(
        &FindQuery {
            filter: json!({}),
            skip: 30,
            limit: Some(5),
            ..Default::default()
        },
        |document| {
            none.push(document);
            Ok(())
        },
    )
    .unwrap();
    assert!(none.is_empty());
}

#[test]
fn sharded_empty_shards_do_not_break_scans_or_reopen() {
    let root = tempfile::tempdir().unwrap();
    let docs = ShardedCollection::create(root.path(), "docs", options(4)).unwrap();
    docs.insert_one(doc("only", 1)).unwrap();

    let stats = docs.stats().unwrap();
    assert_eq!(stats.shards, 4);
    assert_eq!(stats.rows, 1);
    assert_eq!(docs.count(&json!({})).unwrap(), 1);
    assert_eq!(docs.find(&FindQuery::default()).unwrap().len(), 1);

    let mut missing = Vec::new();
    docs.find_stream(
        &FindQuery {
            filter: json!({"missing": true}),
            ..Default::default()
        },
        |document| {
            missing.push(document);
            Ok(())
        },
    )
    .unwrap();
    assert!(missing.is_empty());

    drop(docs);
    let docs = ShardedCollection::open(root.path(), "docs").unwrap();
    assert_eq!(docs.shard_count(), 4);
    assert_eq!(docs.count(&json!({})).unwrap(), 1);
    assert!(docs.find_by_key("absent").unwrap().is_none());

    assert_eq!(docs.delete(&json!({"_id": "only"}), false).unwrap(), 1);
    assert_eq!(docs.count(&json!({})).unwrap(), 0);
    assert!(docs.find(&FindQuery::default()).unwrap().is_empty());
    assert_eq!(docs.stats().unwrap().rows, 0);

    drop(docs);
    let docs = ShardedCollection::open(root.path(), "docs").unwrap();
    assert_eq!(docs.count(&json!({})).unwrap(), 0);
}

#[test]
fn sharded_catalog_reopens_from_a_nested_root_after_seal() {
    let root = tempfile::tempdir().unwrap();
    let database_root = root.path().join("nested").join("database");

    let docs = ShardedCollection::create(&database_root, "docs", options(2)).unwrap();
    for index in 0..24 {
        docs.insert_one(doc(&format!("n{index:03}"), index))
            .unwrap();
    }
    docs.seal().unwrap();
    drop(docs);

    for _ in 0..2 {
        let docs = ShardedCollection::open(&database_root, "docs").unwrap();
        assert_eq!(docs.name(), "docs");
        assert_eq!(docs.shard_count(), 2);
        assert_eq!(docs.catalog_version(), 1);
        assert_eq!(docs.count(&json!({})).unwrap(), 24);
        assert_eq!(docs.find_by_key("n017").unwrap().unwrap()["v"], 17);
    }
}

#[test]
fn sharded_open_reports_missing_corrupt_and_incomplete_catalogs() {
    let root = tempfile::tempdir().unwrap();

    let error = ShardedCollection::open(root.path(), "absent").unwrap_err();
    assert!(
        matches!(&error, Error::Query(message) if message.contains("catalog")),
        "{error}"
    );

    let error = ShardedCollection::create(root.path(), "zero", options(0)).unwrap_err();
    assert!(
        matches!(&error, Error::Query(message) if message.contains("at least one shard")),
        "{error}"
    );

    let docs = ShardedCollection::create(root.path(), "corrupt", options(2)).unwrap();
    docs.insert_one(doc("c1", 1)).unwrap();
    drop(docs);
    std::fs::write(
        root.path().join("corrupt").join("catalog.json"),
        b"{not json",
    )
    .unwrap();
    let error = ShardedCollection::open(root.path(), "corrupt").unwrap_err();
    assert!(matches!(error, Error::Json(_)), "{error}");

    let docs = ShardedCollection::create(root.path(), "incomplete", options(3)).unwrap();
    docs.insert_one(doc("i1", 1)).unwrap();
    drop(docs);
    std::fs::remove_dir_all(root.path().join("incomplete").join("shard-0001")).unwrap();
    let error = ShardedCollection::open(root.path(), "incomplete").unwrap_err();
    assert!(
        matches!(&error, Error::Query(message) if message.contains("shard 1")),
        "{error}"
    );

    let error = ShardedCollection::create(root.path(), "incomplete", options(3)).unwrap_err();
    assert!(
        matches!(&error, Error::Query(message) if message.contains("already exists")),
        "{error}"
    );
}

#[test]
fn catalog_lock_blocks_a_second_writer_and_recovery_finishes_building() {
    let root = tempfile::tempdir().unwrap();
    let docs = ShardedCollection::create(root.path(), "docs", options(3)).unwrap();
    let error = ShardedCollection::open(root.path(), "docs").unwrap_err();
    assert!(error.to_string().contains("locked"), "{error}");
    drop(docs);

    let path = root.path().join("docs/catalog.json");
    let mut catalog: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    catalog["state"] = json!("building");
    std::fs::write(&path, serde_json::to_vec_pretty(&catalog).unwrap()).unwrap();

    let report = ShardedCollection::recover(root.path(), "docs").unwrap();
    assert!(report.repaired);
    assert_eq!(report.shards, 3);
    assert_eq!(report.catalog_version, 2);
    assert_eq!(report.state, nonodb_core::shard::CatalogState::Active);
    assert_eq!(
        report.health.state,
        nonodb_core::shard::ShardHealthState::Ok
    );
}

#[test]
fn sharded_sorted_limit_does_not_share_bucket_cache_across_shards() {
    // Regression: every shard uses the same logical collection name, so the
    // decoded-bucket cache must be scoped by environment identity. A name-only
    // scope made concurrent shard finds see zero/stale rows and broke the
    // global sorted top-k merge.
    let root = tempfile::tempdir().unwrap();
    let docs = ShardedCollection::create(root.path(), "docs", options(3)).unwrap();
    for index in 0..80_000 {
        docs.insert_one(doc(&format!("d{index:06}"), index))
            .unwrap();
    }
    let page = docs
        .find(&FindQuery {
            filter: json!({"v": {"$gte": 100}}),
            sort: vec![("v".into(), 1)],
            limit: Some(5_000),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(page.len(), 5_000);
    assert_eq!(page[0]["v"], 100);
    assert_eq!(page[1]["v"], 101);
    assert_eq!(page.last().unwrap()["v"], 5_099);
}

#[test]
fn sharded_interrupted_batch_can_resume_after_reopen() {
    let root = tempfile::tempdir().unwrap();
    {
        let docs = ShardedCollection::create(root.path(), "docs", options(3)).unwrap();
        for index in 0..12 {
            docs.insert_one(doc(&format!("resume-{index:02}"), index))
                .unwrap();
        }
        assert_eq!(docs.count(&json!({})).unwrap(), 12);
    }
    let docs = ShardedCollection::open(root.path(), "docs").unwrap();
    for index in 12..24 {
        docs.insert_one(doc(&format!("resume-{index:02}"), index))
            .unwrap();
    }
    assert_eq!(docs.count(&json!({})).unwrap(), 24);
    assert_eq!(docs.find_by_key("resume-23").unwrap().unwrap()["v"], 23);
}

#[test]
fn sharded_insert_many_partial_failure_can_be_retried() {
    let root = tempfile::tempdir().unwrap();
    let docs = ShardedCollection::create(root.path(), "docs", options(3)).unwrap();
    let mut batch: Vec<Value> = (0..12)
        .map(|index| doc(&format!("partial-{index:02}"), index))
        .collect();
    batch.push(doc("partial-03", 99));
    let error = docs.insert_many(&batch).unwrap_err();
    assert!(
        matches!(&error, Error::DuplicateKey(id) if id == "partial-03"),
        "{error}"
    );
    let after_failure = docs.count(&json!({})).unwrap();
    assert!(
        after_failure > 0,
        "at least one healthy shard should commit"
    );

    for index in 0..12 {
        let id = format!("partial-{index:02}");
        if docs.find_by_key(&id).unwrap().is_none() {
            docs.insert_one(doc(&id, index)).unwrap();
        }
    }
    assert_eq!(docs.count(&json!({})).unwrap(), 12);
}

#[test]
fn sharded_shard_key_change_is_rejected_in_place() {
    let root = tempfile::tempdir().unwrap();
    let docs = ShardedCollection::create(root.path(), "docs", options(2)).unwrap();
    docs.insert_one(doc("key-1", 1)).unwrap();

    let mut changed = options(2);
    changed.key = nonodb_core::shard::ShardKey::Suffix;
    let error = ShardedCollection::create(root.path(), "docs", changed).unwrap_err();
    assert!(
        matches!(&error, Error::Query(message) if message.contains("already exists")),
        "shard-key changes must fail explicitly: {error}"
    );
    assert_eq!(docs.find_by_key("key-1").unwrap().unwrap()["v"], 1);
}

#[test]
fn sharded_add_or_remove_shard_requires_a_new_catalog() {
    let root = tempfile::tempdir().unwrap();
    let shard_root = root.path().join("independent");
    std::fs::create_dir_all(&shard_root).unwrap();
    let mut paths = Vec::new();
    for shard in 0..3 {
        let path = shard_root.join(format!("s{shard}"));
        std::fs::create_dir_all(&path).unwrap();
        let store = Store::open_with_map_size(&path, options(3).map_size).unwrap();
        let coll = store
            .create_columnar_collection("docs", &nonodb_core::columnar::Settings::default())
            .unwrap();
        for row in 0..5 {
            coll.insert_one(doc(&format!("s{shard}-{row}"), shard * 10 + row))
                .unwrap();
        }
        store.seal_columnar("docs").unwrap();
        store.compact_columnar("docs").unwrap();
        drop(store);
        paths.push(path);
    }

    let attach_root = root.path().join("attached");
    let added =
        ShardedCollection::attach_existing(&attach_root, "docs3", &paths, options(3)).unwrap();
    assert_eq!(added.shard_count(), 3);
    assert_eq!(added.count(&json!({})).unwrap(), 15);

    let removed =
        ShardedCollection::attach_existing(&attach_root, "docs2", &paths[..2], options(2)).unwrap();
    assert_eq!(removed.shard_count(), 2);
    assert_eq!(removed.count(&json!({})).unwrap(), 10);
    // The old catalog is untouched: adding/removing shards is a new-catalog
    // operation, never an in-place catalog mutation.
    assert_eq!(added.count(&json!({})).unwrap(), 15);
}

#[test]
fn sharded_lookup_matches_single_on_ten_shards() {
    let root = tempfile::tempdir().unwrap();
    let sharded = ShardedCollection::create(root.path(), "docs", options(10)).unwrap();
    let single_dir = root.path().join("single");
    let single_store = Store::open_with_map_size(&single_dir, options(10).map_size).unwrap();
    let single = single_store
        .create_columnar_collection("docs", &nonodb_core::columnar::Settings::default())
        .unwrap();

    let mut values = Vec::new();
    for index in 0..250 {
        let id = format!("lookup-{index:03}");
        let row = json!({
            "_id": id,
            "n": index,
            "text": if index % 3 == 0 { "paid" } else { "other" },
            "nested": {"a": index % 5, "b": [index, index + 1]},
            "flag": index % 2 == 0,
        });
        single.insert_one(row.clone()).unwrap();
        sharded.insert_one(row).unwrap();
        values.push(Value::String(format!("lookup-{index:03}")));
    }
    values.push(Value::String("lookup-003".into()));
    values.push(Value::String("missing".into()));

    let by = vec!["_id".to_string()];
    let (single_rows, single_stats) = single.lookup_fields_report(&by, &values, None).unwrap();
    let (sharded_rows, sharded_stats) = sharded.lookup_fields_report(&by, &values, None).unwrap();
    assert_eq!(sharded_rows, single_rows);
    // Compare the exact JSON token order and numeric/JSON type shape too, not
    // only object equality (serde_json maps are key-sorted without
    // `preserve_order`; both paths must still serialize byte-for-byte alike).
    fn shape(value: &Value) -> Value {
        match value {
            Value::Null => json!("null"),
            Value::Bool(_) => json!("bool"),
            Value::String(_) => json!("string"),
            Value::Number(number) if number.is_i64() => json!("i64"),
            Value::Number(number) if number.is_u64() => json!("u64"),
            Value::Number(_) => json!("f64"),
            Value::Array(items) => json!(["array", items.iter().map(shape).collect::<Vec<_>>()]),
            Value::Object(map) => json!([
                "object",
                map.iter()
                    .map(|(key, value)| json!([key, shape(value)]))
                    .collect::<Vec<_>>()
            ]),
        }
    }
    fn row_shape(value: &Option<Value>) -> Value {
        value.as_ref().map(shape).unwrap_or_else(|| json!("null"))
    }
    for (single_row, sharded_row) in single_rows.iter().zip(&sharded_rows) {
        assert_eq!(
            serde_json::to_string(single_row).unwrap(),
            serde_json::to_string(sharded_row).unwrap()
        );
        assert_eq!(row_shape(single_row), row_shape(sharded_row));
    }
    assert_eq!(
        serde_json::to_string(sharded_rows[0].as_ref().unwrap()).unwrap(),
        r#"{"_id":"lookup-000","flag":true,"n":0,"nested":{"a":0,"b":[0,1]},"text":"paid"}"#
    );
    assert_eq!(sharded_stats.found, single_stats.found);
    assert_eq!(sharded_stats.missing, single_stats.missing);
    assert_eq!(sharded_stats.selected_index, "_id_");
    assert!(sharded_stats.primary);
    assert_eq!(sharded_rows.len(), 252);
    assert_eq!(sharded_rows[3], sharded_rows[250]);
    assert!(sharded_rows[251].is_none());

    let too_many = vec![Value::String("lookup-000".into()); nonodb_core::MAX_LOOKUP_VALUES + 1];
    assert!(matches!(
        sharded.lookup_fields_report(&by, &too_many, None),
        Err(Error::Query(message)) if message.contains("10000")
    ));
}

#[test]
fn sharded_lookup_enforces_global_64_mib_budget() {
    let root = tempfile::tempdir().unwrap();
    let sharded = ShardedCollection::create(root.path(), "docs", options(10)).unwrap();
    let payload = "x".repeat(1_024_000);
    let mut values = Vec::new();
    // 66 distinct ~1 MiB documents exceed 64 MiB only if the limit is
    // enforced after merging shard results, not independently per shard.
    for index in 0..66 {
        let id = format!("large-{index:02}");
        sharded
            .insert_one(json!({"_id": id, "payload": payload}))
            .unwrap();
        values.push(Value::String(format!("large-{index:02}")));
    }
    let error = sharded
        .lookup("_id", &values, None)
        .expect_err("global lookup budget must reject the merged payload");
    assert!(
        matches!(error, Error::ResultTooLarge(bytes, limit) if bytes > limit),
        "{error}"
    );
}

#[test]
fn sharded_find_and_modify_is_shard_atomic_and_upserts() {
    let root = tempfile::tempdir().unwrap();
    let sharded = ShardedCollection::create(root.path(), "docs", options(5)).unwrap();
    sharded.insert_one(doc("fm-1", 1)).unwrap();

    let before = sharded
        .find_and_modify(&nonodb_core::FindAndModifyOptions {
            filter: &json!({"_id": "fm-1"}),
            update: Some(&json!({"$set": {"v": 2}})),
            sort: &[],
            new: false,
            upsert: false,
            remove: false,
            array_filters: &[],
            projection: None,
        })
        .unwrap();
    assert_eq!(before.value.as_ref().unwrap()["v"], 1);
    assert_eq!(before.matched, 1);
    assert_eq!(before.modified, 1);

    let after = sharded
        .find_and_modify(&nonodb_core::FindAndModifyOptions {
            filter: &json!({"_id": "fm-1"}),
            update: Some(&json!({"$set": {"v": 3}})),
            sort: &[],
            new: true,
            upsert: false,
            remove: false,
            array_filters: &[],
            projection: None,
        })
        .unwrap();
    assert_eq!(after.value.as_ref().unwrap()["v"], 3);

    let upsert = sharded
        .find_and_modify(&nonodb_core::FindAndModifyOptions {
            filter: &json!({"_id": "fm-new"}),
            update: Some(&json!({"$set": {"v": 9}})),
            sort: &[],
            new: true,
            upsert: true,
            remove: false,
            array_filters: &[],
            projection: None,
        })
        .unwrap();
    assert_eq!(upsert.upserted_id.as_deref(), Some("fm-new"));
    assert_eq!(sharded.find_by_key("fm-new").unwrap().unwrap()["v"], 9);

    let generated = sharded
        .find_and_modify(&nonodb_core::FindAndModifyOptions {
            filter: &json!({"v": 11}),
            update: Some(&json!({"$set": {"v": 11}})),
            sort: &[],
            new: true,
            upsert: true,
            remove: false,
            array_filters: &[],
            projection: None,
        })
        .unwrap();
    let id = generated.upserted_id.expect("upsert assigns an id");
    assert_eq!(sharded.find_by_key(&id).unwrap().unwrap()["v"], 11);

    let removed = sharded
        .find_and_modify(&nonodb_core::FindAndModifyOptions {
            filter: &json!({"_id": "fm-1"}),
            update: None,
            sort: &[],
            new: false,
            upsert: false,
            remove: true,
            array_filters: &[],
            projection: None,
        })
        .unwrap();
    assert_eq!(removed.value.as_ref().unwrap()["v"], 3);
    assert!(sharded.find_by_key("fm-1").unwrap().is_none());

    let error = sharded
        .find_and_modify(&nonodb_core::FindAndModifyOptions {
            filter: &json!({"v": 9}),
            update: Some(&json!({"$set": {"v": 10}})),
            sort: &[],
            new: false,
            upsert: false,
            remove: false,
            array_filters: &[],
            projection: None,
        })
        .unwrap_err();
    assert!(
        matches!(&error, Error::ShardedUnsupported { operation, .. } if operation == "find_and_modify"),
        "{error}"
    );
}

#[test]
fn sharded_history_and_get_version_merge_one_timeline() {
    let root = tempfile::tempdir().unwrap();
    let mut sharded = ShardedCollection::create(root.path(), "docs", options(5)).unwrap();
    sharded.set_history(10).unwrap();
    sharded.insert_one(doc("hist-1", 1)).unwrap();
    sharded
        .update(&json!({"_id": "hist-1"}), &json!({"$set": {"v": 2}}), false)
        .unwrap();
    sharded
        .update(&json!({"_id": "hist-1"}), &json!({"$set": {"v": 3}}), false)
        .unwrap();

    let history = sharded.history("hist-1", None, true).unwrap();
    assert_eq!(history.len(), 3);
    assert_eq!(history[0].op, "update");
    assert_eq!(history[0].doc.as_ref().unwrap()["v"], 3);
    assert_eq!(history[2].op, "insert");
    assert!(history.windows(2).all(|pair| pair[0].rev >= pair[1].rev));

    let expected = history[1].clone();
    let version = sharded
        .get_version("hist-1", expected.rev)
        .unwrap()
        .expect("exact revision");
    assert_eq!(version, expected);

    let page = sharded.history("hist-1", Some(2), false).unwrap();
    assert_eq!(page.len(), 2);
    assert!(page.iter().all(|entry| entry.doc.is_none()));
}

#[test]
fn sharded_one_shard_matches_single_collection_path() {
    let root = tempfile::tempdir().unwrap();
    let docs = ShardedCollection::create(root.path(), "docs", options(1)).unwrap();
    assert_eq!(docs.shard_count(), 1);
    for index in 0..12 {
        docs.insert_one(doc(&format!("one-{index:03}"), index))
            .unwrap();
    }
    assert_eq!(docs.count(&json!({})).unwrap(), 12);
    assert_eq!(docs.find_by_key("one-007").unwrap().unwrap()["v"], 7);
    let rows = docs
        .find(&FindQuery {
            filter: json!({"v": {"$gte": 10}}),
            sort: vec![("v".into(), 1)],
            ..Default::default()
        })
        .unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[1]["v"], 11);
}

#[test]
fn sharded_two_shards_route_and_apply_multi_writes() {
    let root = tempfile::tempdir().unwrap();
    let docs = ShardedCollection::create(root.path(), "docs", options(2)).unwrap();
    assert_eq!(docs.shard_count(), 2);
    for index in 0..20 {
        docs.insert_one(doc(&format!("two-{index:03}"), index))
            .unwrap();
    }
    let ids: Vec<String> = (0..20).map(|index| format!("two-{index:03}")).collect();
    let routed: std::collections::BTreeSet<usize> =
        ids.iter().map(|id| docs.route_shard(id)).collect();
    assert_eq!(routed.len(), 2);
    assert_eq!(
        docs.update(&json!({}), &json!({"$set": {"twos": true}}), true)
            .unwrap(),
        20
    );
    assert_eq!(docs.count(&json!({"twos": true})).unwrap(), 20);
    assert_eq!(docs.delete(&json!({"twos": true}), true).unwrap(), 20);
    assert_eq!(docs.count(&json!({})).unwrap(), 0);
}
