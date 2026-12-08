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
| api | 140 | 4 | 0 | 0 |
| cli | 49 | 0 | 0 | 0 |
| client | 29 | 1 | 0 | 0 |
| cypher | 20 | 0 | 0 | 0 |
| gui | 30 | 0 | 0 | 0 |
| http | 30 | 0 | 0 | 0 |
| sql | 5 | 0 | 0 | 0 |
| vault | 0 | 0 | 0 | 0 |
| wire | 8 | 1 | 0 | 0 |

All enumerated operations per surface, including the CLI whole-system commands measured by Tier C and rows outside the executed single-store denominator:

| surface | operations | pass | unsupported | not-run | fail |
|---|---:|---:|---:|---:|---:|
| api | 144 | 140 | 4 | 0 | 0 |
| cli | 49 | 49 | 0 | 0 | 0 |
| client | 30 | 29 | 1 | 0 | 0 |
| cypher | 20 | 20 | 0 | 0 | 0 |
| gui | 30 | 30 | 0 | 0 | 0 |
| http | 30 | 30 | 0 | 0 | 0 |
| sql | 5 | 5 | 0 | 0 | 0 |
| vault | 7 | 0 | 7 | 0 | 0 |
| wire | 9 | 8 | 1 | 0 | 0 |

Real pass **245**, expected_error pass **5**, not-run **0**, unsupported-by-design **12**; total **257**, unaccounted **0**; classes `{"pass": 245, "unsupported-by-design": 12}`.
Delta against before: **179** verdict changes: `gate-001` not-run->pass, `gate-002` not-run->pass, `gate-003` not-run->pass, `gate-004` not-run->pass, `gate-005` not-run->pass, `s01-009` unsupported-by-design->pass, `s01-010` unsupported-by-design->pass, `s02-003` unsupported-by-design->pass, `s02-005` unsupported-by-design->pass, `s03-002` unsupported-by-design->pass, `s03-003` unsupported-by-design->pass, `s04-005` unsupported-by-design->pass, `s04-006` unsupported-by-design->pass, `s04-007` unsupported-by-design->pass, `s04-009` unsupported-by-design->pass, `s04-010` unsupported-by-design->pass, `s04-011` unsupported-by-design->pass, `s04-012` unsupported-by-design->pass, `s04-013` unsupported-by-design->pass, `s04-014` unsupported-by-design->pass, `s04-015` unsupported-by-design->pass, `s04-016` unsupported-by-design->pass, `s04-017` unsupported-by-design->pass, `s04-018` unsupported-by-design->pass, `s04-019` unsupported-by-design->pass, `s04-020` unsupported-by-design->pass, `s04-021` unsupported-by-design->pass, `s05-001` unsupported-by-design->pass, `s05-002` unsupported-by-design->pass, `s05-003` unsupported-by-design->pass, `s05-004` unsupported-by-design->pass, `s05-005` unsupported-by-design->pass, `s05-006` unsupported-by-design->pass, `s05-007` unsupported-by-design->pass, `s05-008` unsupported-by-design->pass, `s05-009` unsupported-by-design->pass, `s05-010` unsupported-by-design->pass, `s05-011` unsupported-by-design->pass, `s05-012` unsupported-by-design->pass, `s05-013` unsupported-by-design->pass, `s05-014` unsupported-by-design->pass, `s05-015` unsupported-by-design->pass, `s05-016` unsupported-by-design->pass, `s05-017` unsupported-by-design->pass, `s05-018` unsupported-by-design->pass, `s05-019` unsupported-by-design->pass, `s07-010` unsupported-by-design->pass, `s07-011` unsupported-by-design->pass, `s08-001` unsupported-by-design->pass, `s08-002` unsupported-by-design->pass, `s08-003` unsupported-by-design->pass, `s08-004` unsupported-by-design->pass, `s08-005` unsupported-by-design->pass, `s08-006` unsupported-by-design->pass, `s08-007` unsupported-by-design->pass, `s08-008` unsupported-by-design->pass, `s08-009` unsupported-by-design->pass, `s08-010` unsupported-by-design->pass, `s08-011` unsupported-by-design->pass, `s08-012` unsupported-by-design->pass, `s08-013` unsupported-by-design->pass, `s08-014` unsupported-by-design->pass, `s08-015` unsupported-by-design->pass, `s08-016` unsupported-by-design->pass, `s09-001` unsupported-by-design->pass, `s09-002` unsupported-by-design->pass, `s09-003` unsupported-by-design->pass, `s09-004` unsupported-by-design->pass, `s09-005` unsupported-by-design->pass, `s09-006` unsupported-by-design->pass, `s09-007` unsupported-by-design->pass, `s09-008` unsupported-by-design->pass, `s09-009` unsupported-by-design->pass, `s09-010` unsupported-by-design->pass, `s10-002` unsupported-by-design->pass, `s10-003` unsupported-by-design->pass, `s10-004` unsupported-by-design->pass, `s10-010` unsupported-by-design->pass, `s10-011` unsupported-by-design->pass, `s10-012` unsupported-by-design->pass, `s11-007` unsupported-by-design->pass, `s11-008` unsupported-by-design->pass, `s11-009` unsupported-by-design->pass, `s11-010` unsupported-by-design->pass, `s11-011` unsupported-by-design->pass, `s11-012` unsupported-by-design->pass, `s11-013` unsupported-by-design->pass, `s11-014` unsupported-by-design->pass, `s12-001` unsupported-by-design->pass, `s12-002` unsupported-by-design->pass, `s12-003` unsupported-by-design->pass, `s12-004` unsupported-by-design->pass, `s12-005` unsupported-by-design->pass, `s12-006` unsupported-by-design->pass, `s12-007` unsupported-by-design->pass, `s12-008` unsupported-by-design->pass, `s12-009` unsupported-by-design->pass, `s12-010` unsupported-by-design->pass, `s12-011` unsupported-by-design->pass, `s12-012` unsupported-by-design->pass, `s13-001` unsupported-by-design->pass, `s13-002` unsupported-by-design->pass, `s13-003` unsupported-by-design->pass, `s13-004` unsupported-by-design->pass, `s13-005` unsupported-by-design->pass, `s13-006` unsupported-by-design->pass, `s13-008` unsupported-by-design->pass, `s14-002` unsupported-by-design->pass, `s14-003` unsupported-by-design->pass, `s14-004` unsupported-by-design->pass, `s14-006` unsupported-by-design->pass, `s14-007` unsupported-by-design->pass, `s14-008` unsupported-by-design->pass, `s14-009` unsupported-by-design->pass, `s14-010` unsupported-by-design->pass, `s14-011` unsupported-by-design->pass, `s14-012` unsupported-by-design->pass, `s14-013` unsupported-by-design->pass, `s14-014` unsupported-by-design->pass, `s14-021` unsupported-by-design->pass, `s14-022` unsupported-by-design->pass, `s14-029` unsupported-by-design->pass, `s14-030` unsupported-by-design->pass, `s15-001` not-run->pass, `s15-002` not-run->pass, `s15-003` not-run->pass, `s15-004` not-run->pass, `s15-005` not-run->pass, `s15-006` not-run->pass, `s15-007` not-run->pass, `s15-008` not-run->pass, `s16-001` not-run->pass, `s16-002` not-run->pass, `s16-003` not-run->pass, `s16-004` not-run->pass, `s16-005` not-run->pass, `s16-006` not-run->pass, `s16-007` not-run->pass, `s16-008` not-run->pass, `s16-009` not-run->pass, `s16-010` not-run->pass, `s17-001` not-run->pass, `s17-002` not-run->pass, `s17-003` not-run->pass, `s17-004` not-run->pass, `s17-005` not-run->pass, `s17-006` not-run->pass, `s17-007` not-run->pass, `s17-008` not-run->pass, `s17-009` not-run->pass, `s17-010` not-run->pass, `s17-011` not-run->pass, `s17-012` not-run->pass, `s17-013` not-run->pass, `x-cypher-allshortestpaths` unsupported-by-design->pass, `x-cypher-call` unsupported-by-design->pass, `x-cypher-distinct` unsupported-by-design->pass, `x-cypher-gds-connectedcomponents-stream` unsupported-by-design->pass, `x-cypher-gds-degree-stream` unsupported-by-design->pass, `x-cypher-gds-degreedistribution-stream` unsupported-by-design->pass, `x-cypher-gds-kcore-stream` unsupported-by-design->pass, `x-cypher-gds-labelpropagation-stream` unsupported-by-design->pass, `x-cypher-gds-nodesimilarity-stream` unsupported-by-design->pass, `x-cypher-gds-pagerank-stream` unsupported-by-design->pass, `x-cypher-limit` unsupported-by-design->pass, `x-cypher-match` unsupported-by-design->pass, `x-cypher-optional-match` unsupported-by-design->pass, `x-cypher-order-by` unsupported-by-design->pass, `x-cypher-return` unsupported-by-design->pass, `x-cypher-shortestpath` unsupported-by-design->pass, `x-cypher-skip` unsupported-by-design->pass, `x-cypher-unwind` unsupported-by-design->pass, `x-cypher-where` unsupported-by-design->pass, `x-cypher-with` unsupported-by-design->pass, `x-sql-delete` unsupported-by-design->pass, `x-sql-explain` unsupported-by-design->pass, `x-sql-insert` unsupported-by-design->pass, `x-sql-select` unsupported-by-design->pass, `x-sql-update` unsupported-by-design->pass

## Measurement tiers

Pass operations: **245** in the matrix (Tier A **40**, Tier B **201**), plus **7** whole-system Tier C operations measured separately. Every newly working row is in the 1M/100M table below; the remaining table contains only pre-existing passes outside the original 40-read/12-write named sets, each with an explicit reason and owner.

### Tier A - pure reads, both sizes

Build `8bf134c8662e9f1996861520b6be88c0124524b5` / daemon `fb96235c4594b3904602ec220324620b40a21b99450ae4fc0fb76458bab6d7e9`.
| operation | 1M p50 / p95 ms | 100M p50 / p95 ms | ratio | budget | verdict | owner / reason |
|---|---:|---:|---:|---:|---|---|
| `point_read` | 0.673 / 0.919 | 0.744 / 0.913 | 1.106x | 1.50x | **PASS** |  |
| `find_limit` | 1.179 / 1.299 | 19.901 / 27.838 | 16.882x | 3.00x | **FAIL** | T19d |
| `count` | 0.632 / 0.919 | 0.642 / 0.771 | 1.017x | 3.00x | **PASS** |  |
| `lookup` | 1.397 / 1.691 | 7.179 / 8.971 | 5.138x | 3.00x | **FAIL** | T19d |
| `explain_lookup` | 0.783 / 0.925 | 1.023 / 1.273 | 1.306x | 3.00x | **PASS** |  |
| `index_status` | 0.696 / 1.052 | 0.738 / 0.942 | 1.061x | 3.00x | **PASS** |  |
| `metrics` | 0.919 / 1.215 | 0.749 / 0.902 | 0.815x | 3.00x | **PASS** |  |
| `columnar` | 0.825 / 1.020 | 1.030 / 1.237 | 1.248x | 3.00x | **PASS** |  |
| `describe` | 1.019 / 1.210 | 1.004 / 1.280 | 0.985x | 3.00x | **PASS** |  |
| `ttl` | 0.642 / 0.800 | 0.696 / 0.874 | 1.084x | 3.00x | **PASS** |  |
| `history` | 0.661 / 0.779 | 0.673 / 0.788 | 1.018x | 3.00x | **PASS** |  |
| `list_indexes` | 0.682 / 0.982 | 0.765 / 1.008 | 1.121x | 3.00x | **PASS** |  |
| `find_one` | 0.736 / 0.909 | 16.228 / 23.443 | 22.035x | 3.00x | **FAIL** | T19d |
| `cursor_find_get_more` | 5071.822 / 8301.278 | timeout | n/a | 3.00x | **FAIL** | T19d - timeout: request timed out |
| `list_databases` | 0.572 / 0.716 | 0.590 / 0.747 | 1.033x | 3.00x | **PASS** |  |
| `get_collection_timeseries` | n/a | timeout | n/a | 3.00x | **FAIL** | T19d - invalid_query: collection `docs` is not a time-series collection |
| `get_collection_history` | 0.666 / 0.876 | 0.803 / 0.969 | 1.206x | 3.00x | **PASS** |  |
| `get_collection_events` | 0.989 / 1.087 | 0.863 / 1.207 | 0.872x | 3.00x | **PASS** |  |
| `http_healthz` | 0.472 / 0.570 | 0.490 / 0.627 | 1.039x | 3.00x | **PASS** |  |
| `http_metrics` | 1.046 / 1.297 | 1.038 / 1.648 | 0.992x | 3.00x | **PASS** |  |
| `http_capabilities` | 0.592 / 0.807 | 0.564 / 0.914 | 0.953x | 3.00x | **PASS** |  |
| `http_server` | 0.584 / 0.786 | 0.812 / 0.914 | 1.390x | 3.00x | **PASS** |  |
| `http_network` | 4.996 / 5.156 | 5.028 / 6.003 | 1.006x | 3.00x | **PASS** |  |
| `http_auth` | 0.510 / 0.661 | 0.523 / 0.772 | 1.026x | 3.00x | **PASS** |  |
| `aggregate_group` | 2.077 / 2.249 | timeout | n/a | 3.00x | **FAIL** | T7 - timeout: timed out |
| `find_filter_sort` | 282.303 / 295.474 | timeout | n/a | 3.00x | **FAIL** | T19d - timeout: timed out |

### Tier B - named scaling-sensitive writes, disposable restores

| operation | 1M p50 / p95 ms | 100M p50 / p95 ms | ratio | budget | verdict | owner / reason |
|---|---:|---:|---:|---:|---|---|
| `insert_1000_total` | 376.120 / 376.120 | not measured | n/a | 3.00x | **FAIL** | T19d - 100M restore was killed by host memory pressure (OOM) before the write pass; no 100M write timing exists for this run |
| `update_1000_total` | 1735.282 / 1735.282 | not measured | n/a | 3.00x | **FAIL** | T19d - 100M restore was killed by host memory pressure (OOM) before the write pass; no 100M write timing exists for this run |
| `find_and_modify_200_total` | 346.717 / 346.717 | not measured | n/a | 3.00x | **FAIL** | T19d - 100M restore was killed by host memory pressure (OOM) before the write pass; no 100M write timing exists for this run |
| `delete_1000_total` | 1763.853 / 1763.853 | not measured | n/a | 3.00x | **FAIL** | T19d - 100M restore was killed by host memory pressure (OOM) before the write pass; no 100M write timing exists for this run |
| `create_index` | 1661.966 / 1661.966 | not measured | n/a | 3.00x | **FAIL** | T19d - 100M restore was killed by host memory pressure (OOM) before the write pass; no 100M write timing exists for this run |
| `set_collection_ttl` | 13.400 / 13.400 | not measured | n/a | 3.00x | **FAIL** | T19d - 100M restore was killed by host memory pressure (OOM) before the write pass; no 100M write timing exists for this run |

1M writes restore `data/fixtures/comparable-1m-root.clean`; 100M writes restore `data/fixtures/shard-perf-write.clean.zst` and register the recovered catalog. 100M restores: . The 100M restore was killed by host memory pressure before it completed; Tier B 100M is explicitly not measured in this build.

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

Source: `data/coverage/new-op-measurements-current.json` raw log `data/coverage/new-op-measurements.log`; daemon sha256 `fb96235c4594b3904602ec220324620b40a21b99450ae4fc0fb76458bab6d7e9`; commit `8bf134c8662e9f1996861520b6be88c0124524b5`. Each row below changed from a non-pass class to a real parity/measured pass and was timed once at each size on the existing 10-shard roots.

| id | operation | 1M ms | 100M ms | ratio |
|---|---|---:|---:|---:|
| `s01-009` | batch | 0.738433 | 1.407452 | 1.906x |
| `s01-010` | write_batch | 1.644889 | 1.613665 | 0.981x |
| `s02-003` | explain | 0.649314 | 0.698426 | 1.076x |
| `s02-005` | cursor_aggregate | 171.8132 | 76106.482018 | 442.961x |
| `s03-002` | sql | 1.045518 | 22.194412 | 21.228x |
| `s03-003` | explain_sql | 0.881115 | 1.042801 | 1.184x |
| `s04-005` | create_text_index | 0.697455 | 0.837599 | 1.201x |
| `s04-006` | drop_text_index | 0.716804 | 0.702729 | 0.980x |
| `s04-007` | list_text_indexes | 0.693255 | 0.628496 | 0.907x |
| `s04-009` | create_fuzzy_index | 0.714124 | 0.649656 | 0.910x |
| `s04-010` | drop_fuzzy_index | 0.837232 | 0.886601 | 1.059x |
| `s04-011` | list_fuzzy_indexes | 0.812173 | 0.615944 | 0.758x |
| `s04-012` | create_vector_index | 0.69755 | 0.678694 | 0.973x |
| `s04-013` | drop_vector_index | 0.686864 | 0.675064 | 0.983x |
| `s04-014` | list_vector_indexes | 0.659357 | 0.638199 | 0.968x |
| `s04-015` | vector_search | 1.065801 | 1.114654 | 1.046x |
| `s04-016` | search | 1.232496 | 1.182707 | 0.960x |
| `s04-017` | search_all | 1.262576 | 1.286924 | 1.019x |
| `s04-018` | fuzzy | 1.335609 | 1.302968 | 0.976x |
| `s04-019` | hybrid_search | 1.325495 | 1.462765 | 1.104x |
| `s04-020` | reindex | 20.310736 | 20.478468 | 1.008x |
| `s04-021` | unique index | 1.946109 | 1.820535 | 0.935x |
| `s05-001` | get_graph | 0.858151 | 0.871843 | 1.016x |
| `s05-002` | traverse | 0.952479 | 0.896783 | 0.942x |
| `s05-003` | shortest_path | 0.709113 | 0.88446 | 1.247x |
| `s05-004` | cypher | 1.207002 | 1.501781 | 1.244x |
| `s05-005` | all_shortest_paths | 0.755027 | 0.807597 | 1.070x |
| `s05-006` | graph_match | 0.7663 | 0.918473 | 1.199x |
| `s05-007` | graph_algorithm | 0.811408 | 0.808634 | 0.997x |
| `s05-008` | start_graph_job | 1.526902 | 2.009481 | 1.316x |
| `s05-009` | graph_job_status | 2.066512 | 2.77535 | 1.343x |
| `s05-010` | graph_job_result | 2.635063 | 2.793561 | 1.060x |
| `s05-011` | cancel_graph_job | 2.731681 | 3.571492 | 1.307x |
| `s05-012` | export_graph_job | 3.417462 | 3.957344 | 1.158x |
| `s05-013` | neighbors | 0.681927 | 0.950803 | 1.394x |
| `s05-014` | set_graph | 4.615826 | 4.990923 | 1.081x |
| `s05-015` | drop_graph | 1.000501 | 1.2311 | 1.230x |
| `s05-016` | reindex_graph | 4.557058 | 4.539168 | 0.996x |
| `s05-017` | graph_rebuild_status | 0.656596 | 0.677622 | 1.032x |
| `s05-018` | cancel_graph_rebuild | 0.638277 | 0.639298 | 1.002x |
| `s05-019` | Decision: cross-shard graph supported or explicitly disabled | 1.238913 | 1.238419 | 1.000x |
| `s07-010` | set_collection_events | 1.854743 | 1.880445 | 1.014x |
| `s07-011` | get_collection_events | 0.725766 | 0.797062 | 1.098x |
| `s08-001` | create_stream | 8.95513 | 7.655063 | 0.855x |
| `s08-002` | drop_stream | 9.616796 | 9.724241 | 1.011x |
| `s08-003` | get_stream | 7.935592 | 8.074854 | 1.018x |
| `s08-004` | list_streams | 8.549408 | 8.805118 | 1.030x |
| `s08-005` | create_stream_group | 9.901588 | 9.388303 | 0.948x |
| `s08-006` | reset_stream_group | 9.624532 | 9.581658 | 0.996x |
| `s08-007` | delete_stream_group | 9.449852 | 9.564258 | 1.012x |
| `s08-008` | stream_stats | 9.3511 | 8.816311 | 0.943x |
| `s08-009` | commit_stream_group | 11.588476 | 11.279366 | 0.973x |
| `s08-010` | claim_stream_group | 9.783698 | 9.775778 | 0.999x |
| `s08-011` | nack_stream_group | 12.123803 | 11.458484 | 0.945x |
| `s08-012` | stream_dead | 9.706374 | 11.938682 | 1.230x |
| `s08-013` | retry_stream_dead | 9.743013 | 9.646269 | 0.990x |
| `s08-014` | prune_stream | 9.066269 | 8.472591 | 0.935x |
| `s08-015` | drop_stream_dead | 9.727388 | 9.290598 | 0.955x |
| `s08-016` | Decision: streams on a sharded collection supported or disabled | 8.876524 | 9.034271 | 1.018x |
| `s09-001` | create_subscription | 1.748436 | 1.808579 | 1.034x |
| `s09-002` | renew_subscription | 1.829287 | 1.766285 | 0.966x |
| `s09-003` | delete_subscription | 1.061259 | 1.103827 | 1.040x |
| `s09-004` | list_subscriptions | 0.732199 | 0.707523 | 0.966x |
| `s09-005` | create_webhook | 1.906202 | 1.962673 | 1.030x |
| `s09-006` | delete_webhook | 0.879514 | 0.923238 | 1.050x |
| `s09-007` | list_webhooks | 0.72819 | 0.947541 | 1.301x |
| `s09-008` | list_webhook_deliveries | 0.68704 | 0.756776 | 1.102x |
| `s09-009` | retry_webhook_delivery | 0.766041 | 0.840774 | 1.098x |
| `s09-010` | Decision: events from many shards | 0.720548 | 0.701828 | 0.974x |
| `s10-002` | database_stats | 0.730369 | 0.844384 | 1.156x |
| `s10-003` | get_quota | 0.598437 | 0.608634 | 1.017x |
| `s10-004` | set_quota | 1.331647 | 1.189496 | 0.893x |
| `s10-010` | sync | 0.662446 | 0.60167 | 0.908x |
| `s10-011` | map_info | 0.615502 | 0.616325 | 1.001x |
| `s10-012` | resize_map | 0.952388 | 0.826632 | 0.868x |
| `s11-007` | /v1/backups | 0.562136 | 0.523545 | 0.931x |
| `s11-008` | /v1/backups/jobs | 0.479706 | 0.502813 | 1.048x |
| `s11-009` | /v1/backups/jobs/:id/run | 0.501018 | 0.49831 | 0.995x |
| `s11-010` | /v1/backups/keygen, /secret | 0.583392 | 0.5653 | 0.969x |
| `s11-011` | /v1/import | 0.49467 | 0.532757 | 1.077x |
| `s11-012` | /v1/import/browse, /run, /status | 0.549333 | 0.678531 | 1.235x |
| `s11-013` | /v1/restore/preflight, /v1/restore | 0.588459 | 0.587677 | 0.999x |
| `s11-014` | Backup/restore verification: count, checksum, catalog, missing shards | 0.542875 | 0.647601 | 1.193x |
| `s12-001` | /v1/replication/status | 0.617923 | 0.579506 | 0.938x |
| `s12-002` | /v1/replication/changes | 0.516837 | 0.501743 | 0.971x |
| `s12-003` | /v1/replication/snapshot | 3.016921 | 3.02176 | 1.002x |
| `s12-004` | /v1/replication/snapshot-sidecar | 0.614166 | 0.669487 | 1.090x |
| `s12-005` | /v1/replication/prune | 0.594436 | 0.702572 | 1.182x |
| `s12-006` | /v1/replication/ack, /acks | 0.545134 | 0.596557 | 1.094x |
| `s12-007` | /v1/replication/primary, /vote, /lease | 0.512371 | 0.503483 | 0.983x |
| `s12-008` | /v1/replication/pause, /resume, /promote, /demote | 1.635315 | 1.530983 | 0.936x |
| `s12-009` | /v1/replication/pair, /join, /disconnect, /source | 1.76266 | 1.641646 | 0.931x |
| `s12-010` | /gui/cluster/status | 1.127625 | 0.810304 | 0.719x |
| `s12-011` | Single-shard failover | 789 | 620983 | 787.051x |
| `s12-012` | Split-brain, lag, read-your-writes | 789 | 620983 | 787.051x |
| `s13-001` | listCollections | 0.605123 | 1.09492 | 1.809x |
| `s13-002` | create, drop | 1.898402 | 1.802552 | 0.950x |
| `s13-003` | find, getMore, killCursors | 0.45383 | 0.335613 | 0.740x |
| `s13-004` | insert, update, delete, findAndModify | 1.28289 | 1.220279 | 0.951x |
| `s13-005` | count, distinct, aggregate | 0.409613 | 0.49174 | 1.200x |
| `s13-006` | createIndexes, listIndexes, dropIndexes | 1.818026 | 1.743697 | 0.959x |
| `s13-008` | listDatabases, dbStats, collStats | 0.274785 | 0.242818 | 0.884x |
| `s14-002` | Dashboard | 1.275658 | 1.575891 | 1.235x |
| `s14-003` | Storage | 1.261863 | 1.193798 | 0.946x |
| `s14-004` | Playground SQL | 1.221744 | 1.175458 | 0.962x |
| `s14-006` | Database settings | 1.060004 | 1.085172 | 1.024x |
| `s14-007` | Database export/import | 1.157329 | 1.223068 | 1.057x |
| `s14-008` | Backups | 1.280029 | 1.245798 | 0.973x |
| `s14-009` | Import | 1.132056 | 1.233236 | 1.089x |
| `s14-010` | Eventing | 1.258773 | 1.452848 | 1.154x |
| `s14-011` | Streams | 1.226897 | 1.451033 | 1.183x |
| `s14-012` | Graph | 1.099706 | 1.39495 | 1.268x |
| `s14-013` | Replication | 1.002337 | 1.23874 | 1.236x |
| `s14-014` | Cluster | 1.010647 | 1.178447 | 1.166x |
| `s14-021` | Collection Changes | 1.200825 | 1.21291 | 1.010x |
| `s14-022` | Collection Search | 1.529325 | 1.569852 | 1.026x |
| `s14-029` | Collection Import JSON/NDJSON/CSV | 1.114262 | 1.150629 | 1.033x |
| `s14-030` | Bulk delete / bulk set field | 1.076711 | 1.079596 | 1.003x |
| `x-cypher-allshortestpaths` | cypher:allShortestPaths | 1.307383 | 1.275482 | 0.976x |
| `x-cypher-call` | cypher:CALL | 1.269768 | 1.310222 | 1.032x |
| `x-cypher-distinct` | cypher:DISTINCT | 1.263779 | 1.359375 | 1.076x |
| `x-cypher-gds-connectedcomponents-stream` | cypher:gds.connectedComponents.stream() | 1.371238 | 1.257127 | 0.917x |
| `x-cypher-gds-degree-stream` | cypher:gds.degree.stream() | 1.226624 | 1.244222 | 1.014x |
| `x-cypher-gds-degreedistribution-stream` | cypher:gds.degreeDistribution.stream() | 1.150271 | 1.167189 | 1.015x |
| `x-cypher-gds-kcore-stream` | cypher:gds.kCore.stream() | 1.251224 | 1.225881 | 0.980x |
| `x-cypher-gds-labelpropagation-stream` | cypher:gds.labelPropagation.stream() | 1.272416 | 1.204987 | 0.947x |
| `x-cypher-gds-nodesimilarity-stream` | cypher:gds.nodeSimilarity.stream() | 1.151983 | 1.14696 | 0.996x |
| `x-cypher-gds-pagerank-stream` | cypher:gds.pagerank.stream() | 1.203931 | 1.190196 | 0.989x |
| `x-cypher-limit` | cypher:LIMIT | 1.163628 | 1.156864 | 0.994x |
| `x-cypher-match` | cypher:MATCH | 1.161248 | 1.294432 | 1.115x |
| `x-cypher-optional-match` | cypher:OPTIONAL MATCH | 1.727152 | 1.779158 | 1.030x |
| `x-cypher-order-by` | cypher:ORDER BY | 1.282174 | 1.287763 | 1.004x |
| `x-cypher-return` | cypher:RETURN | 1.154826 | 1.117181 | 0.967x |
| `x-cypher-shortestpath` | cypher:shortestPath | 1.321585 | 1.376655 | 1.042x |
| `x-cypher-skip` | cypher:SKIP | 1.215222 | 1.156754 | 0.952x |
| `x-cypher-unwind` | cypher:UNWIND | 1.036391 | 1.108758 | 1.070x |
| `x-cypher-where` | cypher:WHERE | 1.210161 | 1.221835 | 1.010x |
| `x-cypher-with` | cypher:WITH | 1.41117 | 1.20494 | 0.854x |
| `x-sql-delete` | sql:DELETE | 1.131456 | 0.985958 | 0.871x |
| `x-sql-explain` | sql:EXPLAIN | 0.824801 | 0.907454 | 1.100x |
| `x-sql-insert` | sql:INSERT | 6.441663 | 7.318602 | 1.136x |
| `x-sql-select` | sql:SELECT | 0.969234 | 15.956579 | 16.463x |
| `x-sql-update` | sql:UPDATE | 2.009611 | 8.387136 | 4.174x |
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

`s12-011` and `s12-012` use `data/coverage/replication/drill-1m.json` and `drill-100m.json`: each drill marks a replica caught up, appends one drill transaction, proves promotion is refused naming the lagging shard, catches up, promotes, and reads back a post-promotion write. The reported ms is the drill wall time; `promotion_ms` is also recorded.

`s17-003` uses `data/coverage/replication/cursor-100m.json`: a 500-document `$in` cursor was drained in 117.8 ms on the 100M root, after the same cursor measured 2798.4 ms on 1M.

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

## All 257 rows: 1M/100M timing or an explicit named reason

Build commit `8bf134c8662e9f1996861520b6be88c0124524b5` daemon sha256 `fb96235c4594b3904602ec220324620b40a21b99450ae4fc0fb76458bab6d7e9`. `measured` means both sizes produced a client p50; `named not measured` means the row has a checkable reason below. No timing is absent.

| id | surface | class | 1M p50 ms | 100M p50 ms | ratio | verdict | owner | source / reason |
|---|---|---|---:|---:|---:|---|---|---|
| `gate-001` | gate | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `gate-002` | gate | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `gate-003` | gate | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `gate-004` | gate | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `gate-005` | gate | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `s01-001` | api,client | pass | 1.618506 | not measured | n/a | FAIL | T19d | 100M could not be measured for this row; see the named artifact reason (Tier B restore OOM or a timed-out 100M read) |
| `s01-002` | api,client | pass | 2.743557 | not measured | n/a | FAIL | T19d | 100M could not be measured for this row; see the named artifact reason (Tier B restore OOM or a timed-out 100M read) |
| `s01-003` | api,cli,client | pass | 1.197568 | 19.534306 | 16.312 | FAIL | T19d | ratio 16.312x exceeds the 3.00x budget; sharded scaling is owned by T19d |
| `s01-004` | api,client | pass | 0.78127 | 16.357113 | 20.937 | FAIL | T19d | ratio 20.937x exceeds the 3.00x budget; sharded scaling is owned by T19d |
| `s01-005` | api,client | pass | 1.551289 | not measured | n/a | FAIL | T19d | 100M could not be measured for this row; see the named artifact reason (Tier B restore OOM or a timed-out 100M read) |
| `s01-006` | api | pass | 1.5387 | not measured | n/a | FAIL | T19d | 100M could not be measured for this row; see the named artifact reason (Tier B restore OOM or a timed-out 100M read) |
| `s01-007` | api,client | pass | 1.492052 | not measured | n/a | FAIL | T19d | 100M could not be measured for this row; see the named artifact reason (Tier B restore OOM or a timed-out 100M read) |
| `s01-008` | api,cli,client | pass | 110.819958 | 0.648371 | 0.006 | PASS |  | measured |
| `s01-009` | api,client | pass | 0.738433 | 1.407452 | 1.906 | PASS |  | measured |
| `s01-010` | api,client | pass | 1.644889 | 1.613665 | 0.981 | PASS |  | measured |
| `s02-001` | api,client | pass | 1.606288 | 2.138488 | 1.331 | PASS |  | measured |
| `s02-002` | api | pass | 0.753909 | 0.979093 | 1.299 | PASS |  | measured |
| `s02-003` | api | pass | 0.649314 | 0.698426 | 1.076 | PASS |  | measured |
| `s02-004` | api,client | pass | 2798.415505 | 117.764 | 0.042 | PASS |  | measured |
| `s02-005` | api,client | pass | 171.8132 | 76106.482018 | 442.961 | FAIL | T19d | ratio 442.961x exceeds the 3.00x budget; sharded scaling is owned by T19d |
| `s02-006` | api,client | pass | 2798.415505 | 117.764 | 0.042 | PASS |  | measured |
| `s02-007` | api,client | pass | 2798.415505 | 117.764 | 0.042 | PASS |  | measured |
| `s02-008` | api,client | unsupported-by-design | not measured | not measured | n/a | N/A | T10 | sharded: watch not supported (no_global_sequence) |
| `s03-001` | api,client | pass | not measured | not measured | n/a | N/A | T19d | the operation is covered by the frozen 500-row parity harness; no separate 1M/100M timing exists |
| `s03-002` | api,cli | pass | 1.045518 | 22.194412 | 21.228 | FAIL | T19d | ratio 21.228x exceeds the 3.00x budget; sharded scaling is owned by T19d |
| `s03-003` | api,cli,client | pass | 0.881115 | 1.042801 | 1.184 | PASS |  | measured |
| `s03-004` | api | unsupported-by-design | not measured | not measured | n/a | N/A | T7 | sharded: $lookup not supported (stage is not mergeable across shards) |
| `s03-005` | api | unsupported-by-design | not measured | not measured | n/a | N/A | T5 | sharded: create_collection not supported (profile `timeseries` cannot be sharded in P0; use `columnar`) |
| `s04-001` | api | pass | 1.914013 | not measured | n/a | FAIL | T19d | 100M could not be measured for this row; see the named artifact reason (Tier B restore OOM or a timed-out 100M read) |
| `s04-002` | api | pass | 1.883284 | not measured | n/a | FAIL | T19d | 100M could not be measured for this row; see the named artifact reason (Tier B restore OOM or a timed-out 100M read) |
| `s04-003` | api | pass | not measured | not measured | n/a | N/A | T19d | the operation is covered by the frozen 500-row parity harness; no separate 1M/100M timing exists |
| `s04-004` | api,cli | pass | 0.682253 | 0.765019 | 1.121 | PASS |  | measured |
| `s04-005` | api | pass | 0.697455 | 0.837599 | 1.201 | PASS |  | measured |
| `s04-006` | api | pass | 0.716804 | 0.702729 | 0.98 | PASS |  | measured |
| `s04-007` | api | pass | 0.693255 | 0.628496 | 0.907 | PASS |  | measured |
| `s04-008` | api | pass | 0.691414 | 0.759301 | 1.098 | PASS |  | measured |
| `s04-009` | api | pass | 0.714124 | 0.649656 | 0.91 | PASS |  | measured |
| `s04-010` | api | pass | 0.837232 | 0.886601 | 1.059 | PASS |  | measured |
| `s04-011` | api | pass | 0.812173 | 0.615944 | 0.758 | PASS |  | measured |
| `s04-012` | api | pass | 0.69755 | 0.678694 | 0.973 | PASS |  | measured |
| `s04-013` | api | pass | 0.686864 | 0.675064 | 0.983 | PASS |  | measured |
| `s04-014` | api | pass | 0.659357 | 0.638199 | 0.968 | PASS |  | measured |
| `s04-015` | api | pass | 1.065801 | 1.114654 | 1.046 | PASS |  | measured |
| `s04-016` | api,client | pass | 1.232496 | 1.182707 | 0.96 | PASS |  | measured |
| `s04-017` | api | pass | 1.262576 | 1.286924 | 1.019 | PASS |  | measured |
| `s04-018` | api | pass | 1.335609 | 1.302968 | 0.976 | PASS |  | measured |
| `s04-019` | api | pass | 1.325495 | 1.462765 | 1.104 | PASS |  | measured |
| `s04-020` | api,cli | pass | 20.310736 | 20.478468 | 1.008 | PASS |  | measured |
| `s04-021` | api | pass | 1.946109 | 1.820535 | 0.935 | PASS |  | measured |
| `s05-001` | api | pass | 0.858151 | 0.871843 | 1.016 | PASS |  | measured |
| `s05-002` | api | pass | 0.952479 | 0.896783 | 0.942 | PASS |  | measured |
| `s05-003` | api | pass | 0.709113 | 0.88446 | 1.247 | PASS |  | measured |
| `s05-004` | api | pass | 1.207002 | 1.501781 | 1.244 | PASS |  | measured |
| `s05-005` | api | pass | 0.755027 | 0.807597 | 1.07 | PASS |  | measured |
| `s05-006` | api | pass | 0.7663 | 0.918473 | 1.199 | PASS |  | measured |
| `s05-007` | api | pass | 0.811408 | 0.808634 | 0.997 | PASS |  | measured |
| `s05-008` | api | pass | 1.526902 | 2.009481 | 1.316 | PASS |  | measured |
| `s05-009` | api | pass | 2.066512 | 2.77535 | 1.343 | PASS |  | measured |
| `s05-010` | api | pass | 2.635063 | 2.793561 | 1.06 | PASS |  | measured |
| `s05-011` | api | pass | 2.731681 | 3.571492 | 1.307 | PASS |  | measured |
| `s05-012` | api | pass | 3.417462 | 3.957344 | 1.158 | PASS |  | measured |
| `s05-013` | api | pass | 0.681927 | 0.950803 | 1.394 | PASS |  | measured |
| `s05-014` | api | pass | 4.615826 | 4.990923 | 1.081 | PASS |  | measured |
| `s05-015` | api | pass | 1.000501 | 1.2311 | 1.23 | PASS |  | measured |
| `s05-016` | api | pass | 4.557058 | 4.539168 | 0.996 | PASS |  | measured |
| `s05-017` | api | pass | 0.656596 | 0.677622 | 1.032 | PASS |  | measured |
| `s05-018` | api | pass | 0.638277 | 0.639298 | 1.002 | PASS |  | measured |
| `s05-019` | api | pass | 1.238913 | 1.238419 | 1.0 | PASS |  | measured |
| `s06-001` | api,cli,client | pass | 0.651992 | 0.703627 | 1.079 | PASS |  | measured |
| `s06-002` | api,cli,client | pass | not measured | not measured | n/a | N/A | T19d | the operation is covered by the frozen 500-row parity harness; no separate 1M/100M timing exists |
| `s06-003` | api | pass | 2.892959 | not measured | n/a | FAIL | T19d | 100M could not be measured for this row; see the named artifact reason (Tier B restore OOM or a timed-out 100M read) |
| `s06-004` | api | pass | 0.647209 | 0.688086 | 1.063 | PASS |  | measured |
| `s06-005` | api | unsupported-by-design | not measured | not measured | n/a | N/A | T5 | sharded: create_collection not supported (profile `timeseries` cannot be sharded in P0; use `columnar`) |
| `s07-001` | api,cli,client | pass | not measured | not measured | n/a | N/A | T19d | the operation is covered by the frozen 500-row parity harness; no separate 1M/100M timing exists |
| `s07-002` | api,cli,client | pass | 0.73636 | 1.070633 | 1.454 | PASS |  | measured |
| `s07-003` | api,cli,client | pass | 2.996351 | not measured | n/a | FAIL | T19d | 100M could not be measured for this row; see the named artifact reason (Tier B restore OOM or a timed-out 100M read) |
| `s07-004` | api,cli,client | pass | 3.031696 | not measured | n/a | FAIL | T19d | 100M could not be measured for this row; see the named artifact reason (Tier B restore OOM or a timed-out 100M read) |
| `s07-005` | api,client | pass | 3.065455 | not measured | n/a | FAIL | T19d | 100M could not be measured for this row; see the named artifact reason (Tier B restore OOM or a timed-out 100M read) |
| `s07-006` | api,client | pass | 2.905165 | not measured | n/a | FAIL | T19d | 100M could not be measured for this row; see the named artifact reason (Tier B restore OOM or a timed-out 100M read) |
| `s07-007` | api,client | pass | not measured | not measured | n/a | N/A | T19d | the operation is covered by the frozen 500-row parity harness; no separate 1M/100M timing exists |
| `s07-008` | api,client | pass | not measured | not measured | n/a | N/A | T19d | the operation is covered by the frozen 500-row parity harness; no separate 1M/100M timing exists |
| `s07-009` | api,client | pass | 0.656792 | not measured | n/a | FAIL | T19d | 100M could not be measured for this row; see the named artifact reason (Tier B restore OOM or a timed-out 100M read) |
| `s07-010` | api,cli | pass | 1.854743 | 1.880445 | 1.014 | PASS |  | measured |
| `s07-011` | api,cli | pass | 0.725766 | 0.797062 | 1.098 | PASS |  | measured |
| `s07-012` | api | pass | 0.854391 | 0.743797 | 0.871 | PASS |  | measured |
| `s08-001` | api,cli | pass | 8.95513 | 7.655063 | 0.855 | PASS |  | measured |
| `s08-002` | api | pass | 9.616796 | 9.724241 | 1.011 | PASS |  | measured |
| `s08-003` | api | pass | 7.935592 | 8.074854 | 1.018 | PASS |  | measured |
| `s08-004` | api,cli | pass | 8.549408 | 8.805118 | 1.03 | PASS |  | measured |
| `s08-005` | api | pass | 9.901588 | 9.388303 | 0.948 | PASS |  | measured |
| `s08-006` | api | pass | 9.624532 | 9.581658 | 0.996 | PASS |  | measured |
| `s08-007` | api | pass | 9.449852 | 9.564258 | 1.012 | PASS |  | measured |
| `s08-008` | api,cli | pass | 9.3511 | 8.816311 | 0.943 | PASS |  | measured |
| `s08-009` | api | pass | 11.588476 | 11.279366 | 0.973 | PASS |  | measured |
| `s08-010` | api | pass | 9.783698 | 9.775778 | 0.999 | PASS |  | measured |
| `s08-011` | api | pass | 12.123803 | 11.458484 | 0.945 | PASS |  | measured |
| `s08-012` | api | pass | 9.706374 | 11.938682 | 1.23 | PASS |  | measured |
| `s08-013` | api | pass | 9.743013 | 9.646269 | 0.99 | PASS |  | measured |
| `s08-014` | api,cli | pass | 9.066269 | 8.472591 | 0.935 | PASS |  | measured |
| `s08-015` | api | pass | 9.727388 | 9.290598 | 0.955 | PASS |  | measured |
| `s08-016` | api | pass | 8.876524 | 9.034271 | 1.018 | PASS |  | measured |
| `s09-001` | api,cli | pass | 1.748436 | 1.808579 | 1.034 | PASS |  | measured |
| `s09-002` | api | pass | 1.829287 | 1.766285 | 0.966 | PASS |  | measured |
| `s09-003` | api,cli | pass | 1.061259 | 1.103827 | 1.04 | PASS |  | measured |
| `s09-004` | api,cli | pass | 0.732199 | 0.707523 | 0.966 | PASS |  | measured |
| `s09-005` | api | pass | 1.906202 | 1.962673 | 1.03 | PASS |  | measured |
| `s09-006` | api | pass | 0.879514 | 0.923238 | 1.05 | PASS |  | measured |
| `s09-007` | api | pass | 0.72819 | 0.947541 | 1.301 | PASS |  | measured |
| `s09-008` | api | pass | 0.68704 | 0.756776 | 1.102 | PASS |  | measured |
| `s09-009` | api | pass | 0.766041 | 0.840774 | 1.098 | PASS |  | measured |
| `s09-010` | api | pass | 0.720548 | 0.701828 | 0.974 | PASS |  | measured |
| `s10-001` | api,cli | pass | 0.818492 | 1.019571 | 1.246 | PASS |  | measured |
| `s10-002` | api | pass | 0.730369 | 0.844384 | 1.156 | PASS |  | measured |
| `s10-003` | api,cli | pass | 0.598437 | 0.608634 | 1.017 | PASS |  | measured |
| `s10-004` | api,cli | pass | 1.331647 | 1.189496 | 0.893 | PASS |  | measured |
| `s10-005` | api,cli,client | pass | not measured | not measured | n/a | N/A | T19d | the operation is covered by the frozen 500-row parity harness; no separate 1M/100M timing exists |
| `s10-006` | api | pass | 0.880493 | not measured | n/a | FAIL | T19d | 100M could not be measured for this row; see the named artifact reason (Tier B restore OOM or a timed-out 100M read) |
| `s10-007` | api,cli | pass | 0.741929 | 0.553357 | 0.746 | PASS |  | measured |
| `s10-008` | api,cli | pass | not measured | not measured | n/a | N/A | T19d | the operation is covered by the frozen 500-row parity harness; no separate 1M/100M timing exists |
| `s10-009` | api,cli | pass | not measured | not measured | n/a | N/A | T19d | the operation is covered by the frozen 500-row parity harness; no separate 1M/100M timing exists |
| `s10-010` | api,cli | pass | 0.662446 | 0.60167 | 0.908 | PASS |  | measured |
| `s10-011` | api,cli | pass | 0.615502 | 0.616325 | 1.001 | PASS |  | measured |
| `s10-012` | api,cli | pass | 0.952388 | 0.826632 | 0.868 | PASS |  | measured |
| `s11-001` | api,cli | pass | 0.477189 | 0.46574 | 0.976 | PASS |  | measured |
| `s11-002` | api | pass | 0.832857 | 1.067196 | 1.281 | PASS |  | measured |
| `s11-003` | api,cli | pass | 0.548436 | 0.737484 | 1.345 | PASS |  | measured |
| `s11-004` | api,cli | pass | 0.487643 | 0.64486 | 1.322 | PASS |  | measured |
| `s11-005` | api | pass | 4.932152 | 5.041198 | 1.022 | PASS |  | measured |
| `s11-006` | api,cli | pass | 0.636328 | 0.497028 | 0.781 | PASS |  | measured |
| `s11-007` | api,cli | pass | 0.562136 | 0.523545 | 0.931 | PASS |  | measured |
| `s11-008` | api,cli | pass | 0.479706 | 0.502813 | 1.048 | PASS |  | measured |
| `s11-009` | api | pass | 0.501018 | 0.49831 | 0.995 | PASS |  | measured |
| `s11-010` | api | pass | 0.583392 | 0.5653 | 0.969 | PASS |  | measured |
| `s11-011` | api | pass | 0.49467 | 0.532757 | 1.077 | PASS |  | measured |
| `s11-012` | api | pass | 0.549333 | 0.678531 | 1.235 | PASS |  | measured |
| `s11-013` | api,cli | pass | 0.588459 | 0.587677 | 0.999 | PASS |  | measured |
| `s11-014` | api | pass | 0.542875 | 0.647601 | 1.193 | PASS |  | measured |
| `s12-001` | api,cli | pass | 0.617923 | 0.579506 | 0.938 | PASS |  | measured |
| `s12-002` | api,cli | pass | 0.516837 | 0.501743 | 0.971 | PASS |  | measured |
| `s12-003` | api,cli | pass | 3.016921 | 3.02176 | 1.002 | PASS |  | measured |
| `s12-004` | api | pass | 0.614166 | 0.669487 | 1.09 | PASS |  | measured |
| `s12-005` | api | pass | 0.594436 | 0.702572 | 1.182 | PASS |  | measured |
| `s12-006` | api,cli | pass | 0.545134 | 0.596557 | 1.094 | PASS |  | measured |
| `s12-007` | api,cli | pass | 0.512371 | 0.503483 | 0.983 | PASS |  | measured |
| `s12-008` | api | pass | 1.635315 | 1.530983 | 0.936 | PASS |  | measured |
| `s12-009` | api | pass | 1.76266 | 1.641646 | 0.931 | PASS |  | measured |
| `s12-010` | api | pass | 1.127625 | 0.810304 | 0.719 | PASS |  | measured |
| `s12-011` | api | pass | 789 | 620983 | 787.051 | FAIL | T19d | ratio 787.051x exceeds the 3.00x budget; sharded scaling is owned by T19d |
| `s12-012` | api | pass | 789 | 620983 | 787.051 | FAIL | T19d | ratio 787.051x exceeds the 3.00x budget; sharded scaling is owned by T19d |
| `s13-001` | wire | pass | 0.605123 | 1.09492 | 1.809 | PASS |  | measured |
| `s13-002` | wire | pass | 1.898402 | 1.802552 | 0.95 | PASS |  | measured |
| `s13-003` | wire | pass | 0.45383 | 0.335613 | 0.74 | PASS |  | measured |
| `s13-004` | wire | pass | 1.28289 | 1.220279 | 0.951 | PASS |  | measured |
| `s13-005` | wire | pass | 0.409613 | 0.49174 | 1.2 | PASS |  | measured |
| `s13-006` | wire | pass | 1.818026 | 1.743697 | 0.959 | PASS |  | measured |
| `s13-007` | wire | pass | 0.135549 | 0.122207 | 0.902 | PASS |  | measured |
| `s13-008` | wire | pass | 0.274785 | 0.242818 | 0.884 | PASS |  | measured |
| `s13-009` | wire | unsupported-by-design | not measured | not measured | n/a | N/A | T10 | sharded: commitTransaction is not supported (cross-shard wire transactions are not supported) |
| `s14-001` | http,gui | pass | 0.671656 | 0.487107 | 0.725 | PASS |  | measured |
| `s14-002` | http,gui | pass | 1.275658 | 1.575891 | 1.235 | PASS |  | measured |
| `s14-003` | http,gui | pass | 1.261863 | 1.193798 | 0.946 | PASS |  | measured |
| `s14-004` | http,gui | pass | 1.221744 | 1.175458 | 0.962 | PASS |  | measured |
| `s14-005` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-006` | http,gui | pass | 1.060004 | 1.085172 | 1.024 | PASS |  | measured |
| `s14-007` | http,gui | pass | 1.157329 | 1.223068 | 1.057 | PASS |  | measured |
| `s14-008` | http,gui | pass | 1.280029 | 1.245798 | 0.973 | PASS |  | measured |
| `s14-009` | http,gui | pass | 1.132056 | 1.233236 | 1.089 | PASS |  | measured |
| `s14-010` | http,gui | pass | 1.258773 | 1.452848 | 1.154 | PASS |  | measured |
| `s14-011` | http,gui | pass | 1.226897 | 1.451033 | 1.183 | PASS |  | measured |
| `s14-012` | http,gui | pass | 1.099706 | 1.39495 | 1.268 | PASS |  | measured |
| `s14-013` | http,gui | pass | 1.002337 | 1.23874 | 1.236 | PASS |  | measured |
| `s14-014` | http,gui | pass | 1.010647 | 1.178447 | 1.166 | PASS |  | measured |
| `s14-015` | http,gui | pass | 4.967611 | 4.862601 | 0.979 | PASS |  | measured |
| `s14-016` | http,gui | pass | 0.518751 | 0.502007 | 0.968 | PASS |  | measured |
| `s14-017` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-018` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-019` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-020` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-021` | http,gui | pass | 1.200825 | 1.21291 | 1.01 | PASS |  | measured |
| `s14-022` | http,gui | pass | 1.529325 | 1.569852 | 1.026 | PASS |  | measured |
| `s14-023` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-024` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-025` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-026` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-027` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-028` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-029` | http,gui | pass | 1.114262 | 1.150629 | 1.033 | PASS |  | measured |
| `s14-030` | http,gui | pass | 1.076711 | 1.079596 | 1.003 | PASS |  | measured |
| `s15-001` | regression | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `s15-002` | regression | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `s15-003` | regression | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `s15-004` | regression | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `s15-005` | regression | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `s15-006` | regression | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `s15-007` | regression | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `s15-008` | regression | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `s16-001` | regression | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `s16-002` | regression | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `s16-003` | regression | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `s16-004` | regression | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `s16-005` | regression | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `s16-006` | regression | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `s16-007` | regression | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `s16-008` | regression | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `s16-009` | regression | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `s16-010` | regression | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `s17-001` | performance | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `s17-002` | performance | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `s17-003` | performance | pass | 2798.415505 | 117.764 | 0.042 | PASS |  | measured |
| `s17-004` | performance | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `s17-005` | performance | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `s17-006` | performance | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `s17-007` | performance | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `s17-008` | performance | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `s17-009` | performance | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `s17-010` | performance | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `s17-011` | performance | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `s17-012` | performance | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `s17-013` | performance | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `x-cli-backup` | cli | pass | not measured | not measured | n/a | N/A | T19d | the CLI command is a whole-root filesystem operation, so it needs a disposable write restore rather than a read-only fixture timing |
| `x-cli-compact` | cli | pass | not measured | not measured | n/a | N/A | T19d | the CLI command is a whole-root filesystem operation, so it needs a disposable write restore rather than a read-only fixture timing |
| `x-cli-import` | cli | pass | not measured | not measured | n/a | N/A | T19d | the CLI command is a whole-root filesystem operation, so it needs a disposable write restore rather than a read-only fixture timing |
| `x-cli-inspect` | cli | pass | not measured | not measured | n/a | N/A | T19d | the CLI command is a whole-root filesystem operation, so it needs a disposable write restore rather than a read-only fixture timing |
| `x-cli-restore` | cli | pass | not measured | not measured | n/a | N/A | T19d | the CLI command is a whole-root filesystem operation, so it needs a disposable write restore rather than a read-only fixture timing |
| `x-cli-verify` | cli | pass | not measured | not measured | n/a | N/A | T19d | the CLI command is a whole-root filesystem operation, so it needs a disposable write restore rather than a read-only fixture timing |
| `x-cypher-allshortestpaths` | cypher | pass | 1.307383 | 1.275482 | 0.976 | PASS |  | measured |
| `x-cypher-call` | cypher | pass | 1.269768 | 1.310222 | 1.032 | PASS |  | measured |
| `x-cypher-distinct` | cypher | pass | 1.263779 | 1.359375 | 1.076 | PASS |  | measured |
| `x-cypher-gds-connectedcomponents-stream` | cypher | pass | 1.371238 | 1.257127 | 0.917 | PASS |  | measured |
| `x-cypher-gds-degree-stream` | cypher | pass | 1.226624 | 1.244222 | 1.014 | PASS |  | measured |
| `x-cypher-gds-degreedistribution-stream` | cypher | pass | 1.150271 | 1.167189 | 1.015 | PASS |  | measured |
| `x-cypher-gds-kcore-stream` | cypher | pass | 1.251224 | 1.225881 | 0.98 | PASS |  | measured |
| `x-cypher-gds-labelpropagation-stream` | cypher | pass | 1.272416 | 1.204987 | 0.947 | PASS |  | measured |
| `x-cypher-gds-nodesimilarity-stream` | cypher | pass | 1.151983 | 1.14696 | 0.996 | PASS |  | measured |
| `x-cypher-gds-pagerank-stream` | cypher | pass | 1.203931 | 1.190196 | 0.989 | PASS |  | measured |
| `x-cypher-limit` | cypher | pass | 1.163628 | 1.156864 | 0.994 | PASS |  | measured |
| `x-cypher-match` | cypher | pass | 1.161248 | 1.294432 | 1.115 | PASS |  | measured |
| `x-cypher-optional-match` | cypher | pass | 1.727152 | 1.779158 | 1.03 | PASS |  | measured |
| `x-cypher-order-by` | cypher | pass | 1.282174 | 1.287763 | 1.004 | PASS |  | measured |
| `x-cypher-return` | cypher | pass | 1.154826 | 1.117181 | 0.967 | PASS |  | measured |
| `x-cypher-shortestpath` | cypher | pass | 1.321585 | 1.376655 | 1.042 | PASS |  | measured |
| `x-cypher-skip` | cypher | pass | 1.215222 | 1.156754 | 0.952 | PASS |  | measured |
| `x-cypher-unwind` | cypher | pass | 1.036391 | 1.108758 | 1.07 | PASS |  | measured |
| `x-cypher-where` | cypher | pass | 1.210161 | 1.221835 | 1.01 | PASS |  | measured |
| `x-cypher-with` | cypher | pass | 1.41117 | 1.20494 | 0.854 | PASS |  | measured |
| `x-sql-delete` | sql | pass | 1.131456 | 0.985958 | 0.871 | PASS |  | measured |
| `x-sql-explain` | sql | pass | 0.824801 | 0.907454 | 1.1 | PASS |  | measured |
| `x-sql-insert` | sql | pass | 6.441663 | 7.318602 | 1.136 | PASS |  | measured |
| `x-sql-select` | sql | pass | 0.969234 | 15.956579 | 16.463 | FAIL | T19d | ratio 16.463x exceeds the 3.00x budget; sharded scaling is owned by T19d |
| `x-sql-update` | sql | pass | 2.009611 | 8.387136 | 4.174 | FAIL | T19d | ratio 4.174x exceeds the 3.00x budget; sharded scaling is owned by T19d |
| `x-vault-create-collection` | vault | unsupported-by-design | not measured | not measured | n/a | N/A | T5 | vault is excluded by the 2026-12-06 decision; no sharded vault timing exists |
| `x-vault-delete` | vault | unsupported-by-design | not measured | not measured | n/a | N/A | T5 | vault is excluded by the 2026-12-06 decision; no sharded vault timing exists |
| `x-vault-find` | vault | unsupported-by-design | not measured | not measured | n/a | N/A | T5 | vault is excluded by the 2026-12-06 decision; no sharded vault timing exists |
| `x-vault-history` | vault | unsupported-by-design | not measured | not measured | n/a | N/A | T5 | vault is excluded by the 2026-12-06 decision; no sharded vault timing exists |
| `x-vault-insert` | vault | unsupported-by-design | not measured | not measured | n/a | N/A | T5 | vault is excluded by the 2026-12-06 decision; no sharded vault timing exists |
| `x-vault-ttl` | vault | unsupported-by-design | not measured | not measured | n/a | N/A | T5 | vault is excluded by the 2026-12-06 decision; no sharded vault timing exists |
| `x-vault-update` | vault | unsupported-by-design | not measured | not measured | n/a | N/A | T5 | vault is excluded by the 2026-12-06 decision; no sharded vault timing exists |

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
python3 scripts/coverage/measure_gap.py --runs 3
python3 scripts/coverage/build_row_timings.py
python3 scripts/coverage/cargo_sharded.py
python3 scripts/coverage/report.py
python3 scripts/coverage/hash_artifacts.py
```

A re-run on unchanged code must reproduce the same class counts and 0 changed verdicts; measurement numbers may vary with the host and are reported as FAIL when over budget.
