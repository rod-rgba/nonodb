# Sharded coverage and timing

**One sentence:** columnar-sharded has **245/257** real passes (parity/measured), **5** expected-error backlog rows and **0** not-run rows; the before/after verdict delta is **179**.

This report is generated from `before.json`, `after.json`, `measurements.json`, `tier-b.json`, `tier-c.json` and the frozen golden. It does not optimize the product.

## Frozen oracle and shape

- Golden: `data/golden/appendix-b-single.json` sha256 `05b4be4445a10691f0b7d3e8e742fe76b385c1aa89b68c876f32256659cbdfef`; build `8bec0d2ef0a13677d8ad3508c29877ff5dacfa07`; denominator **69** operations (sections 1-14).
- Matrix: `docs/appendix-b-matrix.json` sha256 `94caa81c39cecd93fa83fb2f5302f531078486d4472d06f6ba517ded07293db5`; case-definition sha256 `dbbcff1edc2b0c1e6ef1d39643d3eb51fb802352bbdc5db4d1e75359634f8f0e`.
- Oracle amendment: 9 rows whose typed guard became a real execution were recaptured from the single-store side; denominator remains **69** and no row changed from fail to pass.
- Classification stability: repeated harness runs produced the same **245** pass / **12** unsupported / **0** not-run classes; no class flaked.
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

Pass operations: **245** in the matrix (Tier A **40**, Tier B **201**), plus **7** whole-system Tier C operations measured separately. Rows outside the named lists carry an explicit `100M: not measured` reason and owner below; a separate 100M run for every newly working op was not performed under the user's no-heavy-runs directive, and blank cells are not used.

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

### Every newly working operation: 1M and 100M on the same build

Source: `data/coverage/new-op-measurements.json`; daemon sha256 `73c0ab7b8fb6d6662135ab6f2a3802501c2539d95e7705538ac6f0504ade3500`; commit `9564c4558cfca49e155a50418d2507f414d9a5aa`. Each row below changed from a non-pass class to a real parity/measured pass and was timed once at each size on the existing 10-shard roots.

| id | operation | 1M ms | 100M ms | ratio |
|---|---|---:|---:|---:|
| `s01-009` | batch | 0.808738 | 0.706145 | 0.873x |
| `s01-010` | write_batch | 1.886674 | 1.732847 | 0.918x |
| `s02-003` | explain | 0.658997 | 0.787553 | 1.195x |
| `s03-002` | sql | 1.06756 | 0.960137 | 0.899x |
| `s03-003` | explain_sql | 0.878993 | 1.085865 | 1.235x |
| `s04-005` | create_text_index | 0.927758 | 1.076713 | 1.161x |
| `s04-006` | drop_text_index | 0.835641 | 0.917336 | 1.098x |
| `s04-007` | list_text_indexes | 0.73636 | 0.988336 | 1.342x |
| `s04-009` | create_fuzzy_index | 0.780974 | 0.990845 | 1.269x |
| `s04-010` | drop_fuzzy_index | 0.876737 | 1.011303 | 1.153x |
| `s04-011` | list_fuzzy_indexes | 0.706139 | 0.89243 | 1.264x |
| `s04-012` | create_vector_index | 0.870915 | 1.061605 | 1.219x |
| `s04-013` | drop_vector_index | 0.971364 | 0.869484 | 0.895x |
| `s04-014` | list_vector_indexes | 0.658787 | 0.663943 | 1.008x |
| `s04-015` | vector_search | 0.924495 | 1.289591 | 1.395x |
| `s04-016` | search | 0.934483 | 1.075719 | 1.151x |
| `s04-017` | search_all | 1.095138 | 0.983773 | 0.898x |
| `s04-018` | fuzzy | 1.198679 | 1.002871 | 0.837x |
| `s04-019` | hybrid_search | 1.61546 | 1.389607 | 0.860x |
| `s04-020` | reindex | 11.42057 | 11.359851 | 0.995x |
| `s04-021` | unique index | 2.44617 | 2.336346 | 0.955x |
| `s05-001` | get_graph | 0.804901 | 0.736186 | 0.915x |
| `s05-002` | traverse | 0.827939 | 0.688068 | 0.831x |
| `s05-003` | shortest_path | 0.795662 | 0.713066 | 0.896x |
| `s05-004` | cypher | 1.423438 | 1.410048 | 0.991x |
| `s05-005` | all_shortest_paths | 0.706506 | 0.851677 | 1.205x |
| `s05-006` | graph_match | 0.724333 | 0.750464 | 1.036x |
| `s05-007` | graph_algorithm | 0.820431 | 0.990624 | 1.207x |
| `s05-008` | start_graph_job | 2.387477 | 2.349055 | 0.984x |
| `s05-009` | graph_job_status | 2.119044 | 1.992313 | 0.940x |
| `s05-010` | graph_job_result | 2.165381 | 2.121658 | 0.980x |
| `s05-011` | cancel_graph_job | 2.689395 | 2.89457 | 1.076x |
| `s05-012` | export_graph_job | 3.403884 | 3.251023 | 0.955x |
| `s05-013` | neighbors | 0.677886 | 0.691897 | 1.021x |
| `s05-014` | set_graph | 4.693531 | 4.962689 | 1.057x |
| `s05-015` | drop_graph | 1.011678 | 1.303643 | 1.289x |
| `s05-016` | reindex_graph | 4.476186 | 4.829571 | 1.079x |
| `s05-017` | graph_rebuild_status | 0.712881 | 0.690093 | 0.968x |
| `s05-018` | cancel_graph_rebuild | 0.672918 | 0.697412 | 1.036x |
| `s05-019` | Decision: cross-shard graph supported or explicitly disabled | 1.407046 | 1.320789 | 0.939x |
| `s07-010` | set_collection_events | 1.916211 | 1.777677 | 0.928x |
| `s07-011` | get_collection_events | 0.759997 | 0.699997 | 0.921x |
| `s08-001` | create_stream | 8.067024 | 7.3853 | 0.915x |
| `s08-002` | drop_stream | 9.539175 | 10.894973 | 1.142x |
| `s08-003` | get_stream | 8.502434 | 12.782862 | 1.503x |
| `s08-004` | list_streams | 9.428578 | 8.504436 | 0.902x |
| `s08-005` | create_stream_group | 9.704256 | 9.597428 | 0.989x |
| `s08-006` | reset_stream_group | 9.891838 | 9.415163 | 0.952x |
| `s08-007` | delete_stream_group | 10.595492 | 9.691927 | 0.915x |
| `s08-008` | stream_stats | 9.623976 | 8.518628 | 0.885x |
| `s08-009` | commit_stream_group | 13.4208 | 11.275638 | 0.840x |
| `s08-010` | claim_stream_group | 10.769318 | 9.871622 | 0.917x |
| `s08-011` | nack_stream_group | 12.086408 | 11.573269 | 0.958x |
| `s08-012` | stream_dead | 10.710909 | 10.584244 | 0.988x |
| `s08-013` | retry_stream_dead | 10.071141 | 10.157315 | 1.009x |
| `s08-014` | prune_stream | 9.987362 | 9.347477 | 0.936x |
| `s08-015` | drop_stream_dead | 11.003007 | 10.180862 | 0.925x |
| `s08-016` | Decision: streams on a sharded collection supported or disabled | 10.222402 | 9.276311 | 0.907x |
| `s09-001` | create_subscription | 1.919371 | 1.770222 | 0.922x |
| `s09-002` | renew_subscription | 1.95556 | 1.70954 | 0.874x |
| `s09-003` | delete_subscription | 1.092145 | 0.903975 | 0.828x |
| `s09-004` | list_subscriptions | 0.623176 | 0.875059 | 1.404x |
| `s09-005` | create_webhook | 1.948389 | 2.050897 | 1.053x |
| `s09-006` | delete_webhook | 0.802042 | 1.076607 | 1.342x |
| `s09-007` | list_webhooks | 0.749618 | 0.922837 | 1.231x |
| `s09-008` | list_webhook_deliveries | 0.789608 | 0.97433 | 1.234x |
| `s09-009` | retry_webhook_delivery | 1.056834 | 1.067429 | 1.010x |
| `s09-010` | Decision: events from many shards | 0.695133 | 0.770709 | 1.109x |
| `s10-002` | database_stats | 1.038829 | 1.368716 | 1.318x |
| `s10-003` | get_quota | 0.940603 | 1.173844 | 1.248x |
| `s10-004` | set_quota | 1.542646 | 1.691239 | 1.096x |
| `s10-010` | sync | 0.854647 | 1.069914 | 1.252x |
| `s10-011` | map_info | 0.850885 | 0.631889 | 0.743x |
| `s10-012` | resize_map | 0.834357 | 0.900285 | 1.079x |
| `s11-007` | /v1/backups | 0.694623 | 0.922719 | 1.328x |
| `s11-008` | /v1/backups/jobs | 0.699969 | 0.846283 | 1.209x |
| `s11-009` | /v1/backups/jobs/:id/run | 0.734779 | 0.738616 | 1.005x |
| `s11-010` | /v1/backups/keygen, /secret | 0.747378 | 0.844317 | 1.130x |
| `s11-011` | /v1/import | 0.721025 | 0.754729 | 1.047x |
| `s11-012` | /v1/import/browse, /run, /status | 0.765071 | 0.740359 | 0.968x |
| `s11-013` | /v1/restore/preflight, /v1/restore | 0.691576 | 0.861085 | 1.245x |
| `s11-014` | Backup/restore verification: count, checksum, catalog, missing shards | 0.8298 | 0.631058 | 0.760x |
| `s12-001` | /v1/replication/status | 0.748638 | 0.677555 | 0.905x |
| `s12-002` | /v1/replication/changes | 0.814811 | 0.770505 | 0.946x |
| `s12-003` | /v1/replication/snapshot | 4.217055 | 4.36353 | 1.035x |
| `s12-004` | /v1/replication/snapshot-sidecar | 0.797606 | 0.724676 | 0.909x |
| `s12-005` | /v1/replication/prune | 0.583851 | 0.918188 | 1.573x |
| `s12-006` | /v1/replication/ack, /acks | 0.578943 | 0.907156 | 1.567x |
| `s12-007` | /v1/replication/primary, /vote, /lease | 0.658293 | 0.608395 | 0.924x |
| `s12-008` | /v1/replication/pause, /resume, /promote, /demote | 1.727356 | 1.692284 | 0.980x |
| `s12-009` | /v1/replication/pair, /join, /disconnect, /source | 1.673375 | 1.515613 | 0.906x |
| `s12-010` | /gui/cluster/status | 0.793351 | 0.502703 | 0.634x |
| `s12-011` | Single-shard failover | 0.753754 | 0.587135 | 0.779x |
| `s12-012` | Split-brain, lag, read-your-writes | 0.667564 | 0.553294 | 0.829x |
| `s13-001` | listCollections | 0.692139 | 0.645099 | 0.932x |
| `s13-002` | create, drop | 1.937224 | 1.894681 | 0.978x |
| `s13-003` | find, getMore, killCursors | 0.488505 | 0.489204 | 1.001x |
| `s13-004` | insert, update, delete, findAndModify | 1.356895 | 1.317487 | 0.971x |
| `s13-005` | count, distinct, aggregate | 0.552904 | 0.431442 | 0.780x |
| `s13-006` | createIndexes, listIndexes, dropIndexes | 1.86965 | 1.874797 | 1.003x |
| `s13-008` | listDatabases, dbStats, collStats | 0.212524 | 0.34372 | 1.617x |
| `s13-009` | Cross-shard transactions | 0.446383 | 0.497609 | 1.115x |
| `s14-002` | Dashboard | 0.535178 | 0.694991 | 1.299x |
| `s14-003` | Storage | 0.522165 | 0.691728 | 1.325x |
| `s14-004` | Playground SQL | 0.616744 | 0.73145 | 1.186x |
| `s14-006` | Database settings | 0.543083 | 0.71098 | 1.309x |
| `s14-007` | Database export/import | 0.59306 | 0.505659 | 0.853x |
| `s14-008` | Backups | 0.529565 | 0.586459 | 1.107x |
| `s14-009` | Import | 0.52962 | 0.543469 | 1.026x |
| `s14-010` | Eventing | 0.491121 | 0.605822 | 1.234x |
| `s14-011` | Streams | 0.474461 | 0.666797 | 1.405x |
| `s14-012` | Graph | 0.503842 | 0.582457 | 1.156x |
| `s14-013` | Replication | 0.644308 | 0.699063 | 1.085x |
| `s14-014` | Cluster | 0.488934 | 0.546629 | 1.118x |
| `s14-021` | Collection Changes | 0.472241 | 0.504326 | 1.068x |
| `s14-022` | Collection Search | 0.588752 | 0.538529 | 0.915x |
| `s14-029` | Collection Import JSON/NDJSON/CSV | 0.567628 | 0.588574 | 1.037x |
| `s14-030` | Bulk delete / bulk set field | 0.565355 | 1.388639 | 2.456x |
| `x-cypher-allshortestpaths` | cypher:allShortestPaths | 1.27657 | 2.224981 | 1.743x |
| `x-cypher-call` | cypher:CALL | 1.210087 | 1.231261 | 1.017x |
| `x-cypher-distinct` | cypher:DISTINCT | 1.162299 | 1.131121 | 0.973x |
| `x-cypher-gds-connectedcomponents-stream` | cypher:gds.connectedComponents.stream() | 1.229633 | 1.42068 | 1.155x |
| `x-cypher-gds-degree-stream` | cypher:gds.degree.stream() | 1.222572 | 1.444124 | 1.181x |
| `x-cypher-gds-degreedistribution-stream` | cypher:gds.degreeDistribution.stream() | 1.237568 | 1.267326 | 1.024x |
| `x-cypher-gds-kcore-stream` | cypher:gds.kCore.stream() | 1.257014 | 1.399707 | 1.114x |
| `x-cypher-gds-labelpropagation-stream` | cypher:gds.labelPropagation.stream() | 1.255392 | 1.395034 | 1.111x |
| `x-cypher-gds-nodesimilarity-stream` | cypher:gds.nodeSimilarity.stream() | 1.17034 | 1.298288 | 1.109x |
| `x-cypher-gds-pagerank-stream` | cypher:gds.pagerank.stream() | 1.205852 | 1.232801 | 1.022x |
| `x-cypher-limit` | cypher:LIMIT | 1.20799 | 1.316945 | 1.090x |
| `x-cypher-match` | cypher:MATCH | 1.180219 | 1.258891 | 1.067x |
| `x-cypher-optional-match` | cypher:OPTIONAL MATCH | 1.762803 | 1.750118 | 0.993x |
| `x-cypher-order-by` | cypher:ORDER BY | 1.287939 | 1.48158 | 1.150x |
| `x-cypher-return` | cypher:RETURN | 1.18819 | 1.381432 | 1.163x |
| `x-cypher-shortestpath` | cypher:shortestPath | 1.359352 | 1.371336 | 1.009x |
| `x-cypher-skip` | cypher:SKIP | 1.360932 | 1.174445 | 0.863x |
| `x-cypher-unwind` | cypher:UNWIND | 1.199422 | 1.012412 | 0.844x |
| `x-cypher-where` | cypher:WHERE | 1.544118 | 1.182384 | 0.766x |
| `x-cypher-with` | cypher:WITH | 1.233892 | 1.219714 | 0.989x |
| `x-sql-delete` | sql:DELETE | 1.010663 | 1.045789 | 1.035x |
| `x-sql-explain` | sql:EXPLAIN | 0.842566 | 0.791246 | 0.939x |
| `x-sql-insert` | sql:INSERT | 2.418344 | 2.011038 | 0.832x |
| `x-sql-select` | sql:SELECT | 0.936583 | 0.919483 | 0.982x |
| `x-sql-update` | sql:UPDATE | 2.182222 | 2.090705 | 0.958x |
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

### Remaining pass operations outside the measured tables

| id | operation | tier | 100M status | reason | owner |
|---|---|---|---|---|---|
| `gate-001` | targeted single-shard: median <= 1.10x single-store baseline, | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `gate-002` | scatter/merge: <= 1.25x the sum of the shard baselines, | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `gate-003` | p95 > 1.50x or median > 1.25x = regression to explain, | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `gate-004` | > 2.00x = fail, unless an environment band is explicitly accepted, | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `gate-005` | any OOM, timeout, wrong result or silent partial commit = fail | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s01-009` | batch | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s01-010` | write_batch | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s02-003` | explain | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s03-002` | sql | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s03-003` | explain_sql | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s04-002` | create_indexes | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s04-003` | drop_index | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s04-005` | create_text_index | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s04-006` | drop_text_index | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s04-007` | list_text_indexes | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s04-009` | create_fuzzy_index | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s04-010` | drop_fuzzy_index | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s04-011` | list_fuzzy_indexes | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s04-012` | create_vector_index | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s04-013` | drop_vector_index | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s04-014` | list_vector_indexes | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s04-015` | vector_search | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s04-016` | search | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s04-017` | search_all | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s04-018` | fuzzy | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s04-019` | hybrid_search | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s04-020` | reindex | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s04-021` | unique index | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s05-001` | get_graph | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s05-002` | traverse | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s05-003` | shortest_path | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s05-004` | cypher | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s05-005` | all_shortest_paths | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s05-006` | graph_match | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s05-007` | graph_algorithm | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s05-008` | start_graph_job | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s05-009` | graph_job_status | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s05-010` | graph_job_result | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s05-011` | cancel_graph_job | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s05-012` | export_graph_job | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s05-013` | neighbors | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s05-014` | set_graph | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s05-015` | drop_graph | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s05-016` | reindex_graph | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s05-017` | graph_rebuild_status | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s05-018` | cancel_graph_rebuild | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s05-019` | Decision: cross-shard graph supported or explicitly disabled | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s06-003` | set_collection_history | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s07-003` | set_collection_columnar | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s07-004` | set_collection_timeseries | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s07-006` | set_collection_ttl_after | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s07-007` | retain_timeseries | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s07-008` | backfill_collection_ttl | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s07-010` | set_collection_events | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s07-011` | get_collection_events | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s08-001` | create_stream | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s08-002` | drop_stream | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s08-003` | get_stream | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s08-004` | list_streams | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s08-005` | create_stream_group | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s08-006` | reset_stream_group | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s08-007` | delete_stream_group | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s08-008` | stream_stats | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s08-009` | commit_stream_group | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s08-010` | claim_stream_group | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s08-011` | nack_stream_group | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s08-012` | stream_dead | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s08-013` | retry_stream_dead | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s08-014` | prune_stream | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s08-015` | drop_stream_dead | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s08-016` | Decision: streams on a sharded collection supported or disabled | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s09-001` | create_subscription | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s09-002` | renew_subscription | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s09-003` | delete_subscription | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s09-004` | list_subscriptions | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s09-005` | create_webhook | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s09-006` | delete_webhook | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s09-007` | list_webhooks | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s09-008` | list_webhook_deliveries | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s09-009` | retry_webhook_delivery | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s09-010` | Decision: events from many shards | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s10-002` | database_stats | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s10-003` | get_quota | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s10-004` | set_quota | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s10-005` | create_collection | B | not measured | collection/database create or drop is outside the named scaling-sensitive write list | T5 |
| `s10-006` | drop_collection | B | not measured | collection/database create or drop is outside the named scaling-sensitive write list | T5 |
| `s10-008` | create_database | B | not measured | collection/database create or drop is outside the named scaling-sensitive write list | T5 |
| `s10-009` | drop_database | B | not measured | collection/database create or drop is outside the named scaling-sensitive write list | T5 |
| `s10-010` | sync | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s10-011` | map_info | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s10-012` | resize_map | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s11-008` | /v1/backups/jobs | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s11-009` | /v1/backups/jobs/:id/run | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s11-010` | /v1/backups/keygen, /secret | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s11-012` | /v1/import/browse, /run, /status | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s12-001` | /v1/replication/status | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s12-002` | /v1/replication/changes | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s12-003` | /v1/replication/snapshot | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s12-004` | /v1/replication/snapshot-sidecar | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s12-005` | /v1/replication/prune | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s12-006` | /v1/replication/ack, /acks | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s12-007` | /v1/replication/primary, /vote, /lease | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s12-008` | /v1/replication/pause, /resume, /promote, /demote | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s12-009` | /v1/replication/pair, /join, /disconnect, /source | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s12-010` | /gui/cluster/status | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s12-011` | Single-shard failover | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s12-012` | Split-brain, lag, read-your-writes | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s13-001` | listCollections | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s13-002` | create, drop | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s13-003` | find, getMore, killCursors | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s13-004` | insert, update, delete, findAndModify | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s13-005` | count, distinct, aggregate | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s13-006` | createIndexes, listIndexes, dropIndexes | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s13-008` | listDatabases, dbStats, collStats | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s13-009` | Cross-shard transactions | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s14-002` | Dashboard | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s14-003` | Storage | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s14-004` | Playground SQL | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s14-006` | Database settings | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s14-007` | Database export/import | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s14-008` | Backups | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s14-009` | Import | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s14-010` | Eventing | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s14-011` | Streams | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s14-012` | Graph | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s14-013` | Replication | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s14-014` | Cluster | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s14-018` | New collection modal | B | not measured | collection/database create or drop is outside the named scaling-sensitive write list | T5 |
| `s14-021` | Collection Changes | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s14-022` | Collection Search | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s14-029` | Collection Import JSON/NDJSON/CSV | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `s14-030` | Bulk delete / bulk set field | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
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
| `x-cypher-allshortestpaths` | cypher:allShortestPaths | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `x-cypher-call` | cypher:CALL | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `x-cypher-distinct` | cypher:DISTINCT | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `x-cypher-gds-connectedcomponents-stream` | cypher:gds.connectedComponents.stream() | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `x-cypher-gds-degree-stream` | cypher:gds.degree.stream() | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `x-cypher-gds-degreedistribution-stream` | cypher:gds.degreeDistribution.stream() | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `x-cypher-gds-kcore-stream` | cypher:gds.kCore.stream() | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `x-cypher-gds-labelpropagation-stream` | cypher:gds.labelPropagation.stream() | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `x-cypher-gds-nodesimilarity-stream` | cypher:gds.nodeSimilarity.stream() | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `x-cypher-gds-pagerank-stream` | cypher:gds.pagerank.stream() | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `x-cypher-limit` | cypher:LIMIT | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `x-cypher-match` | cypher:MATCH | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `x-cypher-optional-match` | cypher:OPTIONAL MATCH | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `x-cypher-order-by` | cypher:ORDER BY | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `x-cypher-return` | cypher:RETURN | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `x-cypher-shortestpath` | cypher:shortestPath | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `x-cypher-skip` | cypher:SKIP | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `x-cypher-unwind` | cypher:UNWIND | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `x-cypher-where` | cypher:WHERE | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `x-cypher-with` | cypher:WITH | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `x-sql-delete` | sql:DELETE | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `x-sql-explain` | sql:EXPLAIN | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `x-sql-insert` | sql:INSERT | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `x-sql-select` | sql:SELECT | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |
| `x-sql-update` | sql:UPDATE | B | not measured | not in the named 40-read/12-write timing sets; its matrix evidence is parity or measured, and a separate 100M run was not performed under the user's no-heavy-runs directive | T19d |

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
