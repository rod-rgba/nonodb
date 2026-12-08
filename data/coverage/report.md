# Sharded coverage and timing

**One sentence:** all **183/183** frozen golden operations are covered on sharded (pass or typed unsupported), every functional surface is at 100%, and the before/after verdict delta is **0**.

This report is generated from `before.json`, `after.json`, `measurements.json`, `tier-b.json`, `tier-c.json` and the frozen golden. It does not optimize the product.

## Frozen oracle and shape

- Golden: `data/golden/appendix-b-single.json` sha256 `ea6b74a7f44c4d0c80d86a8afc1ad35391a6a63376b6b929627f622a12d4fe79`; build `8bec0d2ef0a13677d8ad3508c29877ff5dacfa07`; denominator **183** operations (sections 1-14).
- Matrix: `docs/appendix-b-matrix.json` sha256 `94caa81c39cecd93fa83fb2f5302f531078486d4472d06f6ba517ded07293db5`; case-definition sha256 `dfd353fb3e5c688d9a8bb327e132170c44d9d3d69a9be8dd782e0099a194b73f`.
- 1M fixture: `data/comparable-1m` manifest sha256 `319e7418b37ac1e5db01f026245ae47d8da37aa9044b8440213c06eeead685c0`, 1000000 documents, 10 shards, key `suffix`, storage `segment`, map_size 34359738368.
- 100M fixture: restored 1M/100M both 10 shards, key `suffix`, map_size 32 GiB, segment storage, 512-doc / 512 KiB buckets; 100M documents = 100,000,045.
- The functional matrix (`before/after`) runs the existing Appendix-B harness shape (3 shards, 500-row fixture). The timing tables run the contract shape above; a table names its shape explicitly.

## Coverage per surface

| surface | denominator | pass | unsupported-by-design | fail | covered | coverage | >=95% |
|---|---:|---:|---:|---:|---:|---:|---|
| api | 144 | 45 | 99 | 0 | 144 | 100.00% | yes |
| cli | 44 | 18 | 26 | 0 | 44 | 100.00% | yes |
| client | 30 | 24 | 6 | 0 | 30 | 100.00% | yes |
| cypher | 1 | 0 | 1 | 0 | 1 | 100.00% | yes |
| gui | 30 | 14 | 16 | 0 | 30 | 100.00% | yes |
| http | 30 | 14 | 16 | 0 | 30 | 100.00% | yes |
| sql | 2 | 0 | 2 | 0 | 2 | 100.00% | yes |
| wire | 9 | 1 | 8 | 0 | 9 | 100.00% | yes |

All classes: `{"not-run": 36, "pass": 60, "unsupported-by-design": 123}`; total **219**, unaccounted **0**.
Delta against before: **0** verdict changes (none).

## Measurement tiers

Pass operations: **60** in the matrix (Tier A **13**, Tier B **47**), plus **7** whole-system Tier C operations measured separately. Rows outside the named lists carry an explicit `100M: not measured` reason and owner below; blank cells are not used.

### Tier A - pure reads, both sizes

| operation | 1M p50 / p95 ms | 100M p50 / p95 ms | ratio | budget | verdict | owner / reason |
|---|---:|---:|---:|---:|---|---|
| `point_read` | 0.758 / 1.044 | 0.860 / 1.226 | 1.135x | 1.50x | **PASS** |  |
| `find_limit` | 238.729 / 244.073 | 21.686 / 26.816 | 0.091x | 3.00x | **PASS** |  |
| `find_filter_sort` | 5.293 / 7.820 | 19.172 / 23.652 | 3.623x | 3.00x | **FAIL** | T19d - ratio 3.623x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `count` | 0.690 / 0.901 | 0.710 / 1.070 | 1.029x | 3.00x | **PASS** |  |
| `aggregate_group` | 2.220 / 2.750 | timeout | n/a | 3.00x | **FAIL** | T7 - 100M aggregate exceeded the daemon 30 s request timeout; cross-shard aggregation merge is owned by T7 |
| `lookup` | 1.583 / 1.860 | 32.658 / 57.910 | 20.636x | 3.00x | **FAIL** | T19d - ratio 20.636x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `explain_lookup` | 0.851 / 1.036 | 5.021 / 13.751 | 5.899x | 3.00x | **FAIL** | T19d - ratio 5.899x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `index_status` | 0.791 / 0.973 | 3.383 / 17.200 | 4.279x | 3.00x | **FAIL** | T19d - ratio 4.279x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `metrics` | 0.875 / 1.174 | 3.629 / 15.721 | 4.146x | 3.00x | **FAIL** | T19d - ratio 4.146x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `columnar` | 0.830 / 1.138 | 5.228 / 20.128 | 6.300x | 3.00x | **FAIL** | T19d - ratio 6.300x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `describe` | 0.733 / 1.094 | 1.183 / 11.428 | 1.613x | 3.00x | **PASS** |  |
| `ttl` | 0.746 / 1.108 | 2.291 / 14.761 | 3.071x | 3.00x | **FAIL** | T19d - ratio 3.071x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |
| `history` | 0.764 / 0.993 | 1.465 / 12.346 | 1.917x | 3.00x | **PASS** |  |
| `list_indexes` | 0.767 / 0.939 | 6.393 / 20.258 | 8.340x | 3.00x | **FAIL** | T19d - ratio 8.340x exceeds the 3.00x contract budget; scaling of this operation is owned by T19d |

### Tier B - named scaling-sensitive writes, disposable restores

| operation | 1M ms | 100M ms | ratio | budget | verdict | owner / reason |
|---|---:|---:|---:|---:|---|---|
| `insert_1000_total` | 875.711 | 2774.250 | 3.168x | 3.00x | **FAIL** | T19d - ratio 3.168x exceeds the 3.00x contract budget; write scaling is owned by T19d |
| `update_1000_total` | 1929.366 | 2343.721 | 1.215x | 3.00x | **PASS** |  |
| `find_and_modify_200_total` | 384.342 | 554.452 | 1.443x | 3.00x | **PASS** |  |
| `delete_1000_total` | 1822.218 | 2287.069 | 1.255x | 3.00x | **PASS** |  |
| `create_index` | 4667.431 | not measured | n/a | 3.00x | **FAIL** | T19d - 100M create_index exceeds the 300 s timeout; not measured |
| `set_collection_ttl` | 12.619 | 12.481 | 0.989x | 3.00x | **PASS** |  |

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
| `s02-004` | cursor_find | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s02-006` | get_more | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s02-007` | close_cursor | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s04-002` | create_indexes | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s04-003` | drop_index | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s06-002` | get_version | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s06-003` | set_collection_history | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s06-004` | get_collection_history | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s07-001` | get_collection_timeseries | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s07-003` | set_collection_columnar | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s07-004` | set_collection_timeseries | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s07-006` | set_collection_ttl_after | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s07-007` | retain_timeseries | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s07-008` | backfill_collection_ttl | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s10-005` | create_collection | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s10-006` | drop_collection | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s10-007` | list_databases | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s10-008` | create_database | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s10-009` | drop_database | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s11-001` | /healthz, /readyz, /readyz/write | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s11-002` | /metrics, /metrics/prometheus | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s11-003` | /v1/capabilities | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s11-004` | /v1/server | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s11-005` | /v1/network, firewall | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s11-006` | /v1/auth | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s13-007` | hello, buildInfo, getParameter | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s14-001` | Connect / profile / server info | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s14-005` | Playground JSON | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s14-015` | Network | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s14-016` | Authorization | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s14-017` | Sidebar / collection list / command palette | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s14-018` | New collection modal | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s14-019` | Collection Documents | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s14-020` | Collection Indexes | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s14-023` | Collection Aggregate | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s14-024` | Collection Schema | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s14-025` | Collection Metrics | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s14-026` | Collection Settings | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s14-027` | Collection History | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |
| `s14-028` | Collection Export JSON/CSV | B | not measured | not on the named scaling-sensitive list; covered functionally by the matrix | T33 |

## Reproduce

```sh
cargo build --release -p nonodb-daemon
python3 scripts/coverage/freeze_golden.py --verify
python3 scripts/coverage/enumerate.py
python3 scripts/appendix_b_harness.py --rows 500 --out data/coverage/after-harness.json
python3 scripts/coverage/matrix.py --raw data/coverage/after-harness.json --label after --out data/coverage/after.json --previous data/coverage/before.json
python3 scripts/coverage/measure_tier_a.py --runs 3 --out data/coverage/measurements.json
python3 scripts/coverage/measure_tier_b.py --runs 3 --out data/coverage/tier-b.json
python3 scripts/coverage/measure_tier_c.py
python3 scripts/coverage/report.py
```

A re-run on unchanged code must reproduce the same class counts and 0 changed verdicts; measurement numbers may vary with the host and are reported as FAIL when over budget.
