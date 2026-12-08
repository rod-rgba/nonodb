# Sharded coverage and timing

**One sentence:** columnar-sharded has **245/257** real passes (parity/measured), **5** expected-error backlog rows and **0** not-run rows; the before/after verdict delta is **179**.

This report is generated from `before.json`, `after.json`, `measurements.json`, `tier-b.json`, `tier-c.json` and the frozen golden. It does not optimize the product.

## Frozen oracle and shape

- Golden: `data/golden/appendix-b-single.json` sha256 `7890ed111650cb0956ae2c05a14cb11074c45cb71d5ce2ba6af1603560173c8a`; build `8bec0d2ef0a13677d8ad3508c29877ff5dacfa07`; denominator **69** operations (sections 1-14).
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
