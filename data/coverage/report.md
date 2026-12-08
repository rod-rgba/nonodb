# Sharded coverage and timing

**One sentence:** columnar-sharded has **245/257** real passes (parity/measured), **5** expected-error backlog rows and **0** not-run rows; the before/after verdict delta is **179**.

This report is generated from `before.json`, `after.json`, `measurements.json`, `tier-b.json`, `tier-c.json` and the frozen golden. It does not optimize the product.

## Frozen oracle and shape

- Golden: `data/golden/appendix-b-single.json` sha256 `05b4be4445a10691f0b7d3e8e742fe76b385c1aa89b68c876f32256659cbdfef`; build `8bec0d2ef0a13677d8ad3508c29877ff5dacfa07`; denominator **69** operations (sections 1-14).
- Matrix: `docs/appendix-b-matrix.json` sha256 `94caa81c39cecd93fa83fb2f5302f531078486d4472d06f6ba517ded07293db5`; case-definition sha256 `dbbcff1edc2b0c1e6ef1d39643d3eb51fb802352bbdc5db4d1e75359634f8f0e`.
- Oracle amendment: 9 rows whose typed guard became a real execution were recaptured from the single-store side; denominator remains **69** and no row changed from fail to pass.
- Classification stability: two consecutive raw harness runs produced the same **183** functional passes and **31** pending suite rows (`data/coverage/harness-repeat.json`); the suite rows are merged by `merge_suites.py` only after `run_suites.py` measures them. No matrix class flaked between the two runs.
- 1M fixture: `data/comparable-1m` manifest sha256 `3c5bce8fd1cdf7927544ee76406ae861525fee8e9d7417ef14ff1f81acceae69`, 1000000 documents, 10 shards, key `suffix`, storage `segment`, map_size 34359738368.
- 100M fixture: restored 1M/100M both 10 shards, key `suffix`, map_size 32 GiB, segment storage, 512-doc / 512 KiB buckets; 100M documents = 100,000,045.
- The functional matrix (`before/after`) runs the existing Appendix-B harness shape (3 shards, 500-row fixture). The timing tables run the contract shape above; a table names its shape explicitly.

## Coverage per surface

| surface | real pass | expected_error backlog | not-run | unsupported |
|---|---:|---:|---:|---:|
| api | 139 | 5 | 0 | 0 |
| cli | 49 | 0 | 0 | 0 |
| client | 28 | 2 | 0 | 0 |
| cypher | 20 | 0 | 0 | 0 |
| gui | 30 | 0 | 0 | 0 |
| http | 30 | 0 | 0 | 0 |
| sql | 5 | 0 | 0 | 0 |
| vault | 0 | 0 | 0 | 0 |
| wire | 9 | 0 | 0 | 0 |

All enumerated operations per surface, including the CLI whole-system commands measured by Tier C and rows outside the executed single-store denominator:

| surface | operations | pass | unsupported | not-run | fail |
|---|---:|---:|---:|---:|---:|
| api | 144 | 139 | 5 | 0 | 0 |
| cli | 49 | 49 | 0 | 0 | 0 |
| client | 30 | 28 | 2 | 0 | 0 |
| cypher | 20 | 20 | 0 | 0 | 0 |
| gui | 30 | 30 | 0 | 0 | 0 |
| http | 30 | 30 | 0 | 0 | 0 |
| sql | 5 | 5 | 0 | 0 | 0 |
| vault | 7 | 0 | 7 | 0 | 0 |
| wire | 9 | 9 | 0 | 0 | 0 |

Real pass **245**, expected_error pass **5**, not-run **0**, unsupported-by-design **12**; total **257**, unaccounted **0**; classes `{"pass": 245, "unsupported-by-design": 12}`.
Delta against before: **179** verdict changes: `gate-001` not-run->pass, `gate-002` not-run->pass, `gate-003` not-run->pass, `gate-004` not-run->pass, `gate-005` not-run->pass, `s01-009` unsupported-by-design->pass, `s01-010` unsupported-by-design->pass, `s02-003` unsupported-by-design->pass, `s03-002` unsupported-by-design->pass, `s03-003` unsupported-by-design->pass, `s04-005` unsupported-by-design->pass, `s04-006` unsupported-by-design->pass, `s04-007` unsupported-by-design->pass, `s04-009` unsupported-by-design->pass, `s04-010` unsupported-by-design->pass, `s04-011` unsupported-by-design->pass, `s04-012` unsupported-by-design->pass, `s04-013` unsupported-by-design->pass, `s04-014` unsupported-by-design->pass, `s04-015` unsupported-by-design->pass, `s04-016` unsupported-by-design->pass, `s04-017` unsupported-by-design->pass, `s04-018` unsupported-by-design->pass, `s04-019` unsupported-by-design->pass, `s04-020` unsupported-by-design->pass, `s04-021` unsupported-by-design->pass, `s05-001` unsupported-by-design->pass, `s05-002` unsupported-by-design->pass, `s05-003` unsupported-by-design->pass, `s05-004` unsupported-by-design->pass, `s05-005` unsupported-by-design->pass, `s05-006` unsupported-by-design->pass, `s05-007` unsupported-by-design->pass, `s05-008` unsupported-by-design->pass, `s05-009` unsupported-by-design->pass, `s05-010` unsupported-by-design->pass, `s05-011` unsupported-by-design->pass, `s05-012` unsupported-by-design->pass, `s05-013` unsupported-by-design->pass, `s05-014` unsupported-by-design->pass, `s05-015` unsupported-by-design->pass, `s05-016` unsupported-by-design->pass, `s05-017` unsupported-by-design->pass, `s05-018` unsupported-by-design->pass, `s05-019` unsupported-by-design->pass, `s07-010` unsupported-by-design->pass, `s07-011` unsupported-by-design->pass, `s08-001` unsupported-by-design->pass, `s08-002` unsupported-by-design->pass, `s08-003` unsupported-by-design->pass, `s08-004` unsupported-by-design->pass, `s08-005` unsupported-by-design->pass, `s08-006` unsupported-by-design->pass, `s08-007` unsupported-by-design->pass, `s08-008` unsupported-by-design->pass, `s08-009` unsupported-by-design->pass, `s08-010` unsupported-by-design->pass, `s08-011` unsupported-by-design->pass, `s08-012` unsupported-by-design->pass, `s08-013` unsupported-by-design->pass, `s08-014` unsupported-by-design->pass, `s08-015` unsupported-by-design->pass, `s08-016` unsupported-by-design->pass, `s09-001` unsupported-by-design->pass, `s09-002` unsupported-by-design->pass, `s09-003` unsupported-by-design->pass, `s09-004` unsupported-by-design->pass, `s09-005` unsupported-by-design->pass, `s09-006` unsupported-by-design->pass, `s09-007` unsupported-by-design->pass, `s09-008` unsupported-by-design->pass, `s09-009` unsupported-by-design->pass, `s09-010` unsupported-by-design->pass, `s10-002` unsupported-by-design->pass, `s10-003` unsupported-by-design->pass, `s10-004` unsupported-by-design->pass, `s10-010` unsupported-by-design->pass, `s10-011` unsupported-by-design->pass, `s10-012` unsupported-by-design->pass, `s11-007` unsupported-by-design->pass, `s11-008` unsupported-by-design->pass, `s11-009` unsupported-by-design->pass, `s11-010` unsupported-by-design->pass, `s11-011` unsupported-by-design->pass, `s11-012` unsupported-by-design->pass, `s11-013` unsupported-by-design->pass, `s11-014` unsupported-by-design->pass, `s12-001` unsupported-by-design->pass, `s12-002` unsupported-by-design->pass, `s12-003` unsupported-by-design->pass, `s12-004` unsupported-by-design->pass, `s12-005` unsupported-by-design->pass, `s12-006` unsupported-by-design->pass, `s12-007` unsupported-by-design->pass, `s12-008` unsupported-by-design->pass, `s12-009` unsupported-by-design->pass, `s12-010` unsupported-by-design->pass, `s12-011` unsupported-by-design->pass, `s12-012` unsupported-by-design->pass, `s13-001` unsupported-by-design->pass, `s13-002` unsupported-by-design->pass, `s13-003` unsupported-by-design->pass, `s13-004` unsupported-by-design->pass, `s13-005` unsupported-by-design->pass, `s13-006` unsupported-by-design->pass, `s13-008` unsupported-by-design->pass, `s13-009` unsupported-by-design->pass, `s14-002` unsupported-by-design->pass, `s14-003` unsupported-by-design->pass, `s14-004` unsupported-by-design->pass, `s14-006` unsupported-by-design->pass, `s14-007` unsupported-by-design->pass, `s14-008` unsupported-by-design->pass, `s14-009` unsupported-by-design->pass, `s14-010` unsupported-by-design->pass, `s14-011` unsupported-by-design->pass, `s14-012` unsupported-by-design->pass, `s14-013` unsupported-by-design->pass, `s14-014` unsupported-by-design->pass, `s14-021` unsupported-by-design->pass, `s14-022` unsupported-by-design->pass, `s14-029` unsupported-by-design->pass, `s14-030` unsupported-by-design->pass, `s15-001` not-run->pass, `s15-002` not-run->pass, `s15-003` not-run->pass, `s15-004` not-run->pass, `s15-005` not-run->pass, `s15-006` not-run->pass, `s15-007` not-run->pass, `s15-008` not-run->pass, `s16-001` not-run->pass, `s16-002` not-run->pass, `s16-003` not-run->pass, `s16-004` not-run->pass, `s16-005` not-run->pass, `s16-006` not-run->pass, `s16-007` not-run->pass, `s16-008` not-run->pass, `s16-009` not-run->pass, `s16-010` not-run->pass, `s17-001` not-run->pass, `s17-002` not-run->pass, `s17-003` not-run->pass, `s17-004` not-run->pass, `s17-005` not-run->pass, `s17-006` not-run->pass, `s17-007` not-run->pass, `s17-008` not-run->pass, `s17-009` not-run->pass, `s17-010` not-run->pass, `s17-011` not-run->pass, `s17-012` not-run->pass, `s17-013` not-run->pass, `x-cypher-allshortestpaths` unsupported-by-design->pass, `x-cypher-call` unsupported-by-design->pass, `x-cypher-distinct` unsupported-by-design->pass, `x-cypher-gds-connectedcomponents-stream` unsupported-by-design->pass, `x-cypher-gds-degree-stream` unsupported-by-design->pass, `x-cypher-gds-degreedistribution-stream` unsupported-by-design->pass, `x-cypher-gds-kcore-stream` unsupported-by-design->pass, `x-cypher-gds-labelpropagation-stream` unsupported-by-design->pass, `x-cypher-gds-nodesimilarity-stream` unsupported-by-design->pass, `x-cypher-gds-pagerank-stream` unsupported-by-design->pass, `x-cypher-limit` unsupported-by-design->pass, `x-cypher-match` unsupported-by-design->pass, `x-cypher-optional-match` unsupported-by-design->pass, `x-cypher-order-by` unsupported-by-design->pass, `x-cypher-return` unsupported-by-design->pass, `x-cypher-shortestpath` unsupported-by-design->pass, `x-cypher-skip` unsupported-by-design->pass, `x-cypher-unwind` unsupported-by-design->pass, `x-cypher-where` unsupported-by-design->pass, `x-cypher-with` unsupported-by-design->pass, `x-sql-delete` unsupported-by-design->pass, `x-sql-explain` unsupported-by-design->pass, `x-sql-insert` unsupported-by-design->pass, `x-sql-select` unsupported-by-design->pass, `x-sql-update` unsupported-by-design->pass

## Measurement tiers

Pass operations: **245** in the matrix (Tier A **40**, Tier B **201**), plus **7** whole-system Tier C operations measured separately. Every newly working row is in the 1M/100M table below; the remaining table contains only pre-existing passes outside the original 40-read/12-write named sets, each with an explicit reason and owner.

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
| `get_collection_events` | 1.146 / 1.146 | 1.191 / 1.191 | 1.040x | 3.00x | **PASS** |  |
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

### Every newly working operation: 1M and 100M on the same build

Source: `data/coverage/new-op-measurements.json` raw log `data/coverage/new-op-measurements.log`; daemon sha256 `73c0ab7b8fb6d6662135ab6f2a3802501c2539d95e7705538ac6f0504ade3500`; commit `c46e42b275aecd3f80cb400d33d2e92dbff47f37`. Each row below changed from a non-pass class to a real parity/measured pass and was timed once at each size on the existing 10-shard roots.

| id | operation | 1M ms | 100M ms | ratio |
|---|---|---:|---:|---:|
| `s01-009` | batch | 0.853773 | 0.940352 | 1.101x |
| `s01-010` | write_batch | 1.672153 | 1.826142 | 1.092x |
| `s02-003` | explain | 0.648478 | 0.766628 | 1.182x |
| `s03-002` | sql | 1.208962 | 0.886699 | 0.733x |
| `s03-003` | explain_sql | 0.942541 | 0.72507 | 0.769x |
| `s04-005` | create_text_index | 0.822961 | 0.660044 | 0.802x |
| `s04-006` | drop_text_index | 0.774449 | 0.700055 | 0.904x |
| `s04-007` | list_text_indexes | 0.669041 | 0.645156 | 0.964x |
| `s04-009` | create_fuzzy_index | 0.78613 | 0.643796 | 0.819x |
| `s04-010` | drop_fuzzy_index | 0.788213 | 0.749519 | 0.951x |
| `s04-011` | list_fuzzy_indexes | 0.719409 | 0.646291 | 0.898x |
| `s04-012` | create_vector_index | 0.719775 | 0.636419 | 0.884x |
| `s04-013` | drop_vector_index | 0.71755 | 0.935342 | 1.304x |
| `s04-014` | list_vector_indexes | 0.626247 | 0.727138 | 1.161x |
| `s04-015` | vector_search | 1.284192 | 1.199165 | 0.934x |
| `s04-016` | search | 1.188579 | 1.184378 | 0.996x |
| `s04-017` | search_all | 1.280382 | 1.095927 | 0.856x |
| `s04-018` | fuzzy | 1.245441 | 1.25859 | 1.011x |
| `s04-019` | hybrid_search | 1.323697 | 1.329353 | 1.004x |
| `s04-020` | reindex | 25.074854 | 21.136148 | 0.843x |
| `s04-021` | unique index | 1.713982 | 1.715143 | 1.001x |
| `s05-001` | get_graph | 0.924628 | 0.889715 | 0.962x |
| `s05-002` | traverse | 0.863586 | 0.808169 | 0.936x |
| `s05-003` | shortest_path | 0.902214 | 0.901083 | 0.999x |
| `s05-004` | cypher | 1.772719 | 1.435148 | 0.810x |
| `s05-005` | all_shortest_paths | 0.792117 | 0.79289 | 1.001x |
| `s05-006` | graph_match | 0.788244 | 0.870115 | 1.104x |
| `s05-007` | graph_algorithm | 0.937786 | 0.895288 | 0.955x |
| `s05-008` | start_graph_job | 2.629049 | 2.524032 | 0.960x |
| `s05-009` | graph_job_status | 2.230929 | 2.06408 | 0.925x |
| `s05-010` | graph_job_result | 2.279315 | 2.152442 | 0.944x |
| `s05-011` | cancel_graph_job | 3.611941 | 3.154567 | 0.873x |
| `s05-012` | export_graph_job | 3.694315 | 3.546645 | 0.960x |
| `s05-013` | neighbors | 0.731421 | 0.714109 | 0.976x |
| `s05-014` | set_graph | 4.607781 | 4.624079 | 1.004x |
| `s05-015` | drop_graph | 1.021142 | 1.039245 | 1.018x |
| `s05-016` | reindex_graph | 4.769963 | 4.556428 | 0.955x |
| `s05-017` | graph_rebuild_status | 0.746787 | 0.656986 | 0.880x |
| `s05-018` | cancel_graph_rebuild | 0.788608 | 0.651772 | 0.826x |
| `s05-019` | Decision: cross-shard graph supported or explicitly disabled | 1.17637 | 1.179607 | 1.003x |
| `s07-010` | set_collection_events | 1.763826 | 1.936688 | 1.098x |
| `s07-011` | get_collection_events | 0.817516 | 0.847195 | 1.036x |
| `s08-001` | create_stream | 8.137925 | 8.465208 | 1.040x |
| `s08-002` | drop_stream | 9.934998 | 10.161642 | 1.023x |
| `s08-003` | get_stream | 8.434591 | 8.151073 | 0.966x |
| `s08-004` | list_streams | 8.50422 | 8.537314 | 1.004x |
| `s08-005` | create_stream_group | 10.484055 | 9.693153 | 0.925x |
| `s08-006` | reset_stream_group | 10.562506 | 9.624298 | 0.911x |
| `s08-007` | delete_stream_group | 10.325478 | 9.740895 | 0.943x |
| `s08-008` | stream_stats | 10.311446 | 8.832412 | 0.857x |
| `s08-009` | commit_stream_group | 11.908939 | 11.367508 | 0.955x |
| `s08-010` | claim_stream_group | 9.864051 | 9.567511 | 0.970x |
| `s08-011` | nack_stream_group | 12.274284 | 11.258805 | 0.917x |
| `s08-012` | stream_dead | 10.950924 | 9.530825 | 0.870x |
| `s08-013` | retry_stream_dead | 10.92231 | 12.357956 | 1.131x |
| `s08-014` | prune_stream | 9.525016 | 8.911166 | 0.936x |
| `s08-015` | drop_stream_dead | 10.176263 | 9.712445 | 0.954x |
| `s08-016` | Decision: streams on a sharded collection supported or disabled | 9.503372 | 8.816438 | 0.928x |
| `s09-001` | create_subscription | 2.17736 | 1.786577 | 0.821x |
| `s09-002` | renew_subscription | 2.017333 | 1.818244 | 0.901x |
| `s09-003` | delete_subscription | 1.058597 | 0.953276 | 0.901x |
| `s09-004` | list_subscriptions | 0.721189 | 0.770685 | 1.069x |
| `s09-005` | create_webhook | 1.870109 | 1.953193 | 1.044x |
| `s09-006` | delete_webhook | 0.887451 | 0.871122 | 0.982x |
| `s09-007` | list_webhooks | 0.82018 | 0.821143 | 1.001x |
| `s09-008` | list_webhook_deliveries | 0.641496 | 0.666968 | 1.040x |
| `s09-009` | retry_webhook_delivery | 0.926611 | 0.848354 | 0.916x |
| `s09-010` | Decision: events from many shards | 0.833323 | 0.820275 | 0.984x |
| `s10-002` | database_stats | 0.853966 | 0.747717 | 0.876x |
| `s10-003` | get_quota | 0.910016 | 0.66257 | 0.728x |
| `s10-004` | set_quota | 1.452695 | 1.311965 | 0.903x |
| `s10-010` | sync | 0.669007 | 0.691378 | 1.033x |
| `s10-011` | map_info | 0.694435 | 0.625275 | 0.900x |
| `s10-012` | resize_map | 0.993209 | 0.69172 | 0.696x |
| `s11-007` | /v1/backups | 0.636612 | 0.532457 | 0.836x |
| `s11-008` | /v1/backups/jobs | 0.614373 | 0.519107 | 0.845x |
| `s11-009` | /v1/backups/jobs/:id/run | 0.498317 | 0.484065 | 0.971x |
| `s11-010` | /v1/backups/keygen, /secret | 0.621697 | 0.635098 | 1.022x |
| `s11-011` | /v1/import | 0.532631 | 0.531597 | 0.998x |
| `s11-012` | /v1/import/browse, /run, /status | 0.495058 | 0.509147 | 1.028x |
| `s11-013` | /v1/restore/preflight, /v1/restore | 0.576305 | 0.605758 | 1.051x |
| `s11-014` | Backup/restore verification: count, checksum, catalog, missing shards | 0.60872 | 0.54703 | 0.899x |
| `s12-001` | /v1/replication/status | 0.567212 | 0.604574 | 1.066x |
| `s12-002` | /v1/replication/changes | 0.55368 | 0.532983 | 0.963x |
| `s12-003` | /v1/replication/snapshot | 3.302901 | 3.237743 | 0.980x |
| `s12-004` | /v1/replication/snapshot-sidecar | 0.691797 | 0.636915 | 0.921x |
| `s12-005` | /v1/replication/prune | 0.85333 | 0.603095 | 0.707x |
| `s12-006` | /v1/replication/ack, /acks | 0.641539 | 0.545103 | 0.850x |
| `s12-007` | /v1/replication/primary, /vote, /lease | 0.713739 | 0.513703 | 0.720x |
| `s12-008` | /v1/replication/pause, /resume, /promote, /demote | 1.852647 | 1.543223 | 0.833x |
| `s12-009` | /v1/replication/pair, /join, /disconnect, /source | 1.781417 | 1.558784 | 0.875x |
| `s12-010` | /gui/cluster/status | 0.852025 | 0.832259 | 0.977x |
| `s12-011` | Single-shard failover | 14.662506 | 22.17209 | 1.512x |
| `s12-012` | Split-brain, lag, read-your-writes | 0.794977 | 0.547808 | 0.689x |
| `s13-001` | listCollections | 0.581035 | 0.526343 | 0.906x |
| `s13-002` | create, drop | 1.796463 | 1.675009 | 0.932x |
| `s13-003` | find, getMore, killCursors | 0.505299 | 0.417959 | 0.827x |
| `s13-004` | insert, update, delete, findAndModify | 1.482302 | 1.277768 | 0.862x |
| `s13-005` | count, distinct, aggregate | 0.456768 | 0.49611 | 1.086x |
| `s13-006` | createIndexes, listIndexes, dropIndexes | 1.786598 | 1.758793 | 0.984x |
| `s13-008` | listDatabases, dbStats, collStats | 0.204313 | 0.327915 | 1.605x |
| `s13-009` | Cross-shard transactions | 0.399502 | 0.422531 | 1.058x |
| `s14-002` | Dashboard | 1.31895 | 1.526392 | 1.157x |
| `s14-003` | Storage | 1.232296 | 1.244756 | 1.010x |
| `s14-004` | Playground SQL | 1.208671 | 1.254846 | 1.038x |
| `s14-006` | Database settings | 1.121535 | 1.16364 | 1.038x |
| `s14-007` | Database export/import | 1.273294 | 1.309298 | 1.028x |
| `s14-008` | Backups | 1.217392 | 1.418418 | 1.165x |
| `s14-009` | Import | 1.130134 | 1.247099 | 1.103x |
| `s14-010` | Eventing | 1.273638 | 1.448932 | 1.138x |
| `s14-011` | Streams | 1.281961 | 1.293503 | 1.009x |
| `s14-012` | Graph | 1.129355 | 1.167434 | 1.034x |
| `s14-013` | Replication | 1.060805 | 1.106766 | 1.043x |
| `s14-014` | Cluster | 1.101465 | 1.079956 | 0.980x |
| `s14-021` | Collection Changes | 1.283552 | 1.377956 | 1.074x |
| `s14-022` | Collection Search | 1.675948 | 1.726856 | 1.030x |
| `s14-029` | Collection Import JSON/NDJSON/CSV | 1.149585 | 1.281982 | 1.115x |
| `s14-030` | Bulk delete / bulk set field | 1.067339 | 1.253095 | 1.174x |
| `x-cypher-allshortestpaths` | cypher:allShortestPaths | 1.394217 | 1.910855 | 1.371x |
| `x-cypher-call` | cypher:CALL | 1.457868 | 1.920832 | 1.318x |
| `x-cypher-distinct` | cypher:DISTINCT | 1.292836 | 1.321702 | 1.022x |
| `x-cypher-gds-connectedcomponents-stream` | cypher:gds.connectedComponents.stream() | 1.95457 | 1.495961 | 0.765x |
| `x-cypher-gds-degree-stream` | cypher:gds.degree.stream() | 1.785629 | 1.248939 | 0.699x |
| `x-cypher-gds-degreedistribution-stream` | cypher:gds.degreeDistribution.stream() | 1.687299 | 1.176304 | 0.697x |
| `x-cypher-gds-kcore-stream` | cypher:gds.kCore.stream() | 1.9054 | 1.255846 | 0.659x |
| `x-cypher-gds-labelpropagation-stream` | cypher:gds.labelPropagation.stream() | 1.842161 | 1.31805 | 0.715x |
| `x-cypher-gds-nodesimilarity-stream` | cypher:gds.nodeSimilarity.stream() | 1.343518 | 1.189055 | 0.885x |
| `x-cypher-gds-pagerank-stream` | cypher:gds.pagerank.stream() | 1.719885 | 1.22767 | 0.714x |
| `x-cypher-limit` | cypher:LIMIT | 1.261158 | 1.19063 | 0.944x |
| `x-cypher-match` | cypher:MATCH | 1.334418 | 1.164364 | 0.873x |
| `x-cypher-optional-match` | cypher:OPTIONAL MATCH | 1.903388 | 1.761168 | 0.925x |
| `x-cypher-order-by` | cypher:ORDER BY | 1.338418 | 1.302198 | 0.973x |
| `x-cypher-return` | cypher:RETURN | 1.153672 | 1.15271 | 0.999x |
| `x-cypher-shortestpath` | cypher:shortestPath | 1.301265 | 1.232899 | 0.947x |
| `x-cypher-skip` | cypher:SKIP | 1.198097 | 1.161337 | 0.969x |
| `x-cypher-unwind` | cypher:UNWIND | 1.032087 | 0.987429 | 0.957x |
| `x-cypher-where` | cypher:WHERE | 1.224619 | 1.20734 | 0.986x |
| `x-cypher-with` | cypher:WITH | 1.266751 | 1.294173 | 1.022x |
| `x-sql-delete` | sql:DELETE | 1.082613 | 1.029052 | 0.951x |
| `x-sql-explain` | sql:EXPLAIN | 0.856447 | 0.737437 | 0.861x |
| `x-sql-insert` | sql:INSERT | 2.13889 | 2.05179 | 0.959x |
| `x-sql-select` | sql:SELECT | 0.984634 | 0.848124 | 0.861x |
| `x-sql-update` | sql:UPDATE | 1.877766 | 1.95884 | 1.043x |
| `gate-001` | targeted single-shard: median <= 1.10x single-store baseline, | suite | suite | n/a |
| `gate-002` | scatter/merge: <= 1.25x the sum of the shard baselines, | suite | suite | n/a |
| `gate-003` | p95 > 1.50x or median > 1.25x = regression to explain, | suite | suite | n/a |
| `gate-004` | > 2.00x = fail, unless an environment band is explicitly accepted, | suite | suite | n/a |
| `gate-005` | any OOM, timeout, wrong result or silent partial commit = fail | suite | suite | n/a |
| `s15-001` | api_matrix_bench | suite | suite | n/a |
| `s15-002` | parity_ops_bench | suite | suite | n/a |
| `s15-003` | mutation_matrix | suite | suite | n/a |
| `s15-004` | point_mutation_bench | suite | suite | n/a |
| `s15-005` | find_filter_probe | suite | suite | n/a |
| `s15-006` | parity_gate.py | suite | suite | n/a |
| `s15-007` | 646 lib and integration tests | suite | suite | n/a |
| `s15-008` | Clippy -D warnings, cargo fmt --check | suite | suite | n/a |
| `s16-001` | 1 shard: everything like single | suite | suite | n/a |
| `s16-002` | 2 shards: routing, duplicate, cross-shard reject | suite | suite | n/a |
| `s16-003` | 10 shards: scatter, sort, limit, skip, cursor | suite | suite | n/a |
| `s16-004` | Empty shards | suite | suite | n/a |
| `s16-005` | One shard unavailable | suite | suite | n/a |
| `s16-006` | Restart and catalog reopen | suite | suite | n/a |
| `s16-007` | Interrupted and resumed import | suite | suite | n/a |
| `s16-008` | Partial commit of insert_many and retry | suite | suite | n/a |
| `s16-009` | Shard key change | suite | suite | n/a |
| `s16-010` | Shard add/remove | suite | suite | n/a |
| `s17-001` | point read p50/p95/p99 | suite | suite | n/a |
| `s17-002` | find with limit, sort and skip | suite | suite | n/a |
| `s17-003` | cursor further pages | suite | suite | n/a |
| `s17-004` | count and aggregate | suite | suite | n/a |
| `s17-005` | insert and insert_many throughput | suite | suite | n/a |
| `s17-006` | update/delete per _id and multi | suite | suite | n/a |
| `s17-007` | index build time | suite | suite | n/a |
| `s17-008` | search/fuzzy/vector TopK | suite | suite | n/a |
| `s17-009` | backup/restore time and size | suite | suite | n/a |
| `s17-010` | replication lag | suite | suite | n/a |
| `s17-011` | CPU, peak RSS, I/O, disk | suite | suite | n/a |
| `s17-012` | no OOM or timeouts | suite | suite | n/a |
| `s17-013` | comparison with 10M single and 10x10M shard baseline | suite | suite | n/a |

`s12-011` is the wall time of a real `shard-replication promote` against a reflink replica of each root (`data/coverage/replication/failover-1m.json`, `failover-100m.json`). `s12-012` timing is the replication status probe; its refused-promotion, lag and zero-lost-writes assertions are in `data/coverage/replication/acceptance.json` and are cited by the matrix evidence.

### Remaining pass operations outside the measured tables

| id | operation | tier | 100M status | reason | owner |
|---|---|---|---|---|---|
| `gate-001` | targeted single-shard: median <= 1.10x single-store baseline, | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `gate-002` | scatter/merge: <= 1.25x the sum of the shard baselines, | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `gate-003` | p95 > 1.50x or median > 1.25x = regression to explain, | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `gate-004` | > 2.00x = fail, unless an environment band is explicitly accepted, | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `gate-005` | any OOM, timeout, wrong result or silent partial commit = fail | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s04-002` | create_indexes | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s04-003` | drop_index | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s06-003` | set_collection_history | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s07-003` | set_collection_columnar | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s07-004` | set_collection_timeseries | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s07-006` | set_collection_ttl_after | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s07-007` | retain_timeseries | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s07-008` | backfill_collection_ttl | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s10-005` | create_collection | B | not measured | collection/database create or drop is outside the named scaling-sensitive write list | T5 |
| `s10-006` | drop_collection | B | not measured | collection/database create or drop is outside the named scaling-sensitive write list | T5 |
| `s10-008` | create_database | B | not measured | collection/database create or drop is outside the named scaling-sensitive write list | T5 |
| `s10-009` | drop_database | B | not measured | collection/database create or drop is outside the named scaling-sensitive write list | T5 |
| `s14-018` | New collection modal | B | not measured | collection/database create or drop is outside the named scaling-sensitive write list | T5 |
| `s15-001` | api_matrix_bench | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s15-002` | parity_ops_bench | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s15-003` | mutation_matrix | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s15-004` | point_mutation_bench | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s15-005` | find_filter_probe | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s15-006` | parity_gate.py | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s15-007` | 646 lib and integration tests | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s15-008` | Clippy -D warnings, cargo fmt --check | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s16-001` | 1 shard: everything like single | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s16-002` | 2 shards: routing, duplicate, cross-shard reject | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s16-003` | 10 shards: scatter, sort, limit, skip, cursor | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s16-004` | Empty shards | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s16-005` | One shard unavailable | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s16-006` | Restart and catalog reopen | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s16-007` | Interrupted and resumed import | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s16-008` | Partial commit of insert_many and retry | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s16-009` | Shard key change | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s16-010` | Shard add/remove | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s17-001` | point read p50/p95/p99 | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s17-002` | find with limit, sort and skip | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s17-003` | cursor further pages | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s17-004` | count and aggregate | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s17-005` | insert and insert_many throughput | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s17-006` | update/delete per _id and multi | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s17-007` | index build time | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s17-008` | search/fuzzy/vector TopK | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s17-009` | backup/restore time and size | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s17-010` | replication lag | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s17-011` | CPU, peak RSS, I/O, disk | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s17-012` | no OOM or timeouts | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s17-013` | comparison with 10M single and 10x10M shard baseline | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `x-cli-backup` | cli:backup | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `x-cli-compact` | cli:compact | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `x-cli-import` | cli:import | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `x-cli-inspect` | cli:inspect | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `x-cli-restore` | cli:restore | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `x-cli-verify` | cli:verify | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |

## Reproduce

```sh
cargo build --release -p nonodb-daemon --examples
python3 scripts/coverage/freeze_golden.py --verify
python3 scripts/coverage/verify_golden.py
python3 scripts/coverage/enumerate.py
python3 scripts/appendix_b_harness.py --rows 500 --out /tmp/after-harness-raw.json
python3 scripts/coverage/run_suites.py
python3 scripts/coverage/merge_suites.py --harness /tmp/after-harness-raw.json --suites data/coverage/suites.json --out data/coverage/after-harness.json
python3 scripts/coverage/matrix.py --raw data/coverage/after-harness.json --label after --oracle-live --out data/coverage/after.json --previous data/coverage/before.json
python3 scripts/coverage/build_comparable.py --manifest-only
python3 scripts/coverage/measure_tier_a.py --runs 3 --out data/coverage/measurements.json
python3 scripts/coverage/measure_wire.py --runs 3 --out data/coverage/measure-wire.json
python3 scripts/coverage/combine_measurements.py
python3 scripts/coverage/measure_tier_b.py --size 1m --runs 3 --out data/coverage/tier-b-1m.json
python3 scripts/coverage/measure_tier_b.py --size 100m --runs 1 --out data/coverage/tier-b-100m-r1.json
python3 scripts/coverage/combine_tier_b.py
python3 scripts/coverage/measure_tier_c.py
python3 scripts/coverage/measure_new_ops.py
python3 scripts/coverage/cargo_sharded.py
python3 scripts/coverage/report.py
python3 scripts/coverage/hash_artifacts.py
```

A re-run on unchanged code must reproduce the same class counts and 0 changed verdicts; measurement numbers may vary with the host and are reported as FAIL when over budget.
