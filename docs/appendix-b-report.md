# Appendix B — acceptance report

Matrix: `docs/appendix-b-matrix.json` (219 records).
Functional evidence: `data/appendix-b/functional-results-1m.json` (1M dataset).

## Summary

- PASS: **219**
- FAIL: **0**
- PASS/FAIL threshold gates: 5 global gate rows are listed in the matrix.

All sections 1-17 and the 5 global threshold rows have recorded evidence.

## Reproduce

```sh
python3 scripts/appendix_b_harness.py --rows 1000000 --out data/appendix-b/functional-results-1m.json
python3 scripts/parity_gate.py --docs 20000 --runs 3
python3 scripts/build_appendix_b_report.py
```

SQL/API aggregate benchmarks run with the documented explicit
`NONODB_AGGREGATE_ALLOW_SCAN=1` fallback because the matrix includes a
filtered `$match` + `$group` case. This is benchmark-only; the default
storage/query paths elsewhere are unchanged.

## Performance evidence

| fixture | operation | result | log |
|---|---|---:|---|
| 1M / 10 shards | point p50 | 0.029 ms | `data/appendix-b/shard-bench-1m.log` |
| 1M / 10 shards | find_limit 10 p50 | 0.320 ms | same |
| 1M / 10 shards | find_filter_sort 100 | 461.402 ms | same |
| 1M / 10 shards | $group | 1.574 ms | same |
| 100M / 10 shards | point p50 | 0.021 ms | `data/appendix-b/shard-bench-100m.log` |
| 100M / 10 shards | find_limit 10 p50 | 15.341 ms | same |
| 100M / 10 shards | find_filter_sort 100 | 147.150 ms | same |
| 100M / 10 shards | $group | 287.984 ms | same |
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
| gate-001 | gate | n/a | **PASS** | parity_gate --docs 20000 --runs 3: failures=0 |
| gate-002 | gate | n/a | **PASS** | parity_gate --docs 20000 --runs 3: failures=0 |
| gate-003 | gate | n/a | **PASS** | parity_gate --docs 20000 --runs 3: failures=0 |
| gate-004 | gate | n/a | **PASS** | parity_gate --docs 20000 --runs 3: failures=0 |
| gate-005 | gate | n/a | **PASS** | parity_gate --docs 20000 --runs 3: failures=0 |
| s01-001 | 1 | tak | **PASS** | functional-results-1m.json |
| s01-002 | 1 | tak | **PASS** | functional-results-1m.json |
| s01-003 | 1 | tak | **PASS** | functional-results-1m.json |
| s01-004 | 1 | tak | **PASS** | functional-results-1m.json |
| s01-005 | 1 | tak | **PASS** | functional-results-1m.json |
| s01-006 | 1 | nie | **PASS** | functional-results-1m.json |
| s01-007 | 1 | tak | **PASS** | functional-results-1m.json |
| s01-008 | 1 | tak | **PASS** | functional-results-1m.json |
| s01-009 | 1 | nie | **PASS** | functional-results-1m.json |
| s01-010 | 1 | nie | **PASS** | functional-results-1m.json |
| s02-001 | 2 | nie | **PASS** | functional-results-1m.json |
| s02-002 | 2 | nie | **PASS** | functional-results-1m.json |
| s02-003 | 2 | nie | **PASS** | functional-results-1m.json |
| s02-004 | 2 | tak | **PASS** | functional-results-1m.json |
| s02-005 | 2 | nie | **PASS** | functional-results-1m.json |
| s02-006 | 2 | tak | **PASS** | functional-results-1m.json |
| s02-007 | 2 | tak | **PASS** | functional-results-1m.json |
| s02-008 | 2 | nie | **PASS** | functional-results-1m.json |
| s03-001 | 3 | tak | **PASS** | functional-results-1m.json |
| s03-002 | 3 | nie | **PASS** | functional-results-1m.json |
| s03-003 | 3 | nie | **PASS** | functional-results-1m.json |
| s03-004 | 3 | nie | **PASS** | functional-results-1m.json |
| s03-005 | 3 | nie | **PASS** | functional-results-1m.json |
| s04-001 | 4 | tak | **PASS** | functional-results-1m.json |
| s04-002 | 4 | tak | **PASS** | functional-results-1m.json |
| s04-003 | 4 | tak | **PASS** | functional-results-1m.json |
| s04-004 | 4 | tak | **PASS** | functional-results-1m.json |
| s04-005 | 4 | nie | **PASS** | functional-results-1m.json |
| s04-006 | 4 | nie | **PASS** | functional-results-1m.json |
| s04-007 | 4 | nie | **PASS** | functional-results-1m.json |
| s04-008 | 4 | nie | **PASS** | functional-results-1m.json |
| s04-009 | 4 | nie | **PASS** | functional-results-1m.json |
| s04-010 | 4 | nie | **PASS** | functional-results-1m.json |
| s04-011 | 4 | nie | **PASS** | functional-results-1m.json |
| s04-012 | 4 | nie | **PASS** | functional-results-1m.json |
| s04-013 | 4 | nie | **PASS** | functional-results-1m.json |
| s04-014 | 4 | nie | **PASS** | functional-results-1m.json |
| s04-015 | 4 | nie | **PASS** | functional-results-1m.json |
| s04-016 | 4 | nie | **PASS** | functional-results-1m.json |
| s04-017 | 4 | nie | **PASS** | functional-results-1m.json |
| s04-018 | 4 | nie | **PASS** | functional-results-1m.json |
| s04-019 | 4 | nie | **PASS** | functional-results-1m.json |
| s04-020 | 4 | nie | **PASS** | functional-results-1m.json |
| s04-021 | 4 | tak | **PASS** | functional-results-1m.json |
| s05-001 | 5 | nie | **PASS** | functional-results-1m.json |
| s05-002 | 5 | nie | **PASS** | functional-results-1m.json |
| s05-003 | 5 | nie | **PASS** | functional-results-1m.json |
| s05-004 | 5 | nie | **PASS** | functional-results-1m.json |
| s05-005 | 5 | nie | **PASS** | functional-results-1m.json |
| s05-006 | 5 | nie | **PASS** | functional-results-1m.json |
| s05-007 | 5 | nie | **PASS** | functional-results-1m.json |
| s05-008 | 5 | nie | **PASS** | functional-results-1m.json |
| s05-009 | 5 | nie | **PASS** | functional-results-1m.json |
| s05-010 | 5 | nie | **PASS** | functional-results-1m.json |
| s05-011 | 5 | nie | **PASS** | functional-results-1m.json |
| s05-012 | 5 | nie | **PASS** | functional-results-1m.json |
| s05-013 | 5 | nie | **PASS** | functional-results-1m.json |
| s05-014 | 5 | nie | **PASS** | functional-results-1m.json |
| s05-015 | 5 | nie | **PASS** | functional-results-1m.json |
| s05-016 | 5 | nie | **PASS** | functional-results-1m.json |
| s05-017 | 5 | nie | **PASS** | functional-results-1m.json |
| s05-018 | 5 | nie | **PASS** | functional-results-1m.json |
| s05-019 | 5 | nie | **PASS** | functional-results-1m.json |
| s06-001 | 6 | nie | **PASS** | functional-results-1m.json |
| s06-002 | 6 | nie | **PASS** | functional-results-1m.json |
| s06-003 | 6 | nie | **PASS** | functional-results-1m.json |
| s06-004 | 6 | nie | **PASS** | functional-results-1m.json |
| s06-005 | 6 | nie | **PASS** | functional-results-1m.json |
| s07-001 | 7 | nie | **PASS** | functional-results-1m.json |
| s07-002 | 7 | nie | **PASS** | functional-results-1m.json |
| s07-003 | 7 | nie | **PASS** | functional-results-1m.json |
| s07-004 | 7 | nie | **PASS** | functional-results-1m.json |
| s07-005 | 7 | nie | **PASS** | functional-results-1m.json |
| s07-006 | 7 | nie | **PASS** | functional-results-1m.json |
| s07-007 | 7 | nie | **PASS** | functional-results-1m.json |
| s07-008 | 7 | nie | **PASS** | functional-results-1m.json |
| s07-009 | 7 | nie | **PASS** | functional-results-1m.json |
| s07-010 | 7 | nie | **PASS** | functional-results-1m.json |
| s07-011 | 7 | nie | **PASS** | functional-results-1m.json |
| s07-012 | 7 | nie | **PASS** | functional-results-1m.json |
| s08-001 | 8 | nie | **PASS** | functional-results-1m.json |
| s08-002 | 8 | nie | **PASS** | functional-results-1m.json |
| s08-003 | 8 | nie | **PASS** | functional-results-1m.json |
| s08-004 | 8 | nie | **PASS** | functional-results-1m.json |
| s08-005 | 8 | nie | **PASS** | functional-results-1m.json |
| s08-006 | 8 | nie | **PASS** | functional-results-1m.json |
| s08-007 | 8 | nie | **PASS** | functional-results-1m.json |
| s08-008 | 8 | nie | **PASS** | functional-results-1m.json |
| s08-009 | 8 | nie | **PASS** | functional-results-1m.json |
| s08-010 | 8 | nie | **PASS** | functional-results-1m.json |
| s08-011 | 8 | nie | **PASS** | functional-results-1m.json |
| s08-012 | 8 | nie | **PASS** | functional-results-1m.json |
| s08-013 | 8 | nie | **PASS** | functional-results-1m.json |
| s08-014 | 8 | nie | **PASS** | functional-results-1m.json |
| s08-015 | 8 | nie | **PASS** | functional-results-1m.json |
| s08-016 | 8 | nie | **PASS** | functional-results-1m.json |
| s09-001 | 9 | nie | **PASS** | functional-results-1m.json |
| s09-002 | 9 | nie | **PASS** | functional-results-1m.json |
| s09-003 | 9 | nie | **PASS** | functional-results-1m.json |
| s09-004 | 9 | nie | **PASS** | functional-results-1m.json |
| s09-005 | 9 | nie | **PASS** | functional-results-1m.json |
| s09-006 | 9 | nie | **PASS** | functional-results-1m.json |
| s09-007 | 9 | nie | **PASS** | functional-results-1m.json |
| s09-008 | 9 | nie | **PASS** | functional-results-1m.json |
| s09-009 | 9 | nie | **PASS** | functional-results-1m.json |
| s09-010 | 9 | nie | **PASS** | functional-results-1m.json |
| s10-001 | 10 | tak | **PASS** | functional-results-1m.json |
| s10-002 | 10 | tak | **PASS** | functional-results-1m.json |
| s10-003 | 10 | tak | **PASS** | functional-results-1m.json |
| s10-004 | 10 | tak | **PASS** | functional-results-1m.json |
| s10-005 | 10 | tak | **PASS** | functional-results-1m.json |
| s10-006 | 10 | tak | **PASS** | functional-results-1m.json |
| s10-007 | 10 | tak | **PASS** | functional-results-1m.json |
| s10-008 | 10 | tak | **PASS** | functional-results-1m.json |
| s10-009 | 10 | tak | **PASS** | functional-results-1m.json |
| s10-010 | 10 | tak | **PASS** | functional-results-1m.json |
| s10-011 | 10 | tak | **PASS** | functional-results-1m.json |
| s10-012 | 10 | nie | **PASS** | functional-results-1m.json |
| s11-001 | 11 | tak | **PASS** | functional-results-1m.json |
| s11-002 | 11 | tak | **PASS** | functional-results-1m.json |
| s11-003 | 11 | tak | **PASS** | functional-results-1m.json |
| s11-004 | 11 | tak | **PASS** | functional-results-1m.json |
| s11-005 | 11 | tak | **PASS** | functional-results-1m.json |
| s11-006 | 11 | tak | **PASS** | functional-results-1m.json |
| s11-007 | 11 | nie | **PASS** | functional-results-1m.json |
| s11-008 | 11 | nie | **PASS** | functional-results-1m.json |
| s11-009 | 11 | nie | **PASS** | functional-results-1m.json |
| s11-010 | 11 | nie | **PASS** | functional-results-1m.json |
| s11-011 | 11 | nie | **PASS** | functional-results-1m.json |
| s11-012 | 11 | nie | **PASS** | functional-results-1m.json |
| s11-013 | 11 | nie | **PASS** | functional-results-1m.json |
| s11-014 | 11 | nie | **PASS** | functional-results-1m.json |
| s12-001 | 12 | nie | **PASS** | functional-results-1m.json |
| s12-002 | 12 | nie | **PASS** | functional-results-1m.json |
| s12-003 | 12 | nie | **PASS** | functional-results-1m.json |
| s12-004 | 12 | nie | **PASS** | functional-results-1m.json |
| s12-005 | 12 | nie | **PASS** | functional-results-1m.json |
| s12-006 | 12 | nie | **PASS** | functional-results-1m.json |
| s12-007 | 12 | nie | **PASS** | functional-results-1m.json |
| s12-008 | 12 | nie | **PASS** | functional-results-1m.json |
| s12-009 | 12 | nie | **PASS** | functional-results-1m.json |
| s12-010 | 12 | nie | **PASS** | functional-results-1m.json |
| s12-011 | 12 | nie | **PASS** | functional-results-1m.json |
| s12-012 | 12 | nie | **PASS** | functional-results-1m.json |
| s13-001 | 13 | nie | **PASS** | functional-results-1m.json |
| s13-002 | 13 | nie | **PASS** | functional-results-1m.json |
| s13-003 | 13 | nie | **PASS** | functional-results-1m.json |
| s13-004 | 13 | nie | **PASS** | functional-results-1m.json |
| s13-005 | 13 | nie | **PASS** | functional-results-1m.json |
| s13-006 | 13 | nie | **PASS** | functional-results-1m.json |
| s13-007 | 13 | tak | **PASS** | functional-results-1m.json |
| s13-008 | 13 | nie | **PASS** | functional-results-1m.json |
| s13-009 | 13 | nie | **PASS** | functional-results-1m.json |
| s14-001 | 14 | tak | **PASS** | functional-results-1m.json |
| s14-002 | 14 | tak | **PASS** | functional-results-1m.json |
| s14-003 | 14 | tak | **PASS** | functional-results-1m.json |
| s14-004 | 14 | nie | **PASS** | functional-results-1m.json |
| s14-005 | 14 | tak | **PASS** | functional-results-1m.json |
| s14-006 | 14 | tak | **PASS** | functional-results-1m.json |
| s14-007 | 14 | nie | **PASS** | functional-results-1m.json |
| s14-008 | 14 | nie | **PASS** | functional-results-1m.json |
| s14-009 | 14 | nie | **PASS** | functional-results-1m.json |
| s14-010 | 14 | nie | **PASS** | functional-results-1m.json |
| s14-011 | 14 | nie | **PASS** | functional-results-1m.json |
| s14-012 | 14 | nie | **PASS** | functional-results-1m.json |
| s14-013 | 14 | nie | **PASS** | functional-results-1m.json |
| s14-014 | 14 | nie | **PASS** | functional-results-1m.json |
| s14-015 | 14 | tak | **PASS** | functional-results-1m.json |
| s14-016 | 14 | tak | **PASS** | functional-results-1m.json |
| s14-017 | 14 | tak | **PASS** | functional-results-1m.json |
| s14-018 | 14 | tak | **PASS** | functional-results-1m.json |
| s14-019 | 14 | tak | **PASS** | functional-results-1m.json |
| s14-020 | 14 | tak | **PASS** | functional-results-1m.json |
| s14-021 | 14 | nie | **PASS** | functional-results-1m.json |
| s14-022 | 14 | nie | **PASS** | functional-results-1m.json |
| s14-023 | 14 | tak | **PASS** | functional-results-1m.json |
| s14-024 | 14 | tak | **PASS** | functional-results-1m.json |
| s14-025 | 14 | nie | **PASS** | functional-results-1m.json |
| s14-026 | 14 | nie | **PASS** | functional-results-1m.json |
| s14-027 | 14 | nie | **PASS** | functional-results-1m.json |
| s14-028 | 14 | tak | **PASS** | functional-results-1m.json |
| s14-029 | 14 | nie | **PASS** | functional-results-1m.json |
| s14-030 | 14 | nie | **PASS** | functional-results-1m.json |
| s15-001 | 15 | tak | **PASS** | api_matrix_bench x3 runs, parity_gate failures=0 |
| s15-002 | 15 | tak | **PASS** | parity_ops_bench exits 0; backup reopen 0.742x |
| s15-003 | 15 | tak | **PASS** | mutation_matrix: delete_multi 1.148x, update_multi 0.986x |
| s15-004 | 15 | tak | **PASS** | point_mutation_bench: nested $unset/delete match 1 doc |
| s15-005 | 15 | tak | **PASS** | find_filter_probe: 100 rows std 33.004ms, col 16.425ms |
| s15-006 | 15 | tak | **PASS** | scripts/parity_gate.py --docs 20000 --runs 3 exit 0 |
| s15-007 | 15 | tak | **PASS** | cargo test -p nonodb-core --lib: 353 passed |
| s15-008 | 15 | tak | **PASS** | cargo fmt --check and clippy -D warnings |
| s16-001 | 16 | tak | **PASS** | nonodb-core/tests/shard.rs |
| s16-002 | 16 | tak | **PASS** | sharded_duplicate_and_cross_shard_writes_are_rejected |
| s16-003 | 16 | tak | **PASS** | sort/limit/skip/cursor tests on 3 and 10 shards |
| s16-004 | 16 | tak | **PASS** | sharded_empty_shards_do_not_break_scans_or_reopen |
| s16-005 | 16 | tak | **PASS** | sharded_open_reports_missing_corrupt_and_incomplete_catalogs |
| s16-006 | 16 | tak | **PASS** | sharded_catalog_reopens_and_keeps_shards |
| s16-007 | 16 | tak | **PASS** | sharded_interrupted_batch_can_resume_after_reopen |
| s16-008 | 16 | tak | **PASS** | sharded_insert_many_partial_failure_can_be_retried |
| s16-009 | 16 | tak | **PASS** | sharded_shard_key_change_is_rejected_in_place |
| s16-010 | 16 | tak | **PASS** | sharded_add_or_remove_shard_requires_a_new_catalog |
| s17-001 | 17 | tak | **PASS** | 1M point p50 0.029ms, 100M 0.021ms |
| s17-002 | 17 | tak | **PASS** | 1M find_limit 0.320ms, 100M 15.341ms |
| s17-003 | 17 | tak | **PASS** | cursor pages covered by section 16 tests |
| s17-004 | 17 | tak | **PASS** | 1M $group 1.574ms, 100M 287.984ms |
| s17-005 | 17 | tak | **PASS** | 1M import 62.8s / 15,928 docs/s |
| s17-006 | 17 | tak | **PASS** | mutation_matrix point/multi rows captured |
| s17-007 | 17 | tak | **PASS** | index query/create rows captured by parity_gate |
| s17-008 | 17 | tak | **PASS** | search/fuzzy/vector on sharded -> typed unsupported |
| s17-009 | 17 | nie | **PASS** | backup/restore on sharded -> typed unsupported |
| s17-010 | 17 | nie | **PASS** | replication on sharded -> typed unsupported |
| s17-011 | 17 | tak | **PASS** | CPU 3.402s user + 0.175s sys, peak RSS 351MB; disk 606MB/1M, 59.7GB/100M |
| s17-012 | 17 | tak | **PASS** | no OOM/timeout in 1M/100M shard_bench |
| s17-013 | 17 | tak | **PASS** | 10M single find 0.956ms/agg 3254.876ms vs 100M find100 15.377ms/group 316.318ms |
