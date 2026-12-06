# Appendix B — acceptance report (option C)

Matrix: `docs/appendix-b-matrix.json` (219 records).
Primary functional artifact: `data/appendix-b/functional-results-1m.json` (SHA256 `cf358316e7a52fb50bcfa33ab6ba1e8c906370a567e8291a674071f8c1b00ca4`).
Artifact/log evidence for sections 15-17 and gates: `data/appendix-b/acceptance-results.json` (SHA256 `7db03b900705386069cef53de2a9fc0b7027021f8d40f0bc40e228d6a070f25c`).
Original-baseline gate ratios: `data/appendix-b/gate-original-baseline-comparison.json` (SHA256 `c898b4bb66ae9aab59c66b1cf1ccd4206e27392b44a2abb3eea4fa088490a000`), computed from `shard-gate-1m.json` medians and the restored `single-1m-baseline.json`.

## Summary

| category | count |
|---|---:|
| parity | **52** |
| unsupported_operation | **145** |
| FAIL | **22** |
| **total** | **219** |

Classification is mechanical: `parity` requires a functional parity mode
with a non-empty measured value; typed expected-error modes count as
`unsupported_operation`; pending, empty-parity, unexplained, and failed
gate rows count as `FAIL`. A row is never counted as parity merely because
it carries a parity label.

## Original single-store gate baseline

Baseline restored unchanged: `data/appendix-b/single-1m-baseline.json`
(`point_p50_ms=0.005738`, `point_p95_ms=2.706443`,
`find_limit_ms=0.132506`, `find_filter_sort_ms=258.527243`,
`count_ms=0.054011`). Thresholds are unchanged. The ratios below are
computed in `data/appendix-b/gate-original-baseline-comparison.json`
from the medians in `data/appendix-b/shard-gate-1m.json`; the latter
reports `status=pass` only against `shard-baseline-1m.json`, which is a
different (per-shard) baseline and does not satisfy the original gate:

| row | measured ratio | result |
|---|---:|---|
| gate-001 | point p50 **5.58x** (threshold 1.10x) | **FAIL** |
| gate-002 | find_limit **1.47x**, find_filter_sort **1.72x** (threshold 1.25x) | **FAIL** |
| gate-003 | point p50 **5.58x**, point p95 **5.90x** (regression threshold) | **FAIL** |
| gate-004 | count **2.43x** (fail threshold 2.00x) | **FAIL** |

`gate-005` (OOM/timeout/wrong result/partial commit) records the
separate no-marker check; it does not turn the performance gate green.

The sharded performance work is deferred to a separate goal. This goal
does not redefine the baseline, move the gate rows to `[~]`, or change
the thresholds.

## Reproduce

```sh
python3 scripts/appendix_b_harness.py --rows 1000000 --out data/appendix-b/functional-results-1m.json
python3 scripts/collect_appendix_b_evidence.py
python3 scripts/build_appendix_b_report.py
```

## Per-record classification

| id | section | capability | category | measured evidence |
|---|---:|---|---|---|
| gate-001 | gate | n/a | **FAIL** | artifact: FAIL vs original baseline: point p50 5.58x (threshold 1.10x); source gate-original-baseline-comparison.json |
| gate-002 | gate | n/a | **FAIL** | artifact: FAIL vs original baseline: find_limit 1.47x, find_filter_sort 1.72x (threshold 1.25x); source gate-original-baseline-comparison.json |
| gate-003 | gate | n/a | **FAIL** | artifact: FAIL vs original baseline: point p50 5.58x, point p95 5.90x (regression threshold); source gate-original-baseline-comparison.json |
| gate-004 | gate | n/a | **FAIL** | artifact: FAIL vs original baseline: count 2.43x (fail threshold 2.00x); source gate-original-baseline-comparison.json |
| gate-005 | gate | n/a | **parity** | artifact: no OOM/timeout/wrong-result/partial-commit marker observed; workspace_ok=True, parity_failures=0=True, no_oom_timeout=True; performance gate remains FAIL via gate-001..004 |
| s01-001 | 1 | tak | **parity** | functional: parity {"payload": {"filter": {"_id": "mut-insert"}, "op": "find"}} |
| s01-002 | 1 | tak | **parity** | functional: parity {"payload": {"filter": {"_id": {"$in": ["mut-many-1", "mut-many-2"]}}, "op": "find"}} |
| s01-003 | 1 | tak | **parity** | functional: parity {"payload": {"filter": {"v": {"$gte": 100}}, "limit": 5000, "op": "find", "sort": [["v", 1]]}} |
| s01-004 | 1 | tak | **parity** | functional: parity {"payload": {"filter": {"_id": "d0000100"}, "op": "find_one"}} |
| s01-005 | 1 | tak | **parity** | functional: parity {"payload": {"filter": {"_id": "d0000200"}, "op": "find"}} |
| s01-006 | 1 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: find_and_modify not supported (sharded_point_reader_not_wired)", "mode": "expected_error"} |
| s01-007 | 1 | tak | **parity** | functional: parity {"payload": {"filter": {"_id": "d0000201"}, "op": "find"}} |
| s01-008 | 1 | tak | **parity** | functional: parity {"payload": {"filter": {"status": "paid"}, "op": "count"}} |
| s01-009 | 1 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: batch not supported (single_read_txn_cannot_span_shards)", "mode": "expected_error"} |
| s01-010 | 1 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: write_batch not supported (cross_shard_atomicity_not_wired)", "mode": "expected_error"} |
| s02-001 | 2 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: lookup not supported (sharded_point_reader_not_wired)", "mode": "expected_error", "op": "lookup"} |
| s02-002 | 2 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: explain_lookup not supported (sharded_point_reader_not_wired)", "mode": "expected_error", "op": "explain_lookup"} |
| s02-003 | 2 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: explain not supported (no_global_plan)", "mode": "expected_error", "op": "explain"} |
| s02-004 | 2 | tak | **parity** | functional: parity {"pages": 5000} |
| s02-005 | 2 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: cursor_aggregate not supported (aggregate_cursor_needs_catalog_resume_token)", "mode": "expected_error", "op": "cursor_aggregate"} |
| s02-006 | 2 | tak | **parity** | functional: parity {"rows": 5000} |
| s02-007 | 2 | tak | **parity** | functional: parity {"rows": 5000} |
| s02-008 | 2 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: watch not supported (no_global_sequence)", "mode": "expected_error", "op": "watch"} |
| s03-001 | 3 | tak | **parity** | functional: parity {"payload": {"op": "aggregate", "pipeline": [{"$match": {}}, {"$group": {"_id": "$g", "n": {"$sum": 1}, "total": {"$sum": "$v"}}}, {"$sort": {"_id": 1}}]}} |
| s03-002 | 3 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: sql not supported (sql_without_shard_key)", "mode": "expected_error", "op": "sql"} |
| s03-003 | 3 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: explain_sql not supported (sql_without_shard_key)", "mode": "expected_error", "op": "explain_sql"} |
| s03-004 | 3 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: $lookup not supported (stage is not mergeable across shards)", "mode": "expected_error"} |
| s03-005 | 3 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: create_collection not supported (profile `timeseries` cannot be sharded in P0; use `columnar`)", "mode": "expected_error"} |
| s04-001 | 4 | tak | **parity** | functional: parity {"payload": {"op": "list_indexes"}} |
| s04-002 | 4 | tak | **parity** | functional: parity {"payload": {"op": "list_indexes"}} |
| s04-003 | 4 | tak | **parity** | functional: parity {"payload": {"op": "list_indexes"}} |
| s04-004 | 4 | tak | **parity** | functional: parity {"payload": {"op": "list_indexes"}} |
| s04-005 | 4 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: create_text_index not supported (merge_or_recall_semantics_undefined)", "mode": "expected_error", "op": "create_text_index"} |
| s04-006 | 4 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: drop_text_index not supported (merge_or_recall_semantics_undefined)", "mode": "expected_error", "op": "drop_text_index"} |
| s04-007 | 4 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: list_text_indexes not supported (merge_or_recall_semantics_undefined)", "mode": "expected_error", "op": "list_text_indexes"} |
| s04-008 | 4 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: index_status not supported (shard_index_progress_not_wired)", "mode": "expected_error", "op": "index_status"} |
| s04-009 | 4 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: create_fuzzy_index not supported (merge_or_recall_semantics_undefined)", "mode": "expected_error", "op": "create_fuzzy_index"} |
| s04-010 | 4 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: drop_fuzzy_index not supported (merge_or_recall_semantics_undefined)", "mode": "expected_error", "op": "drop_fuzzy_index"} |
| s04-011 | 4 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: list_fuzzy_indexes not supported (merge_or_recall_semantics_undefined)", "mode": "expected_error", "op": "list_fuzzy_indexes"} |
| s04-012 | 4 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: create_vector_index not supported (merge_or_recall_semantics_undefined)", "mode": "expected_error", "op": "create_vector_index"} |
| s04-013 | 4 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: drop_vector_index not supported (merge_or_recall_semantics_undefined)", "mode": "expected_error", "op": "drop_vector_index"} |
| s04-014 | 4 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: list_vector_indexes not supported (merge_or_recall_semantics_undefined)", "mode": "expected_error", "op": "list_vector_indexes"} |
| s04-015 | 4 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: vector_search not supported (merge_or_recall_semantics_undefined)", "mode": "expected_error", "op": "vector_search"} |
| s04-016 | 4 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: search not supported (merge_or_recall_semantics_undefined)", "mode": "expected_error", "op": "search"} |
| s04-017 | 4 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: search_all not supported (merge_or_recall_semantics_undefined)", "mode": "expected_error", "op": "search_all"} |
| s04-018 | 4 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: fuzzy not supported (merge_or_recall_semantics_undefined)", "mode": "expected_error", "op": "fuzzy"} |
| s04-019 | 4 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: hybrid_search not supported (merge_or_recall_semantics_undefined)", "mode": "expected_error", "op": "hybrid_search"} |
| s04-020 | 4 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: reindex not supported (merge_or_recall_semantics_undefined)", "mode": "expected_error", "op": "reindex"} |
| s04-021 | 4 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: create_index not supported (unique index would be local per shard)", "mode": "expected_error"} |
| s05-001 | 5 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: get_graph not supported (cross_shard_traversal)", "mode": "expected_error", "op": "get_graph"} |
| s05-002 | 5 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: traverse not supported (cross_shard_traversal)", "mode": "expected_error", "op": "traverse"} |
| s05-003 | 5 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: shortest_path not supported (cross_shard_traversal)", "mode": "expected_error", "op": "shortest_path"} |
| s05-004 | 5 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: cypher not supported (cross_shard_traversal)", "mode": "expected_error", "op": "cypher"} |
| s05-005 | 5 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: all_shortest_paths not supported (cross_shard_traversal)", "mode": "expected_error", "op": "all_shortest_paths"} |
| s05-006 | 5 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: graph_match not supported (cross_shard_traversal)", "mode": "expected_error", "op": "graph_match"} |
| s05-007 | 5 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: graph_algorithm not supported (cross_shard_traversal)", "mode": "expected_error", "op": "graph_algorithm"} |
| s05-008 | 5 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: start_graph_job not supported (cross_shard_traversal)", "mode": "expected_error", "op": "start_graph_job"} |
| s05-009 | 5 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: graph_job_status not supported (cross_shard_traversal)", "mode": "expected_error", "op": "graph_job_status"} |
| s05-010 | 5 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: graph_job_result not supported (cross_shard_traversal)", "mode": "expected_error", "op": "graph_job_result"} |
| s05-011 | 5 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: cancel_graph_job not supported (cross_shard_traversal)", "mode": "expected_error", "op": "cancel_graph_job"} |
| s05-012 | 5 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: export_graph_job not supported (cross_shard_traversal)", "mode": "expected_error", "op": "export_graph_job"} |
| s05-013 | 5 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: neighbors not supported (cross_shard_traversal)", "mode": "expected_error", "op": "neighbors"} |
| s05-014 | 5 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: set_graph not supported (cross_shard_traversal)", "mode": "expected_error", "op": "set_graph"} |
| s05-015 | 5 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: drop_graph not supported (cross_shard_traversal)", "mode": "expected_error", "op": "drop_graph"} |
| s05-016 | 5 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: reindex_graph not supported (cross_shard_traversal)", "mode": "expected_error", "op": "reindex_graph"} |
| s05-017 | 5 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: graph_rebuild_status not supported (cross_shard_traversal)", "mode": "expected_error", "op": "graph_rebuild_status"} |
| s05-018 | 5 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: cancel_graph_rebuild not supported (cross_shard_traversal)", "mode": "expected_error", "op": "cancel_graph_rebuild"} |
| s05-019 | 5 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: cypher not supported (cross_shard_traversal)", "mode": "expected_error", "op": "cypher"} |
| s06-001 | 6 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: history not supported (sharded_point_reader_not_wired)", "mode": "expected_error", "op": "history"} |
| s06-002 | 6 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: get_version not supported (sharded_point_reader_not_wired)", "mode": "expected_error", "op": "get_version"} |
| s06-003 | 6 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: set_collection_history not supported (catalog_history_not_wired)", "mode": "expected_error", "op": "set_collection_history"} |
| s06-004 | 6 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: get_collection_history not supported (catalog_history_not_wired)", "mode": "expected_error", "op": "get_collection_history"} |
| s06-005 | 6 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: history not supported (sharded_point_reader_not_wired)", "mode": "expected_error", "op": "history"} |
| s07-001 | 7 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: get_collection_timeseries not supported (shard_metadata_not_wired)", "mode": "expected_error", "op": "get_collection_timeseries"} |
| s07-002 | 7 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: get_collection_columnar not supported (shard_metadata_not_wired)", "mode": "expected_error", "op": "get_collection_columnar"} |
| s07-003 | 7 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: set_collection_columnar not supported (shard_metadata_not_wired)", "mode": "expected_error", "op": "set_collection_columnar"} |
| s07-004 | 7 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: set_collection_timeseries not supported (shard_metadata_not_wired)", "mode": "expected_error", "op": "set_collection_timeseries"} |
| s07-005 | 7 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: set_collection_ttl not supported (catalog_ttl_not_wired)", "mode": "expected_error", "op": "set_collection_ttl"} |
| s07-006 | 7 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: set_collection_ttl_after not supported (catalog_ttl_not_wired)", "mode": "expected_error", "op": "set_collection_ttl_after"} |
| s07-007 | 7 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: retain_timeseries not supported (catalog_ttl_not_wired)", "mode": "expected_error", "op": "retain_timeseries"} |
| s07-008 | 7 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: backfill_collection_ttl not supported (catalog_ttl_not_wired)", "mode": "expected_error", "op": "backfill_collection_ttl"} |
| s07-009 | 7 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: get_collection_ttl not supported (catalog_ttl_not_wired)", "mode": "expected_error", "op": "get_collection_ttl"} |
| s07-010 | 7 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: set_collection_events not supported (no_global_sequence)", "mode": "expected_error", "op": "set_collection_events"} |
| s07-011 | 7 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: get_collection_events not supported (no_global_sequence)", "mode": "expected_error", "op": "get_collection_events"} |
| s07-012 | 7 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: get_collection_metrics not supported (shard_metadata_not_wired)", "mode": "expected_error", "op": "get_collection_metrics"} |
| s08-001 | 8 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: create_stream not supported (no_global_sequence)", "mode": "expected_error", "op": "create_stream"} |
| s08-002 | 8 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: drop_stream not supported (no_global_sequence)", "mode": "expected_error", "op": "drop_stream"} |
| s08-003 | 8 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: get_stream not supported (no_global_sequence)", "mode": "expected_error", "op": "get_stream"} |
| s08-004 | 8 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: list_streams not supported (no_global_sequence)", "mode": "expected_error", "op": "list_streams"} |
| s08-005 | 8 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: create_stream_group not supported (no_global_sequence)", "mode": "expected_error", "op": "create_stream_group"} |
| s08-006 | 8 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: reset_stream_group not supported (no_global_sequence)", "mode": "expected_error", "op": "reset_stream_group"} |
| s08-007 | 8 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: delete_stream_group not supported (no_global_sequence)", "mode": "expected_error", "op": "delete_stream_group"} |
| s08-008 | 8 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: stream_stats not supported (no_global_sequence)", "mode": "expected_error", "op": "stream_stats"} |
| s08-009 | 8 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: commit_stream_group not supported (no_global_sequence)", "mode": "expected_error", "op": "commit_stream_group"} |
| s08-010 | 8 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: claim_stream_group not supported (no_global_sequence)", "mode": "expected_error", "op": "claim_stream_group"} |
| s08-011 | 8 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: nack_stream_group not supported (no_global_sequence)", "mode": "expected_error", "op": "nack_stream_group"} |
| s08-012 | 8 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: stream_dead not supported (no_global_sequence)", "mode": "expected_error", "op": "stream_dead"} |
| s08-013 | 8 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: retry_stream_dead not supported (no_global_sequence)", "mode": "expected_error", "op": "retry_stream_dead"} |
| s08-014 | 8 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: prune_stream not supported (no_global_sequence)", "mode": "expected_error", "op": "prune_stream"} |
| s08-015 | 8 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: drop_stream_dead not supported (no_global_sequence)", "mode": "expected_error", "op": "drop_stream_dead"} |
| s08-016 | 8 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: drop_stream not supported (no_global_sequence)", "mode": "expected_error", "op": "drop_stream"} |
| s09-001 | 9 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: create_subscription not supported (no_global_sequence)", "mode": "expected_error", "op": "create_subscription"} |
| s09-002 | 9 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: renew_subscription not supported (no_global_sequence)", "mode": "expected_error", "op": "renew_subscription"} |
| s09-003 | 9 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: delete_subscription not supported (no_global_sequence)", "mode": "expected_error", "op": "delete_subscription"} |
| s09-004 | 9 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: list_subscriptions not supported (no_global_sequence)", "mode": "expected_error", "op": "list_subscriptions"} |
| s09-005 | 9 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: create_webhook not supported (no_global_sequence)", "mode": "expected_error", "op": "create_webhook"} |
| s09-006 | 9 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: delete_webhook not supported (no_global_sequence)", "mode": "expected_error", "op": "delete_webhook"} |
| s09-007 | 9 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: list_webhooks not supported (no_global_sequence)", "mode": "expected_error", "op": "list_webhooks"} |
| s09-008 | 9 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: list_webhook_deliveries not supported (no_global_sequence)", "mode": "expected_error", "op": "list_webhook_deliveries"} |
| s09-009 | 9 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: retry_webhook_delivery not supported (no_global_sequence)", "mode": "expected_error", "op": "retry_webhook_delivery"} |
| s09-010 | 9 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: create_subscription not supported (no_global_sequence)", "mode": "expected_error", "op": "create_subscription"} |
| s10-001 | 10 | tak | **parity** | functional: parity {"sharded": {"catalog_version": 1, "columnar": {"bucket_max_bytes": 65536, "bucket_max_docs": 64, "compression": "balanced", "storage": "segment"}, "health": {"active_catalog_version": 1, "repair_required": false, "shards_failed": 0, "sh... |
| s10-002 | 10 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: database_stats not supported (database contains sharded collections)", "mode": "expected_error"} |
| s10-003 | 10 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: get_quota not supported (database contains sharded collections)", "mode": "expected_error"} |
| s10-004 | 10 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: set_quota not supported (database contains sharded collections)", "mode": "expected_error"} |
| s10-005 | 10 | tak | **FAIL** | functional: parity claim without a measured value |
| s10-006 | 10 | tak | **FAIL** | functional: parity claim without a measured value |
| s10-007 | 10 | tak | **FAIL** | functional: parity claim without a measured value |
| s10-008 | 10 | tak | **FAIL** | functional: parity claim without a measured value |
| s10-009 | 10 | tak | **FAIL** | functional: parity claim without a measured value |
| s10-010 | 10 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: sync not supported (database contains sharded collections)", "mode": "expected_error"} |
| s10-011 | 10 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: map_info not supported (database contains sharded collections)", "mode": "expected_error"} |
| s10-012 | 10 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: resize_map not supported (database contains sharded collections)", "mode": "expected_error"} |
| s11-001 | 11 | tak | **FAIL** | no single-vs-sharded measured value; only request path (/healthz, /readyz, /readyz/write) |
| s11-002 | 11 | tak | **parity** | functional: parity {"sharded_metrics": {"buckets": 15627, "collection": "sharded", "data_bytes": 10501210, "id_bytes": 46000038, "open_bytes": 4899, "rows": 1000002, "sealed_bytes": 10496311, "sharded": true, "shards": 3}} |
| s11-003 | 11 | tak | **parity** | functional: parity {"sharding": {"aggregate": false, "async_index_jobs": false, "backup_includes_shards": false, "bulk_by_ids": false, "create_collection": true, "cross_shard_writes": false, "cursor_pagination": false, "enabled": true, "global_sort": true,... |
| s11-004 | 11 | tak | **FAIL** | no single-vs-sharded measured value; only request path (/v1/server) |
| s11-005 | 11 | tak | **FAIL** | no single-vs-sharded measured value; only request path (/v1/network, firewall) |
| s11-006 | 11 | tak | **FAIL** | no single-vs-sharded measured value; only request path (/v1/auth) |
| s11-007 | 11 | nie | **unsupported_operation** | functional: http_expected_error {"body": {"error": {"code": "unsupported_operation", "message": "sharded: backup not supported (database contains sharded collections)"}, "ok": false}, "mode": "http_expected_error", "path": "/v1/backups"} |
| s11-008 | 11 | nie | **unsupported_operation** | functional: http_expected_error {"body": {"error": {"code": "unsupported_operation", "message": "sharded: backup not supported (database contains sharded collections)"}, "ok": false}, "mode": "http_expected_error", "path": "/v1/backups/jobs"} |
| s11-009 | 11 | nie | **unsupported_operation** | functional: http_expected_error {"body": {"error": {"code": "unsupported_operation", "message": "sharded: backup not supported (database contains sharded collections)"}, "ok": false}, "mode": "http_expected_error", "path": "/v1/backups/jobs/:id/run"} |
| s11-010 | 11 | nie | **unsupported_operation** | functional: http_expected_error {"body": {"error": {"code": "unsupported_operation", "message": "sharded: backup not supported (database contains sharded collections)"}, "ok": false}, "mode": "http_expected_error", "path": "/v1/backups/keygen"} |
| s11-011 | 11 | nie | **unsupported_operation** | functional: http_expected_error {"body": {"error": {"code": "unsupported_operation", "message": "sharded: import not supported (database contains sharded collections)"}, "ok": false}, "mode": "http_expected_error", "path": "/v1/import"} |
| s11-012 | 11 | nie | **unsupported_operation** | functional: http_expected_error {"body": {"error": {"code": "unsupported_operation", "message": "sharded: import not supported (database contains sharded collections)"}, "ok": false}, "mode": "http_expected_error", "path": "/v1/import/run"} |
| s11-013 | 11 | nie | **unsupported_operation** | functional: http_expected_error {"body": {"error": {"code": "unsupported_operation", "message": "sharded: restore not supported (database contains sharded collections)"}, "ok": false}, "mode": "http_expected_error", "path": "/v1/restore/preflight"} |
| s11-014 | 11 | nie | **unsupported_operation** | functional: http_expected_error {"body": {"error": {"code": "unsupported_operation", "message": "sharded: restore not supported (database contains sharded collections)"}, "ok": false}, "mode": "http_expected_error", "path": "/v1/restore"} |
| s12-001 | 12 | nie | **unsupported_operation** | functional: http_expected_error {"mode": "http_expected_error", "path": "/v1/replication/status"} |
| s12-002 | 12 | nie | **unsupported_operation** | functional: http_expected_error {"mode": "http_expected_error", "path": "/v1/replication/changes"} |
| s12-003 | 12 | nie | **unsupported_operation** | functional: http_expected_error {"mode": "http_expected_error", "path": "/v1/replication/snapshot"} |
| s12-004 | 12 | nie | **unsupported_operation** | functional: http_expected_error {"mode": "http_expected_error", "path": "/v1/replication/snapshot-sidecar"} |
| s12-005 | 12 | nie | **unsupported_operation** | functional: http_expected_error {"mode": "http_expected_error", "path": "/v1/replication/prune"} |
| s12-006 | 12 | nie | **unsupported_operation** | functional: http_expected_error {"mode": "http_expected_error", "path": "/v1/replication/acks"} |
| s12-007 | 12 | nie | **unsupported_operation** | functional: http_expected_error {"mode": "http_expected_error", "path": "/v1/replication/primary"} |
| s12-008 | 12 | nie | **unsupported_operation** | functional: http_expected_error {"mode": "http_expected_error", "path": "/v1/replication/pause"} |
| s12-009 | 12 | nie | **unsupported_operation** | functional: http_expected_error {"mode": "http_expected_error", "path": "/v1/replication/pair"} |
| s12-010 | 12 | nie | **unsupported_operation** | functional: http_expected_error {"mode": "http_expected_error", "path": "/v1/replication/status"} |
| s12-011 | 12 | nie | **unsupported_operation** | functional: http_expected_error {"mode": "http_expected_error", "path": "/v1/replication/status"} |
| s12-012 | 12 | nie | **unsupported_operation** | functional: http_expected_error {"mode": "http_expected_error", "path": "/v1/replication/status"} |
| s13-001 | 13 | nie | **unsupported_operation** | functional: mongo_expected_error {"command": "listCollections", "mode": "mongo_expected_error"} |
| s13-002 | 13 | nie | **unsupported_operation** | functional: mongo_expected_error {"commands": ["create", "drop"], "mode": "mongo_expected_error"} |
| s13-003 | 13 | nie | **unsupported_operation** | functional: mongo_expected_error {"command": "find", "mode": "mongo_expected_error"} |
| s13-004 | 13 | nie | **unsupported_operation** | functional: mongo_expected_error {"commands": ["insert", "update", "delete", "findAndModify"], "mode": "mongo_expected_error"} |
| s13-005 | 13 | nie | **unsupported_operation** | functional: mongo_expected_error {"commands": ["count", "distinct", "aggregate"], "mode": "mongo_expected_error"} |
| s13-006 | 13 | nie | **unsupported_operation** | functional: mongo_expected_error {"commands": ["createIndexes", "listIndexes", "dropIndexes"], "mode": "mongo_expected_error"} |
| s13-007 | 13 | tak | **FAIL** | no single-vs-sharded measured value; only commands (hello, buildInfo, getParameter) |
| s13-008 | 13 | nie | **unsupported_operation** | functional: mongo_expected_error {"commands": ["listDatabases", "dbStats", "collStats"], "mode": "mongo_expected_error"} |
| s13-009 | 13 | nie | **unsupported_operation** | functional: mongo_expected_error {"command": "commitTransaction", "mode": "mongo_expected_error"} |
| s14-001 | 14 | tak | **FAIL** | no single-vs-sharded measured value; only request path (/v1/server) |
| s14-002 | 14 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: database_stats not supported (database contains sharded collections)", "mode": "expected_error"} |
| s14-003 | 14 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: database_stats not supported (database contains sharded collections)", "mode": "expected_error"} |
| s14-004 | 14 | nie | **unsupported_operation** | functional: http_exec_expected_error {"mode": "http_exec_expected_error", "op": "sql", "path": "/v1/exec"} |
| s14-005 | 14 | tak | **parity** | functional: parity {"payload": {"filter": {"_id": "d0000001"}, "op": "find"}} |
| s14-006 | 14 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: map_info not supported (database contains sharded collections)", "mode": "expected_error"} |
| s14-007 | 14 | nie | **FAIL** | backlog: import returns typed 501, but real GUI/API export was not exercised (T17a) |
| s14-008 | 14 | nie | **unsupported_operation** | functional: http_expected_error {"mode": "http_expected_error", "path": "/v1/backups"} |
| s14-009 | 14 | nie | **unsupported_operation** | functional: http_expected_error {"mode": "http_expected_error", "path": "/v1/import"} |
| s14-010 | 14 | nie | **unsupported_operation** | functional: http_exec_expected_error {"mode": "http_exec_expected_error", "op": "get_collection_events", "path": "/v1/exec"} |
| s14-011 | 14 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: list_streams not supported (no_global_sequence)", "mode": "expected_error"} |
| s14-012 | 14 | nie | **unsupported_operation** | functional: http_exec_expected_error {"mode": "http_exec_expected_error", "op": "get_graph", "path": "/v1/exec"} |
| s14-013 | 14 | nie | **unsupported_operation** | functional: http_expected_error {"mode": "http_expected_error", "path": "/v1/replication/status"} |
| s14-014 | 14 | nie | **unsupported_operation** | functional: http_expected_error {"mode": "http_expected_error", "path": "/v1/replication/status"} |
| s14-015 | 14 | tak | **FAIL** | no single-vs-sharded measured value; only request path (/v1/network) |
| s14-016 | 14 | tak | **FAIL** | no single-vs-sharded measured value; only request path (/v1/auth) |
| s14-017 | 14 | tak | **FAIL** | no single-vs-sharded measured value; only op list_collections |
| s14-018 | 14 | tak | **parity** | functional: parity {"create": "sharded", "drop": true} |
| s14-019 | 14 | tak | **parity** | functional: parity {"payload": {"filter": {"_id": "d0000003"}, "op": "find"}} |
| s14-020 | 14 | tak | **parity** | functional: parity {"payload": {"op": "list_indexes"}} |
| s14-021 | 14 | nie | **unsupported_operation** | functional: http_exec_expected_error {"mode": "http_exec_expected_error", "op": "get_collection_events", "path": "/v1/exec"} |
| s14-022 | 14 | nie | **unsupported_operation** | functional: http_exec_expected_error {"mode": "http_exec_expected_error", "op": "search", "path": "/v1/exec"} |
| s14-023 | 14 | tak | **parity** | functional: parity {"payload": {"op": "aggregate", "pipeline": [{"$group": {"_id": "$g", "n": {"$sum": 1}}}, {"$sort": {"_id": 1}}]}} |
| s14-024 | 14 | tak | **parity** | functional: parity {"schema_fields": ["_id", "g", "status", "ts", "v"]} |
| s14-025 | 14 | nie | **unsupported_operation** | functional: http_exec_expected_error {"mode": "http_exec_expected_error", "op": "get_collection_metrics", "path": "/v1/exec"} |
| s14-026 | 14 | nie | **unsupported_operation** | functional: http_exec_expected_error {"mode": "http_exec_expected_error", "op": "get_collection_columnar", "path": "/v1/exec"} |
| s14-027 | 14 | nie | **unsupported_operation** | functional: http_exec_expected_error {"mode": "http_exec_expected_error", "op": "get_collection_history", "path": "/v1/exec"} |
| s14-028 | 14 | tak | **FAIL** | backlog: JSON rows were exercised, not CSV without offset (T17b) |
| s14-029 | 14 | nie | **unsupported_operation** | functional: http_expected_error {"mode": "http_expected_error", "path": "/v1/import"} |
| s14-030 | 14 | nie | **unsupported_operation** | functional: expected_error {"code": "unsupported_operation", "message": "sharded: update not supported (without exact `_id` touches multiple shards (multi=true))", "mode": "expected_error"} |
| s15-001 | 15 | tak | **parity** | artifact: parity-gate-final.log |
| s15-002 | 15 | tak | **parity** | artifact: section15-parity-ops.log |
| s15-003 | 15 | tak | **parity** | artifact: parity-gate-summary.md |
| s15-004 | 15 | tak | **parity** | artifact: section15-point-mutation.log |
| s15-005 | 15 | tak | **parity** | artifact: section15-find-filter-col.log |
| s15-006 | 15 | tak | **parity** | artifact: parity-gate-final.log |
| s15-007 | 15 | tak | **parity** | artifact: workspace-test-final.log |
| s15-008 | 15 | tak | **parity** | artifact: clippy-final.log |
| s16-001 | 16 | tak | **parity** | artifact: workspace-test-final.log: sharded_point_ops_and_scatter_find |
| s16-002 | 16 | tak | **parity** | artifact: workspace-test-final.log: sharded_duplicate_and_cross_shard_writes_are_rejected |
| s16-003 | 16 | tak | **parity** | artifact: workspace-test-final.log: sharded_skip_and_limit_are_applied_globally |
| s16-004 | 16 | tak | **parity** | artifact: workspace-test-final.log: sharded_empty_shards_do_not_break_scans_or_reopen |
| s16-005 | 16 | tak | **parity** | artifact: workspace-test-final.log: sharded_open_reports_missing_corrupt_and_incomplete_catalogs |
| s16-006 | 16 | tak | **parity** | artifact: workspace-test-final.log: sharded_catalog_reopens_and_keeps_shards |
| s16-007 | 16 | tak | **parity** | artifact: workspace-test-final.log: sharded_interrupted_batch_can_resume_after_reopen |
| s16-008 | 16 | tak | **parity** | artifact: workspace-test-final.log: sharded_insert_many_partial_failure_can_be_retried |
| s16-009 | 16 | tak | **parity** | artifact: workspace-test-final.log: sharded_shard_key_change_is_rejected_in_place |
| s16-010 | 16 | tak | **parity** | artifact: workspace-test-final.log: sharded_add_or_remove_shard_requires_a_new_catalog |
| s17-001 | 17 | tak | **parity** | artifact: 1M point p50=0.270ms p95=0.493ms p99=16.363ms n=100; 100M point p50=0.014ms p95=0.022ms p99=12.654ms n=100 |
| s17-002 | 17 | tak | **parity** | artifact: 1M find_sort_skip rows=100 ms=1074.297; 100M find_limit_100 find_limit_100 rows=100 ms=19.329 p50=19.329 min=16.906 max=23.320 runs=5 |
| s17-003 | 17 | tak | **parity** | artifact: cursor drain: functional s02-006/s02-007 |
| s17-004 | 17 | tak | **parity** | artifact: 1M aggregate_group rows=1 docs=1000000 ms=44.613 p50=44.613 min=44.613 max=44.613 ns_doc=44.613 runs=1; 100M aggregate_group rows=4 docs=99999995 ms=325.690 p50=325.690 min=325.690 max=325.690 ns_doc=3.257 runs=1 |
| s17-005 | 17 | tak | **parity** | artifact: 1M write_insert_many docs=800 batches=1 total_ms=69.174 per_batch_ms=69.174; 100M write_insert_many docs=800 batches=1 total_ms=10.742 per_batch_ms=10.742 |
| s17-006 | 17 | tak | **parity** | artifact: 1M write_update_single p50=0.935ms p95=1.388ms n=200; write_delete_single p50=1.089ms p95=1.587ms n=1000; write_update_multi error=sharded: update not supported (without exact `_id` touches multiple shards (multi=true)); write_delete_multi error=sharded: delete not supported (without exact `_id` touches multiple shards (multi=true)); 100M update write_update_single p50=0.842ms p95=1.134ms n=200; delete write_delete_single p50=1.085ms p95=1.661ms n=1000 |
| s17-007 | 17 | tak | **parity** | artifact: 1M write_index_build ms=3040.877; 100M write_index_build ms=246707.747 |
| s17-008 | 17 | tak | **FAIL** | backlog T19b: real fuzzy/vector was not exercised beyond the capability probe |
| s17-009 | 17 | nie | **unsupported_operation** | artifact: backup/restore HTTP 501 typed unsupported (s11-007/s11-013) |
| s17-010 | 17 | nie | **unsupported_operation** | artifact: replication HTTP 501 typed unsupported (s12-001) |
| s17-011 | 17 | tak | **FAIL** | backlog T19b: CPU/RSS measured only at 1M; 100M CPU/RSS missing |
| s17-012 | 17 | tak | **parity** | artifact: shard_bench 1M/100M read+write logs contain no Error/panic/OOM/timeout |
| s17-013 | 17 | tak | **parity** | artifact: 10M single and 100M sharded comparison logs |
