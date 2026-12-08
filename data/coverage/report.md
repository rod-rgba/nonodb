# Sharded coverage and timing

**One sentence:** all **183/183** frozen golden operations are covered on sharded (pass or typed unsupported), every functional surface is at 100%, and the before/after verdict delta is **0**.

This report is generated from `before.json`, `after.json`, `measurements.json`, `tier-b.json`, `tier-c.json` and the frozen golden. It does not optimize the product.

## Frozen oracle and shape

- Golden: `data/golden/appendix-b-single.json` sha256 `f26033aef2c242cdfd20cae6c7cb0f66f7d8704709ffa0096642a73724ae89a1`; build `8bec0d2ef0a13677d8ad3508c29877ff5dacfa07`; denominator **183** operations (sections 1-14).
- Matrix: `docs/appendix-b-matrix.json` sha256 `94caa81c39cecd93fa83fb2f5302f531078486d4472d06f6ba517ded07293db5`; case-definition sha256 `8d4aeb0e773f8555e591113f3cd829910926c0d3db5229ab70f662531a2126cb`.
- 1M fixture: `data/comparable-1m` manifest sha256 `3db693f6188a775be8a0dcb0d6c6314d969fcdef6a20d6b4579ff97e9f25dc3d`, 1000000 documents, 10 shards, key `suffix`, storage `segment (legacy implicit)`, map_size 34359738368.
- 100M fixture: restored 1M/100M both 10 shards, key `suffix`, map_size 32 GiB, segment storage, 512-doc / 512 KiB buckets; 100M documents = 100,000,045.
- The functional matrix (`before/after`) runs the existing Appendix-B harness shape (3 shards, 500-row fixture). The timing tables run the contract shape above; a table names its shape explicitly.

## Coverage per surface

| surface | denominator | pass | unsupported-by-design | fail | covered | coverage | >=95% |
|---|---:|---:|---:|---:|---:|---:|---|
| api | 144 | 45 | 99 | 0 | 144 | 100.00% | yes |
| cli | 44 | 18 | 26 | 0 | 44 | 100.00% | yes |
| client | 30 | 24 | 6 | 0 | 30 | 100.00% | yes |
| cypher | 20 | 0 | 20 | 0 | 20 | 100.00% | yes |
| gui | 30 | 14 | 16 | 0 | 30 | 100.00% | yes |
| http | 30 | 14 | 16 | 0 | 30 | 100.00% | yes |
| sql | 5 | 0 | 5 | 0 | 5 | 100.00% | yes |
| wire | 9 | 1 | 8 | 0 | 9 | 100.00% | yes |

All classes: `{"not-run": 36, "pass": 60, "unsupported-by-design": 155}`; total **251**, unaccounted **0**; covered golden operations **183**. Vault rows are enumerated separately (7 typed out-of-scope rows) and are not part of the 183-operation denominator.
Delta against before: **0** verdict changes (none).

## Measurement tiers

Pass operations: **60** in the matrix (Tier A **40**, Tier B **20**), plus **7** whole-system Tier C operations measured separately. Rows outside the named lists carry an explicit `100M: not measured` reason and owner below; blank cells are not used.

### Tier A - pure reads, both sizes

| operation | 1M p50 / p95 ms | 100M p50 / p95 ms | ratio | budget | verdict | owner / reason |
|---|---:|---:|---:|---:|---|---|
| `point_read` | 0.726 / 0.883 | 0.828 / 1.003 | 1.141x | 1.50x | **PASS** |  |
| `find_limit` | 236.066 / 254.542 | 21.640 / 22.602 | 0.092x | 3.00x | **PASS** |  |
| `find_filter_sort` | 598.363 / 628.517 | 16.930 / 19.856 | 0.028x | 3.00x | **PASS** |  |
| `count` | 0.679 / 0.863 | 0.691 / 0.906 | 1.017x | 3.00x | **PASS** |  |
| `aggregate_group` | 2.150 / 2.276 | timeout | n/a | 3.00x | **FAIL** | T7 - timeout: request timed out |
| `lookup` | 1.567 / 1.668 | 21.363 / 48.783 | 13.634x | 3.00x | **FAIL** | T19d - ratio 13.634x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `explain_lookup` | 0.775 / 0.934 | 4.404 / 12.919 | 5.679x | 3.00x | **FAIL** | T19d - ratio 5.679x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `index_status` | 0.750 / 0.894 | 1.554 / 4.937 | 2.071x | 3.00x | **PASS** |  |
| `metrics` | 0.822 / 1.129 | 4.638 / 16.730 | 5.641x | 3.00x | **FAIL** | T19d - ratio 5.641x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `columnar` | 0.862 / 1.099 | 3.009 / 11.065 | 3.490x | 3.00x | **FAIL** | T19d - ratio 3.490x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `describe` | 0.730 / 0.928 | 3.734 / 17.006 | 5.112x | 3.00x | **FAIL** | T19d - ratio 5.112x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `ttl` | 0.764 / 1.069 | 4.401 / 17.588 | 5.760x | 3.00x | **FAIL** | T19d - ratio 5.760x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `history` | 0.779 / 0.961 | 4.483 / 16.807 | 5.758x | 3.00x | **FAIL** | T19d - ratio 5.758x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `list_indexes` | 0.766 / 0.893 | 4.467 / 15.048 | 5.835x | 3.00x | **FAIL** | T19d - ratio 5.835x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `find_one` | 236.130 / 309.436 | 97.587 / 160.224 | 0.413x | 3.00x | **PASS** |  |
| `cursor_find_get_more` | 2492.642 / 2700.360 | timeout | n/a | 3.00x | **FAIL** | T19d - timeout: request timed out |
| `list_databases` | 0.569 / 0.683 | 8.197 / 26.885 | 14.417x | 3.00x | **FAIL** | T19d - ratio 14.417x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `get_collection_timeseries` | 0.755 / 0.994 | 11.343 / 28.834 | 15.015x | 3.00x | **FAIL** | T19d - ratio 15.015x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `get_collection_history` | 0.739 / 1.017 | 9.008 / 28.687 | 12.197x | 3.00x | **FAIL** | T19d - ratio 12.197x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `get_collection_events` | n/a | timeout | n/a | 3.00x | **FAIL** | T19d - unsupported_operation: sharded: get_collection_events not supported (no_global_sequence) |
| `http_healthz` | 0.472 / 0.531 | 2.592 / 15.388 | 5.490x | 3.00x | **FAIL** | T19d - ratio 5.490x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `http_metrics` | 0.756 / 1.068 | 3.841 / 19.148 | 5.078x | 3.00x | **FAIL** | T19d - ratio 5.078x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `http_capabilities` | 0.557 / 0.726 | 1.534 / 5.926 | 2.754x | 3.00x | **PASS** |  |
| `http_server` | 0.504 / 0.738 | 1.435 / 8.041 | 2.845x | 3.00x | **PASS** |  |
| `http_network` | 4.775 / 5.123 | 54.899 / 92.419 | 11.497x | 3.00x | **FAIL** | T19d - ratio 11.497x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `http_auth` | 0.507 / 0.572 | 1.978 / 7.810 | 3.901x | 3.00x | **FAIL** | T19d - ratio 3.901x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `get_version` | 0.779 / 1.050 | 2.975 / 8.190 | 3.818x | 3.00x | **FAIL** | T19d - ratio 3.818x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `wire_hello_buildInfo_getParameter` | 0.137 / 0.284 | 0.151 / 0.238 | 1.106x | 3.00x | **PASS** |  |

### Tier B - named scaling-sensitive writes, disposable restores

| operation | 1M p50 / p95 ms | 100M p50 / p95 ms | ratio | budget | verdict | owner / reason |
|---|---:|---:|---:|---:|---|---|
| `insert_1000_total` | 846.386 / 1022.332 | 768.604 / 1220.623 | 0.908x | 3.00x | **PASS** |  |
| `update_1000_total` | 1802.071 / 1986.303 | 2140.802 / 2723.593 | 1.188x | 3.00x | **PASS** |  |
| `find_and_modify_200_total` | 359.194 / 618.185 | 553.146 / 562.089 | 1.540x | 3.00x | **PASS** |  |
| `delete_1000_total` | 1755.720 / 1805.911 | 2634.848 / 2678.106 | 1.501x | 3.00x | **PASS** |  |
| `create_index` | 4359.408 / 4459.716 | not measured | n/a | 3.00x | **FAIL** | T19d - create_index attempt failed after 30.002s: timeout: request timed out |
| `set_collection_ttl` | 12.350 / 25.586 | 12.077 / 12.642 | 0.978x | 3.00x | **PASS** |  |

1M writes restore `data/fixtures/comparable-1m-root.clean`; 100M writes restore `data/fixtures/shard-perf-write.clean.zst` and register the recovered catalog. 100M restores: 661s, 640s, 629s.

### Tier C - whole-system operations, once end to end

| operation | status | wall s | bytes | owner / reason |
|---|---|---:|---:|---|
| `backup` | **pass** | 69.055 | 14346767 |  |
| `restore` | **pass** | 2.468 | 257484423 |  |
| `compact` | **pass** | 0.416 | 257566343 |  |
| `verify_data_dir` | **pass** | 4.700 | 257566343 |  |
| `import` | **pass** | 11.090 | 181921840 |  |
| `pitr` | **fail** | 0.004 | 0 | T13 - --to/--wal are only supported by the single-database restore command; sharded PITR replay is owned by T13 |
| `branch` | **fail** | 0.004 | 0 | T13 - branch of a root-level sharded source has no default database; sharded branch is owned by T13 |

### Remaining pass operations outside the measured tables

| id | operation | tier | 100M status | reason | owner |
|---|---|---|---|---|---|
| `s04-002` | create_indexes | B | not measured | the operation is a mutating row outside the named scaling-sensitive write list; its 100M number is deliberately not measured | T19d |
| `s04-003` | drop_index | B | not measured | the operation is a mutating row outside the named scaling-sensitive write list; its 100M number is deliberately not measured | T19d |
| `s06-003` | set_collection_history | B | not measured | the operation is a mutating row outside the named scaling-sensitive write list; its 100M number is deliberately not measured | T19d |
| `s07-003` | set_collection_columnar | B | not measured | the operation is a mutating row outside the named scaling-sensitive write list; its 100M number is deliberately not measured | T19d |
| `s07-004` | set_collection_timeseries | B | not measured | the operation is a mutating row outside the named scaling-sensitive write list; its 100M number is deliberately not measured | T19d |
| `s07-006` | set_collection_ttl_after | B | not measured | the operation is a mutating row outside the named scaling-sensitive write list; its 100M number is deliberately not measured | T19d |
| `s07-007` | retain_timeseries | B | not measured | the operation is a mutating row outside the named scaling-sensitive write list; its 100M number is deliberately not measured | T19d |
| `s07-008` | backfill_collection_ttl | B | not measured | the operation is a mutating row outside the named scaling-sensitive write list; its 100M number is deliberately not measured | T19d |
| `s10-005` | create_collection | B | not measured | collection/database create or drop is outside the named scaling-sensitive write list | T5 |
| `s10-006` | drop_collection | B | not measured | collection/database create or drop is outside the named scaling-sensitive write list | T5 |
| `s10-008` | create_database | B | not measured | collection/database create or drop is outside the named scaling-sensitive write list | T5 |
| `s10-009` | drop_database | B | not measured | collection/database create or drop is outside the named scaling-sensitive write list | T5 |
| `s14-018` | New collection modal | B | not measured | collection/database create or drop is outside the named scaling-sensitive write list | T5 |

## Reproduce

```sh
cargo build --release -p nonodb-daemon --examples
python3 scripts/coverage/freeze_golden.py --verify
python3 scripts/coverage/verify_golden.py
python3 scripts/coverage/enumerate.py
python3 scripts/appendix_b_harness.py --rows 500 --out data/coverage/after-harness.json
python3 scripts/coverage/matrix.py --raw data/coverage/after-harness.json --label after --oracle-live --out data/coverage/after.json --previous data/coverage/before.json
python3 scripts/coverage/build_comparable.py --manifest-only
python3 scripts/coverage/measure_tier_a.py --runs 3 --out data/coverage/measurements.json
python3 scripts/coverage/measure_wire.py --runs 3 --out data/coverage/measure-wire.json
python3 scripts/coverage/combine_measurements.py
python3 scripts/coverage/measure_tier_b.py --size 1m --runs 3 --out data/coverage/tier-b-1m.json
python3 scripts/coverage/measure_tier_b.py --size 100m --runs 1 --out data/coverage/tier-b-100m-r1.json
python3 scripts/coverage/combine_tier_b.py
python3 scripts/coverage/measure_tier_c.py
python3 scripts/coverage/cargo_sharded.py
python3 scripts/coverage/report.py
python3 scripts/coverage/hash_artifacts.py
```

A re-run on unchanged code must reproduce the same class counts and 0 changed verdicts; measurement numbers may vary with the host and are reported as FAIL when over budget.
