# Sharded coverage and timing

**One sentence:** all **183/183** frozen golden operations are covered on sharded (pass or typed unsupported), every functional surface is at 100%, and the before/after verdict delta is **0**.

This report is generated from `before.json`, `after.json`, `measurements.json`, `tier-b.json`, `tier-c.json` and the frozen golden. It does not optimize the product.

## Frozen oracle and shape

- Golden: `data/golden/appendix-b-single.json` sha256 `f26033aef2c242cdfd20cae6c7cb0f66f7d8704709ffa0096642a73724ae89a1`; build `8bec0d2ef0a13677d8ad3508c29877ff5dacfa07`; denominator **183** operations (sections 1-14).
- Matrix: `docs/appendix-b-matrix.json` sha256 `94caa81c39cecd93fa83fb2f5302f531078486d4472d06f6ba517ded07293db5`; case-definition sha256 `be94b9c5b5055bf6d38263e996f410996a5159e29fec7ca8cc60d4c2a87f5d18`.
- 1M fixture: `data/comparable-1m` manifest sha256 `65b44bafac5a4927f69b311ba94d3b7b98e6a7ad5445b9263adfb6437f9b2444`, 1000000 documents, 10 shards, key `suffix`, storage `segment (legacy implicit)`, map_size 34359738368.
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
| `point_read` | 0.911 / 1.326 | 0.870 / 1.178 | 0.955x | 1.50x | **PASS** |  |
| `find_limit` | 240.810 / 296.299 | 21.602 / 28.603 | 0.090x | 3.00x | **PASS** |  |
| `find_filter_sort` | 626.119 / 661.889 | 19.650 / 25.759 | 0.031x | 3.00x | **PASS** |  |
| `count` | 0.767 / 1.230 | 0.776 / 1.146 | 1.012x | 3.00x | **PASS** |  |
| `aggregate_group` | 2.295 / 2.766 | timeout | n/a | 3.00x | **FAIL** | T7 - timeout: request timed out |
| `lookup` | 1.675 / 2.168 | 38.044 / 59.269 | 22.714x | 3.00x | **FAIL** | T19d - ratio 22.714x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `explain_lookup` | 0.905 / 1.074 | 4.581 / 17.559 | 5.063x | 3.00x | **FAIL** | T19d - ratio 5.063x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `index_status` | 0.831 / 1.028 | 4.133 / 15.002 | 4.975x | 3.00x | **FAIL** | T19d - ratio 4.975x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `metrics` | 0.919 / 1.353 | 3.521 / 11.864 | 3.830x | 3.00x | **FAIL** | T19d - ratio 3.830x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `columnar` | 0.872 / 1.040 | 4.986 / 24.031 | 5.716x | 3.00x | **FAIL** | T19d - ratio 5.716x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `describe` | 0.757 / 0.962 | 1.322 / 9.480 | 1.745x | 3.00x | **PASS** |  |
| `ttl` | 0.772 / 0.976 | 3.665 / 15.566 | 4.746x | 3.00x | **FAIL** | T19d - ratio 4.746x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `history` | 0.766 / 1.005 | 2.326 / 13.992 | 3.036x | 3.00x | **FAIL** | T19d - ratio 3.036x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `list_indexes` | 0.792 / 1.140 | 1.659 / 12.713 | 2.096x | 3.00x | **PASS** |  |
| `find_one` | 236.866 / 319.121 | 96.802 / 161.425 | 0.409x | 3.00x | **PASS** |  |
| `cursor_find_get_more` | 2589.871 / 2722.226 | timeout | n/a | 3.00x | **FAIL** | T19d - timeout: request timed out |
| `list_databases` | 0.624 / 0.983 | 1.088 / 9.402 | 1.743x | 3.00x | **PASS** |  |
| `get_collection_timeseries` | 0.768 / 0.958 | 2.604 / 16.171 | 3.389x | 3.00x | **FAIL** | T19d - ratio 3.389x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `get_collection_history` | 0.777 / 1.086 | 2.852 / 22.039 | 3.672x | 3.00x | **FAIL** | T19d - ratio 3.672x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `get_collection_events` | n/a | timeout | n/a | 3.00x | **FAIL** | T19d - unsupported_operation: sharded: get_collection_events not supported (no_global_sequence) |
| `http_healthz` | 0.474 / 0.629 | 1.133 / 7.221 | 2.393x | 3.00x | **PASS** |  |
| `http_metrics` | 0.777 / 1.134 | 3.696 / 25.800 | 4.755x | 3.00x | **FAIL** | T19d - ratio 4.755x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `http_capabilities` | 0.585 / 0.863 | 1.896 / 19.471 | 3.238x | 3.00x | **FAIL** | T19d - ratio 3.238x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `http_server` | 0.504 / 0.738 | 0.819 / 4.539 | 1.626x | 3.00x | **PASS** |  |
| `http_network` | 5.017 / 5.761 | 50.982 / 100.358 | 10.161x | 3.00x | **FAIL** | T19d - ratio 10.161x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `http_auth` | 0.516 / 0.689 | 2.084 / 16.261 | 4.042x | 3.00x | **FAIL** | T19d - ratio 4.042x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `get_version` | 0.741 / 0.938 | 2.385 / 15.846 | 3.218x | 3.00x | **FAIL** | T19d - ratio 3.218x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `wire_hello_buildInfo_getParameter` | 0.137 / 0.284 | 0.151 / 0.238 | 1.106x | 3.00x | **PASS** |  |

### Tier B - named scaling-sensitive writes, disposable restores

| operation | 1M ms | 100M ms | ratio | budget | verdict | owner / reason |
|---|---:|---:|---:|---:|---|---|
| `insert_1000_total` | 846.386 | 768.604 | 0.908x | 3.00x | **PASS** |  |
| `update_1000_total` | 1802.071 | 2140.802 | 1.188x | 3.00x | **PASS** |  |
| `find_and_modify_200_total` | 359.194 | 553.146 | 1.540x | 3.00x | **PASS** |  |
| `delete_1000_total` | 1755.720 | 2634.848 | 1.501x | 3.00x | **PASS** |  |
| `create_index` | 4359.408 | not measured | n/a | 3.00x | **FAIL** | T19d - create_index attempt failed after 30.002s: timeout: request timed out |
| `set_collection_ttl` | 12.350 | 12.077 | 0.978x | 3.00x | **PASS** |  |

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
