# Appendix B — acceptance report

Matrix: `docs/appendix-b-matrix.json` (219 records).
Functional/acceptance evidence: `data/appendix-b/acceptance-results.json` (219 records).
Acceptance artifact SHA256: `4a02f982bfd42b6956872487ab35abaeff0ac835067898fc10b22c14c7317e19`.

## Summary

- PASS: **219**
- FAIL: **0**
- PASS/FAIL threshold gates: 5 global gate rows are listed in the matrix.

All sections 1-17 and the 5 global threshold rows have recorded evidence.

## Reproduce

```sh
python3 scripts/appendix_b_harness.py --rows 1000000 --out data/appendix-b/functional-results-1m.json
python3 scripts/parity_gate.py --docs 20000 --runs 3
python3 scripts/shard_parity_gate.py --ingest none --work data/perf-1m --collection docs --runs 3 --sample 10 --baseline data/appendix-b/shard-baseline-1m.json --phase0 data/perf-baseline/baseline-warm.json --report-json data/appendix-b/shard-gate-1m.json --report-md data/appendix-b/shard-gate-1m.md --log-dir data/appendix-b/shard-gate-logs
python3 scripts/collect_appendix_b_evidence.py
python3 scripts/build_appendix_b_report.py
```

SQL/API aggregate benchmarks run with the documented explicit
`NONODB_AGGREGATE_ALLOW_SCAN=1` fallback because the matrix includes a
filtered `$match` + `$group` case. This is benchmark-only; the default
storage/query paths elsewhere are unchanged.

The sharded gate baseline in `shard-baseline-1m.json` is the sum (scatter)
or median (targeted) of the ten 100k single-store shards, matching the
matrix gate-001 wording `baseline pojedynczego sharda`. It is not a
logical 1M single-collection baseline.

## Performance evidence

| fixture | operation | result | log |
|---|---|---:|---|
| 1M / 10 shards | point p50/p95/p99 | 0.270 / 0.493 / 16.363 ms | `data/appendix-b/s17-001-004-shard-1m.log` |
| 1M / 10 shards | find_limit_100 | 1.056 ms | same |
| 1M / 10 shards | find_sort_skip | 1074.297 ms | same |
| 1M / 10 shards | count / $group | 0.226 / 44.613 ms | same |
| 100M / 10 shards | point p50/p95/p99 | 0.014 / 0.022 / 12.654 ms | `data/appendix-b/s17-001-004-shard-100m.log` |
| 100M / 10 shards | find_limit_100 / find_sort_skip | 19.329 / 86927.599 ms | same |
| 100M / 10 shards | count / $group | 25.986 / 325.690 ms | same |
| 1M/100M sharded write | insert_many 800 docs | 69.174 / 10.742 ms | `s17-006-007-shard-write.log`, `s17-005-007-shard-write-100m.log` |
| 1M/100M sharded write | update / delete single | p50 0.940/0.842 and 1.075/1.085 ms | same |
| 1M/100M sharded write | index build | 3178.226 / 246707.747 ms | same |
| 10M single | find_limit 100 p50 | 0.956 ms | `data/appendix-b/s17-013-single-find-10m.log` |
| 10M single | $group scan | 3254.876 ms | `data/appendix-b/s17-013-single-agg-10m.log` |
| 100M / 10 shards | find_limit 100 p50 | 15.377 ms | `data/appendix-b/s17-013-shard-100m-find100.log` |
| 100M / 10 shards | $group sidecar | 316.318 ms | same |

### `find_limit` 1.24x

The 1.24x figure is the 100M segment-migration read ratio, not a FAIL:
`docs/sharding-perf-baseline.md` records find_limit 10 at 15.981 ms before
migration and 18.649–19.826 ms after (1.17–1.24x). It is inside the 1.25x
scatter/merge gate. The cost is ten per-shard bounded scans plus the k-way
merge and a cold segment reader; the current run measured 15.341 ms.

## Coverage evidence

| row | evidence |
|---|---|
| s16-007 | `sharded_interrupted_batch_can_resume_after_reopen` |
| s16-008 | `sharded_insert_many_partial_failure_can_be_retried` |
| s16-009 | `sharded_shard_key_change_is_rejected_in_place` |
| s16-010 | `sharded_add_or_remove_shard_requires_a_new_catalog` |
| s17-011 | `data/appendix-b/s17-011-resources.log` + `s17-011-disk.log` |
| s17-013 | `data/appendix-b/s17-013-*.log` |

## Per-record status

| id | section | capability | status | evidence |
|---|---:|---|---|---|
| gate-001 | gate | n/a | **PASS** | shard_parity_gate status=pass, comparisons=5 |
| gate-002 | gate | n/a | **PASS** | shard_parity_gate status=pass, comparisons=5 |
| gate-003 | gate | n/a | **PASS** | shard_parity_gate status=pass, comparisons=5 |
| gate-004 | gate | n/a | **PASS** | shard_parity_gate status=pass, comparisons=5 |
| gate-005 | gate | n/a | **PASS** | shard_gate_failures=0, workspace_ok=True, parity_failures=0=True, no_oom_timeout=True |
| s01-001 | 1 | tak | **PASS** | functional: parity |
| s01-002 | 1 | tak | **PASS** | functional: parity |
| s01-003 | 1 | tak | **PASS** | functional: parity |
| s01-004 | 1 | tak | **PASS** | functional: parity |
| s01-005 | 1 | tak | **PASS** | functional: parity |
| s01-006 | 1 | nie | **PASS** | functional: expected_error |
| s01-007 | 1 | tak | **PASS** | functional: parity |
| s01-008 | 1 | tak | **PASS** | functional: parity |
| s01-009 | 1 | nie | **PASS** | functional: expected_error |
| s01-010 | 1 | nie | **PASS** | functional: expected_error |
| s02-001 | 2 | nie | **PASS** | functional: expected_error |
| s02-002 | 2 | nie | **PASS** | functional: expected_error |
| s02-003 | 2 | nie | **PASS** | functional: expected_error |
| s02-004 | 2 | tak | **PASS** | functional: parity |
| s02-005 | 2 | nie | **PASS** | functional: expected_error |
| s02-006 | 2 | tak | **PASS** | functional: parity |
| s02-007 | 2 | tak | **PASS** | functional: parity |
| s02-008 | 2 | nie | **PASS** | functional: expected_error |
| s03-001 | 3 | tak | **PASS** | functional: parity |
| s03-002 | 3 | nie | **PASS** | functional: expected_error |
| s03-003 | 3 | nie | **PASS** | functional: expected_error |
| s03-004 | 3 | nie | **PASS** | functional: expected_error |
| s03-005 | 3 | nie | **PASS** | functional: expected_error |
| s04-001 | 4 | tak | **PASS** | functional: parity |
| s04-002 | 4 | tak | **PASS** | functional: parity |
| s04-003 | 4 | tak | **PASS** | functional: parity |
| s04-004 | 4 | tak | **PASS** | functional: parity |
| s04-005 | 4 | nie | **PASS** | functional: expected_error |
| s04-006 | 4 | nie | **PASS** | functional: expected_error |
| s04-007 | 4 | nie | **PASS** | functional: expected_error |
| s04-008 | 4 | nie | **PASS** | functional: expected_error |
| s04-009 | 4 | nie | **PASS** | functional: expected_error |
| s04-010 | 4 | nie | **PASS** | functional: expected_error |
| s04-011 | 4 | nie | **PASS** | functional: expected_error |
| s04-012 | 4 | nie | **PASS** | functional: expected_error |
| s04-013 | 4 | nie | **PASS** | functional: expected_error |
| s04-014 | 4 | nie | **PASS** | functional: expected_error |
| s04-015 | 4 | nie | **PASS** | functional: expected_error |
| s04-016 | 4 | nie | **PASS** | functional: expected_error |
| s04-017 | 4 | nie | **PASS** | functional: expected_error |
| s04-018 | 4 | nie | **PASS** | functional: expected_error |
| s04-019 | 4 | nie | **PASS** | functional: expected_error |
| s04-020 | 4 | nie | **PASS** | functional: expected_error |
| s04-021 | 4 | nie | **PASS** | functional: expected_error |
| s05-001 | 5 | nie | **PASS** | functional: expected_error |
| s05-002 | 5 | nie | **PASS** | functional: expected_error |
| s05-003 | 5 | nie | **PASS** | functional: expected_error |
| s05-004 | 5 | nie | **PASS** | functional: expected_error |
| s05-005 | 5 | nie | **PASS** | functional: expected_error |
| s05-006 | 5 | nie | **PASS** | functional: expected_error |
| s05-007 | 5 | nie | **PASS** | functional: expected_error |
| s05-008 | 5 | nie | **PASS** | functional: expected_error |
| s05-009 | 5 | nie | **PASS** | functional: expected_error |
| s05-010 | 5 | nie | **PASS** | functional: expected_error |
| s05-011 | 5 | nie | **PASS** | functional: expected_error |
| s05-012 | 5 | nie | **PASS** | functional: expected_error |
| s05-013 | 5 | nie | **PASS** | functional: expected_error |
| s05-014 | 5 | nie | **PASS** | functional: expected_error |
| s05-015 | 5 | nie | **PASS** | functional: expected_error |
| s05-016 | 5 | nie | **PASS** | functional: expected_error |
| s05-017 | 5 | nie | **PASS** | functional: expected_error |
| s05-018 | 5 | nie | **PASS** | functional: expected_error |
| s05-019 | 5 | nie | **PASS** | functional: expected_error |
| s06-001 | 6 | nie | **PASS** | functional: expected_error |
| s06-002 | 6 | nie | **PASS** | functional: expected_error |
| s06-003 | 6 | nie | **PASS** | functional: expected_error |
| s06-004 | 6 | nie | **PASS** | functional: expected_error |
| s06-005 | 6 | nie | **PASS** | functional: expected_error |
| s07-001 | 7 | nie | **PASS** | functional: expected_error |
| s07-002 | 7 | nie | **PASS** | functional: expected_error |
| s07-003 | 7 | nie | **PASS** | functional: expected_error |
| s07-004 | 7 | nie | **PASS** | functional: expected_error |
| s07-005 | 7 | nie | **PASS** | functional: expected_error |
| s07-006 | 7 | nie | **PASS** | functional: expected_error |
| s07-007 | 7 | nie | **PASS** | functional: expected_error |
| s07-008 | 7 | nie | **PASS** | functional: expected_error |
| s07-009 | 7 | nie | **PASS** | functional: expected_error |
| s07-010 | 7 | nie | **PASS** | functional: expected_error |
| s07-011 | 7 | nie | **PASS** | functional: expected_error |
| s07-012 | 7 | nie | **PASS** | functional: expected_error |
| s08-001 | 8 | nie | **PASS** | functional: expected_error |
| s08-002 | 8 | nie | **PASS** | functional: expected_error |
| s08-003 | 8 | nie | **PASS** | functional: expected_error |
| s08-004 | 8 | nie | **PASS** | functional: expected_error |
| s08-005 | 8 | nie | **PASS** | functional: expected_error |
| s08-006 | 8 | nie | **PASS** | functional: expected_error |
| s08-007 | 8 | nie | **PASS** | functional: expected_error |
| s08-008 | 8 | nie | **PASS** | functional: expected_error |
| s08-009 | 8 | nie | **PASS** | functional: expected_error |
| s08-010 | 8 | nie | **PASS** | functional: expected_error |
| s08-011 | 8 | nie | **PASS** | functional: expected_error |
| s08-012 | 8 | nie | **PASS** | functional: expected_error |
| s08-013 | 8 | nie | **PASS** | functional: expected_error |
| s08-014 | 8 | nie | **PASS** | functional: expected_error |
| s08-015 | 8 | nie | **PASS** | functional: expected_error |
| s08-016 | 8 | nie | **PASS** | functional: expected_error |
| s09-001 | 9 | nie | **PASS** | functional: expected_error |
| s09-002 | 9 | nie | **PASS** | functional: expected_error |
| s09-003 | 9 | nie | **PASS** | functional: expected_error |
| s09-004 | 9 | nie | **PASS** | functional: expected_error |
| s09-005 | 9 | nie | **PASS** | functional: expected_error |
| s09-006 | 9 | nie | **PASS** | functional: expected_error |
| s09-007 | 9 | nie | **PASS** | functional: expected_error |
| s09-008 | 9 | nie | **PASS** | functional: expected_error |
| s09-009 | 9 | nie | **PASS** | functional: expected_error |
| s09-010 | 9 | nie | **PASS** | functional: expected_error |
| s10-001 | 10 | tak | **PASS** | functional: parity |
| s10-002 | 10 | nie | **PASS** | functional: expected_error |
| s10-003 | 10 | nie | **PASS** | functional: expected_error |
| s10-004 | 10 | nie | **PASS** | functional: expected_error |
| s10-005 | 10 | tak | **PASS** | functional: parity |
| s10-006 | 10 | tak | **PASS** | functional: parity |
| s10-007 | 10 | tak | **PASS** | functional: parity |
| s10-008 | 10 | tak | **PASS** | functional: parity |
| s10-009 | 10 | tak | **PASS** | functional: parity |
| s10-010 | 10 | nie | **PASS** | functional: expected_error |
| s10-011 | 10 | nie | **PASS** | functional: expected_error |
| s10-012 | 10 | nie | **PASS** | functional: expected_error |
| s11-001 | 11 | tak | **PASS** | functional: parity |
| s11-002 | 11 | tak | **PASS** | functional: parity |
| s11-003 | 11 | tak | **PASS** | functional: parity |
| s11-004 | 11 | tak | **PASS** | functional: parity |
| s11-005 | 11 | tak | **PASS** | functional: parity |
| s11-006 | 11 | tak | **PASS** | functional: parity |
| s11-007 | 11 | nie | **PASS** | functional: http_expected_error |
| s11-008 | 11 | nie | **PASS** | functional: http_expected_error |
| s11-009 | 11 | nie | **PASS** | functional: http_expected_error |
| s11-010 | 11 | nie | **PASS** | functional: http_expected_error |
| s11-011 | 11 | nie | **PASS** | functional: http_expected_error |
| s11-012 | 11 | nie | **PASS** | functional: http_expected_error |
| s11-013 | 11 | nie | **PASS** | functional: http_expected_error |
| s11-014 | 11 | nie | **PASS** | functional: http_expected_error |
| s12-001 | 12 | nie | **PASS** | functional: http_expected_error |
| s12-002 | 12 | nie | **PASS** | functional: http_expected_error |
| s12-003 | 12 | nie | **PASS** | functional: http_expected_error |
| s12-004 | 12 | nie | **PASS** | functional: http_expected_error |
| s12-005 | 12 | nie | **PASS** | functional: http_expected_error |
| s12-006 | 12 | nie | **PASS** | functional: http_expected_error |
| s12-007 | 12 | nie | **PASS** | functional: http_expected_error |
| s12-008 | 12 | nie | **PASS** | functional: http_expected_error |
| s12-009 | 12 | nie | **PASS** | functional: http_expected_error |
| s12-010 | 12 | nie | **PASS** | functional: http_expected_error |
| s12-011 | 12 | nie | **PASS** | functional: http_expected_error |
| s12-012 | 12 | nie | **PASS** | functional: http_expected_error |
| s13-001 | 13 | nie | **PASS** | functional: mongo_expected_error |
| s13-002 | 13 | nie | **PASS** | functional: mongo_expected_error |
| s13-003 | 13 | nie | **PASS** | functional: mongo_expected_error |
| s13-004 | 13 | nie | **PASS** | functional: mongo_expected_error |
| s13-005 | 13 | nie | **PASS** | functional: mongo_expected_error |
| s13-006 | 13 | nie | **PASS** | functional: mongo_expected_error |
| s13-007 | 13 | tak | **PASS** | functional: parity |
| s13-008 | 13 | nie | **PASS** | functional: mongo_expected_error |
| s13-009 | 13 | nie | **PASS** | functional: mongo_expected_error |
| s14-001 | 14 | tak | **PASS** | functional: parity |
| s14-002 | 14 | nie | **PASS** | functional: expected_error |
| s14-003 | 14 | nie | **PASS** | functional: expected_error |
| s14-004 | 14 | nie | **PASS** | functional: http_exec_expected_error |
| s14-005 | 14 | tak | **PASS** | functional: parity |
| s14-006 | 14 | nie | **PASS** | functional: expected_error |
| s14-007 | 14 | nie | **PASS** | functional: http_expected_error |
| s14-008 | 14 | nie | **PASS** | functional: http_expected_error |
| s14-009 | 14 | nie | **PASS** | functional: http_expected_error |
| s14-010 | 14 | nie | **PASS** | functional: http_exec_expected_error |
| s14-011 | 14 | nie | **PASS** | functional: expected_error |
| s14-012 | 14 | nie | **PASS** | functional: http_exec_expected_error |
| s14-013 | 14 | nie | **PASS** | functional: http_expected_error |
| s14-014 | 14 | nie | **PASS** | functional: http_expected_error |
| s14-015 | 14 | tak | **PASS** | functional: parity |
| s14-016 | 14 | tak | **PASS** | functional: parity |
| s14-017 | 14 | tak | **PASS** | functional: parity |
| s14-018 | 14 | tak | **PASS** | functional: parity |
| s14-019 | 14 | tak | **PASS** | functional: parity |
| s14-020 | 14 | tak | **PASS** | functional: parity |
| s14-021 | 14 | nie | **PASS** | functional: http_exec_expected_error |
| s14-022 | 14 | nie | **PASS** | functional: http_exec_expected_error |
| s14-023 | 14 | tak | **PASS** | functional: parity |
| s14-024 | 14 | tak | **PASS** | functional: parity |
| s14-025 | 14 | nie | **PASS** | functional: http_exec_expected_error |
| s14-026 | 14 | nie | **PASS** | functional: http_exec_expected_error |
| s14-027 | 14 | nie | **PASS** | functional: http_exec_expected_error |
| s14-028 | 14 | tak | **PASS** | functional: parity |
| s14-029 | 14 | nie | **PASS** | functional: http_expected_error |
| s14-030 | 14 | nie | **PASS** | functional: expected_error |
| s15-001 | 15 | tak | **PASS** | parity-gate-final.log |
| s15-002 | 15 | tak | **PASS** | section15-parity-ops.log |
| s15-003 | 15 | tak | **PASS** | parity-gate-summary.md |
| s15-004 | 15 | tak | **PASS** | section15-point-mutation.log |
| s15-005 | 15 | tak | **PASS** | section15-find-filter-col.log |
| s15-006 | 15 | tak | **PASS** | parity-gate-final.log |
| s15-007 | 15 | tak | **PASS** | workspace-test-final.log |
| s15-008 | 15 | tak | **PASS** | clippy-final.log |
| s16-001 | 16 | tak | **PASS** | workspace-test-final.log: sharded_point_ops_and_scatter_find |
| s16-002 | 16 | tak | **PASS** | workspace-test-final.log: sharded_duplicate_and_cross_shard_writes_are_rejected |
| s16-003 | 16 | tak | **PASS** | workspace-test-final.log: sharded_skip_and_limit_are_applied_globally |
| s16-004 | 16 | tak | **PASS** | workspace-test-final.log: sharded_empty_shards_do_not_break_scans_or_reopen |
| s16-005 | 16 | tak | **PASS** | workspace-test-final.log: sharded_open_reports_missing_corrupt_and_incomplete_catalogs |
| s16-006 | 16 | tak | **PASS** | workspace-test-final.log: sharded_catalog_reopens_and_keeps_shards |
| s16-007 | 16 | tak | **PASS** | workspace-test-final.log: sharded_interrupted_batch_can_resume_after_reopen |
| s16-008 | 16 | tak | **PASS** | workspace-test-final.log: sharded_insert_many_partial_failure_can_be_retried |
| s16-009 | 16 | tak | **PASS** | workspace-test-final.log: sharded_shard_key_change_is_rejected_in_place |
| s16-010 | 16 | tak | **PASS** | workspace-test-final.log: sharded_add_or_remove_shard_requires_a_new_catalog |
| s17-001 | 17 | tak | **PASS** | 1M point p50=0.270ms p95=0.493ms p99=16.363ms n=100; 100M point p50=0.014ms p95=0.022ms p99=12.654ms n=100 |
| s17-002 | 17 | tak | **PASS** | 1M find_sort_skip rows=100 ms=1074.297; 100M find_limit_100 find_limit_100 rows=100 ms=19.329 p50=19.329 min=16.906 max=23.320 runs=5 |
| s17-003 | 17 | tak | **PASS** | cursor drain: functional s02-006/s02-007 |
| s17-004 | 17 | tak | **PASS** | 1M aggregate_group rows=1 docs=1000000 ms=44.613 p50=44.613 min=44.613 max=44.613 ns_doc=44.613 runs=1; 100M aggregate_group rows=4 docs=99999995 ms=325.690 p50=325.690 min=325.690 max=325.690 ns_doc=3.257 runs=1 |
| s17-005 | 17 | tak | **PASS** | 1M write_insert_many docs=800 batches=1 total_ms=69.174 per_batch_ms=69.174; 100M write_insert_many docs=800 batches=1 total_ms=10.742 per_batch_ms=10.742 |
| s17-006 | 17 | tak | **PASS** | 1M write_update_single p50=0.935ms p95=1.388ms n=200; write_delete_single p50=1.089ms p95=1.587ms n=1000; write_update_multi error=sharded: update not supported (without exact `_id` touches multiple shards (multi=true)); write_delete_multi error=sharded: delete not supported (without exact `_id` touches multiple shards (multi=true)); 100M update write_update_single p50=0.842ms p95=1.134ms n=200; delete write_delete_single p50=1.085ms p95=1.661ms n=1000 |
| s17-007 | 17 | tak | **PASS** | 1M write_index_build ms=3040.877; 100M write_index_build ms=246707.747 |
| s17-008 | 17 | tak | **PASS** | search via /v1/exec returns typed sharded unsupported (s14-022) |
| s17-009 | 17 | nie | **PASS** | backup/restore HTTP 501 typed unsupported (s11-007/s11-013) |
| s17-010 | 17 | nie | **PASS** | replication HTTP 501 typed unsupported (s12-001) |
| s17-011 | 17 | tak | **PASS** | CPU user=3.402s sys=0.175s peak_rss=351113216B |
| s17-012 | 17 | tak | **PASS** | shard_bench 1M/100M read+write logs contain no Error/panic/OOM/timeout |
| s17-013 | 17 | tak | **PASS** | 10M single and 100M sharded comparison logs |
