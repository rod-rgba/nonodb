# Sharded coverage and timing

**One sentence:** all **69/69** frozen golden operations are covered on sharded (pass or typed unsupported), every functional surface is at 100%, and the before/after verdict delta is **0**.

This report is generated from `before.json`, `after.json`, `measurements.json`, `tier-b.json`, `tier-c.json` and the frozen golden. It does not optimize the product.

## Frozen oracle and shape

- Golden: `data/golden/appendix-b-single.json` sha256 `66c0adf8ff07e33cf5ec6388fef1537aac2b54e68f31340357c1860fce375464`; build `8bec0d2ef0a13677d8ad3508c29877ff5dacfa07`; denominator **69** operations (sections 1-14).
- Matrix: `docs/appendix-b-matrix.json` sha256 `94caa81c39cecd93fa83fb2f5302f531078486d4472d06f6ba517ded07293db5`; case-definition sha256 `dbbcff1edc2b0c1e6ef1d39643d3eb51fb802352bbdc5db4d1e75359634f8f0e`.
- 1M fixture: `data/comparable-1m` manifest sha256 `3c5bce8fd1cdf7927544ee76406ae861525fee8e9d7417ef14ff1f81acceae69`, 1000000 documents, 10 shards, key `suffix`, storage `segment`, map_size 34359738368.
- 100M fixture: restored 1M/100M both 10 shards, key `suffix`, map_size 32 GiB, segment storage, 512-doc / 512 KiB buckets; 100M documents = 100,000,045.
- The functional matrix (`before/after`) runs the existing Appendix-B harness shape (3 shards, 500-row fixture). The timing tables run the contract shape above; a table names its shape explicitly.

## Coverage per surface

| surface | denominator | pass | unsupported-by-design | fail | covered | coverage | >=95% |
|---|---:|---:|---:|---:|---:|---:|---|
| api | 54 | 45 | 9 | 0 | 54 | 100.00% | yes |
| cli | 22 | 18 | 4 | 0 | 22 | 100.00% | yes |
| client | 25 | 24 | 1 | 0 | 25 | 100.00% | yes |
| cypher | 0 | 0 | 0 | 0 | 0 | 100.00% | yes |
| gui | 14 | 14 | 0 | 0 | 14 | 100.00% | yes |
| http | 14 | 14 | 0 | 0 | 14 | 100.00% | yes |
| sql | 5 | 0 | 5 | 0 | 5 | 100.00% | yes |
| vault | 0 | 0 | 0 | 0 | 0 | 100.00% | yes |
| wire | 1 | 1 | 0 | 0 | 1 | 100.00% | yes |

All enumerated operations per surface, including the CLI whole-system commands measured by Tier C and rows outside the executed single-store denominator:

| surface | operations | pass | unsupported | not-run | fail |
|---|---:|---:|---:|---:|---:|
| api | 144 | 45 | 99 | 0 | 0 |
| cli | 49 | 24 | 25 | 0 | 0 |
| client | 30 | 24 | 6 | 0 | 0 |
| cypher | 20 | 0 | 20 | 0 | 0 |
| gui | 30 | 14 | 16 | 0 | 0 |
| http | 30 | 14 | 16 | 0 | 0 |
| sql | 5 | 0 | 5 | 0 | 0 |
| vault | 7 | 0 | 7 | 0 | 0 |
| wire | 9 | 1 | 8 | 0 | 0 |

All classes: `{"not-run": 36, "pass": 66, "unsupported-by-design": 155}`; total **257**, unaccounted **0**; covered golden operations **69**. Vault rows are enumerated separately (7 typed out-of-scope rows) and are not part of the executed single-store denominator.
Delta against before: **0** verdict changes (none).

## Measurement tiers

Pass operations: **66** in the matrix (Tier A **40**, Tier B **26**), plus **7** whole-system Tier C operations measured separately. Rows outside the named lists carry an explicit `100M: not measured` reason and owner below; blank cells are not used.

### Tier A - pure reads, both sizes

| operation | 1M p50 / p95 ms | 100M p50 / p95 ms | ratio | budget | verdict | owner / reason |
|---|---:|---:|---:|---:|---|---|
| `point_read` | 0.739 / 1.055 | 0.878 / 1.095 | 1.188x | 1.50x | **PASS** |  |
| `find_limit` | 2.999 / 3.215 | 21.337 / 28.332 | 7.114x | 3.00x | **FAIL** | T19d - ratio 7.114x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `find_filter_sort` | 284.931 / 296.930 | timeout | n/a | 3.00x | **FAIL** | T19d - timeout: request timed out |
| `count` | 0.710 / 1.011 | 1.239 / 4.926 | 1.745x | 3.00x | **PASS** |  |
| `aggregate_group` | 2.156 / 2.261 | timeout | n/a | 3.00x | **FAIL** | T7 - timeout: request timed out |
| `lookup` | 1.502 / 1.702 | 26.770 / 73.480 | 17.820x | 3.00x | **FAIL** | T19d - ratio 17.820x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `explain_lookup` | 0.760 / 0.904 | 8.052 / 15.032 | 10.594x | 3.00x | **FAIL** | T19d - ratio 10.594x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `index_status` | 0.768 / 0.972 | 4.155 / 15.696 | 5.411x | 3.00x | **FAIL** | T19d - ratio 5.411x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `metrics` | 0.889 / 1.343 | 3.510 / 26.551 | 3.951x | 3.00x | **FAIL** | T19d - ratio 3.951x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `columnar` | 0.842 / 1.036 | 5.198 / 20.034 | 6.175x | 3.00x | **FAIL** | T19d - ratio 6.175x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `describe` | 0.726 / 0.860 | 2.499 / 20.606 | 3.441x | 3.00x | **FAIL** | T19d - ratio 3.441x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `ttl` | 0.813 / 1.031 | 1.278 / 12.041 | 1.571x | 3.00x | **PASS** |  |
| `history` | 0.978 / 1.288 | 3.523 / 18.241 | 3.602x | 3.00x | **FAIL** | T19d - ratio 3.602x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `list_indexes` | 0.820 / 1.079 | 2.572 / 16.985 | 3.137x | 3.00x | **FAIL** | T19d - ratio 3.137x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `find_one` | 2.643 / 3.358 | 119.890 / 221.406 | 45.370x | 3.00x | **FAIL** | T19d - ratio 45.370x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `cursor_find_get_more` | 2798.416 / 2943.096 | timeout | n/a | 3.00x | **FAIL** | T19d - timeout: request timed out |
| `list_databases` | 0.590 / 0.821 | 1.035 / 16.709 | 1.754x | 3.00x | **PASS** |  |
| `get_collection_timeseries` | 0.736 / 0.870 | 2.560 / 15.486 | 3.478x | 3.00x | **FAIL** | T19d - ratio 3.478x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `get_collection_history` | 0.755 / 0.954 | 2.682 / 14.409 | 3.550x | 3.00x | **FAIL** | T19d - ratio 3.550x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `get_collection_events` | n/a | timeout | n/a | 3.00x | **FAIL** | T19d - unsupported_operation: sharded: get_collection_events not supported (no_global_sequence) |
| `http_healthz` | 0.535 / 0.677 | 7.969 / 35.849 | 14.895x | 3.00x | **FAIL** | T19d - ratio 14.895x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `http_metrics` | 0.855 / 1.136 | 2.703 / 32.080 | 3.160x | 3.00x | **FAIL** | T19d - ratio 3.160x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `http_capabilities` | 0.558 / 0.701 | 1.579 / 6.983 | 2.832x | 3.00x | **PASS** |  |
| `http_server` | 0.500 / 0.610 | 0.862 / 7.255 | 1.724x | 3.00x | **PASS** |  |
| `http_network` | 4.858 / 5.273 | 59.181 / 111.193 | 12.181x | 3.00x | **FAIL** | T19d - ratio 12.181x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `http_auth` | 0.514 / 0.653 | 1.163 / 8.662 | 2.260x | 3.00x | **PASS** |  |
| `get_version` | 0.742 / 0.874 | 3.545 / 10.776 | 4.778x | 3.00x | **FAIL** | T19d - ratio 4.778x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `wire_hello_buildInfo_getParameter` | 0.137 / 0.284 | 0.151 / 0.238 | 1.106x | 3.00x | **PASS** |  |

### Tier B - named scaling-sensitive writes, disposable restores

| operation | 1M p50 / p95 ms | 100M p50 / p95 ms | ratio | budget | verdict | owner / reason |
|---|---:|---:|---:|---:|---|---|
| `insert_1000_total` | 1830.774 / 2823.929 | 768.604 / 1220.623 | 0.420x | 3.00x | **PASS** |  |
| `update_1000_total` | 2450.295 / 3376.960 | 2140.802 / 2723.593 | 0.874x | 3.00x | **PASS** |  |
| `find_and_modify_200_total` | 507.295 / 604.589 | 553.146 / 562.089 | 1.090x | 3.00x | **PASS** |  |
| `delete_1000_total` | 2766.910 / 2972.760 | 2634.848 / 2678.106 | 0.952x | 3.00x | **PASS** |  |
| `create_index` | 1559.235 / 1560.872 | not measured | n/a | 3.00x | **FAIL** | T19d - create_index attempt failed after 30.002s: timeout: request timed out |
| `set_collection_ttl` | 19.748 / 27.619 | 12.077 / 12.642 | 0.612x | 3.00x | **PASS** |  |
| `insert_800_batch` | 16.165 / 22.311 | 14.259 / 19.063 | 0.882x | 3.00x | **PASS** |  |

1M writes restore `data/fixtures/comparable-1m-root.clean`; 100M writes restore `data/fixtures/shard-perf-write.clean.zst` and register the recovered catalog. 100M restores: 687s, 667s, 638s.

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
| `x-cli-backup` | cli:backup | B | not measured | the operation is a mutating row outside the named scaling-sensitive write list; its 100M number is deliberately not measured | T19d |
| `x-cli-compact` | cli:compact | B | not measured | the operation is a mutating row outside the named scaling-sensitive write list; its 100M number is deliberately not measured | T19d |
| `x-cli-import` | cli:import | B | not measured | the operation is a mutating row outside the named scaling-sensitive write list; its 100M number is deliberately not measured | T19d |
| `x-cli-inspect` | cli:inspect | B | not measured | the operation is a mutating row outside the named scaling-sensitive write list; its 100M number is deliberately not measured | T19d |
| `x-cli-restore` | cli:restore | B | not measured | the operation is a mutating row outside the named scaling-sensitive write list; its 100M number is deliberately not measured | T19d |
| `x-cli-verify` | cli:verify | B | not measured | the operation is a mutating row outside the named scaling-sensitive write list; its 100M number is deliberately not measured | T19d |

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
