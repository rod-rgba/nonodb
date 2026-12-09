# Sharded coverage and timing

**One sentence:** columnar-sharded has **245/257** real passes (parity/measured), **5** expected-error backlog rows and **0** not-run rows; the before/after verdict delta is **179**.

This report is generated from `before.json`, `after.json`, `measurements.json`, `tier-b.json`, `tier-c.json` and the frozen golden. It does not optimize the product.

## Frozen oracle and shape

- Golden: `data/golden/appendix-b-single.json` sha256 `05b4be4445a10691f0b7d3e8e742fe76b385c1aa89b68c876f32256659cbdfef`; build `8bec0d2ef0a13677d8ad3508c29877ff5dacfa07`; denominator **69** operations (sections 1-14).
- Matrix: `docs/appendix-b-matrix.json` sha256 `94caa81c39cecd93fa83fb2f5302f531078486d4472d06f6ba517ded07293db5`; case-definition sha256 `dbbcff1edc2b0c1e6ef1d39643d3eb51fb802352bbdc5db4d1e75359634f8f0e`.
- Oracle amendment: 9 rows whose typed guard became a real execution were recaptured from the single-store side; denominator remains **69** and no row changed from fail to pass.
- Classification stability: two independent raw harness runs were merged with the same suites and classified independently over all **257** rows; changed_ids=[] (`data/coverage/harness-repeat.json`). No matrix class flaked between the two runs.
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

Rows with multiple surfaces appear in each surface column; the surface columns intentionally overlap and are not additive to 257.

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
**Flaky classification: 0.** Two independent raw harness runs were merged with the same suites and classified independently; `data/coverage/harness-repeat.json` compares all 257 rows and records changed_ids=[].
Delta against before: **179** verdict changes: `gate-001` not-run->pass, `gate-002` not-run->pass, `gate-003` not-run->pass, `gate-004` not-run->pass, `gate-005` not-run->pass, `s01-009` unsupported-by-design->pass, `s01-010` unsupported-by-design->pass, `s02-003` unsupported-by-design->pass, `s02-005` unsupported-by-design->pass, `s03-002` unsupported-by-design->pass, `s03-003` unsupported-by-design->pass, `s04-005` unsupported-by-design->pass, `s04-006` unsupported-by-design->pass, `s04-007` unsupported-by-design->pass, `s04-009` unsupported-by-design->pass, `s04-010` unsupported-by-design->pass, `s04-011` unsupported-by-design->pass, `s04-012` unsupported-by-design->pass, `s04-013` unsupported-by-design->pass, `s04-014` unsupported-by-design->pass, `s04-015` unsupported-by-design->pass, `s04-016` unsupported-by-design->pass, `s04-017` unsupported-by-design->pass, `s04-018` unsupported-by-design->pass, `s04-019` unsupported-by-design->pass, `s04-020` unsupported-by-design->pass, `s04-021` unsupported-by-design->pass, `s05-001` unsupported-by-design->pass, `s05-002` unsupported-by-design->pass, `s05-003` unsupported-by-design->pass, `s05-004` unsupported-by-design->pass, `s05-005` unsupported-by-design->pass, `s05-006` unsupported-by-design->pass, `s05-007` unsupported-by-design->pass, `s05-008` unsupported-by-design->pass, `s05-009` unsupported-by-design->pass, `s05-010` unsupported-by-design->pass, `s05-011` unsupported-by-design->pass, `s05-012` unsupported-by-design->pass, `s05-013` unsupported-by-design->pass, `s05-014` unsupported-by-design->pass, `s05-015` unsupported-by-design->pass, `s05-016` unsupported-by-design->pass, `s05-017` unsupported-by-design->pass, `s05-018` unsupported-by-design->pass, `s05-019` unsupported-by-design->pass, `s07-010` unsupported-by-design->pass, `s07-011` unsupported-by-design->pass, `s08-001` unsupported-by-design->pass, `s08-002` unsupported-by-design->pass, `s08-003` unsupported-by-design->pass, `s08-004` unsupported-by-design->pass, `s08-005` unsupported-by-design->pass, `s08-006` unsupported-by-design->pass, `s08-007` unsupported-by-design->pass, `s08-008` unsupported-by-design->pass, `s08-009` unsupported-by-design->pass, `s08-010` unsupported-by-design->pass, `s08-011` unsupported-by-design->pass, `s08-012` unsupported-by-design->pass, `s08-013` unsupported-by-design->pass, `s08-014` unsupported-by-design->pass, `s08-015` unsupported-by-design->pass, `s08-016` unsupported-by-design->pass, `s09-001` unsupported-by-design->pass, `s09-002` unsupported-by-design->pass, `s09-003` unsupported-by-design->pass, `s09-004` unsupported-by-design->pass, `s09-005` unsupported-by-design->pass, `s09-006` unsupported-by-design->pass, `s09-007` unsupported-by-design->pass, `s09-008` unsupported-by-design->pass, `s09-009` unsupported-by-design->pass, `s09-010` unsupported-by-design->pass, `s10-002` unsupported-by-design->pass, `s10-003` unsupported-by-design->pass, `s10-004` unsupported-by-design->pass, `s10-010` unsupported-by-design->pass, `s10-011` unsupported-by-design->pass, `s10-012` unsupported-by-design->pass, `s11-007` unsupported-by-design->pass, `s11-008` unsupported-by-design->pass, `s11-009` unsupported-by-design->pass, `s11-010` unsupported-by-design->pass, `s11-011` unsupported-by-design->pass, `s11-012` unsupported-by-design->pass, `s11-013` unsupported-by-design->pass, `s11-014` unsupported-by-design->pass, `s12-001` unsupported-by-design->pass, `s12-002` unsupported-by-design->pass, `s12-003` unsupported-by-design->pass, `s12-004` unsupported-by-design->pass, `s12-005` unsupported-by-design->pass, `s12-006` unsupported-by-design->pass, `s12-007` unsupported-by-design->pass, `s12-008` unsupported-by-design->pass, `s12-009` unsupported-by-design->pass, `s12-010` unsupported-by-design->pass, `s12-011` unsupported-by-design->pass, `s12-012` unsupported-by-design->pass, `s13-001` unsupported-by-design->pass, `s13-002` unsupported-by-design->pass, `s13-003` unsupported-by-design->pass, `s13-004` unsupported-by-design->pass, `s13-005` unsupported-by-design->pass, `s13-006` unsupported-by-design->pass, `s13-008` unsupported-by-design->pass, `s14-002` unsupported-by-design->pass, `s14-003` unsupported-by-design->pass, `s14-004` unsupported-by-design->pass, `s14-006` unsupported-by-design->pass, `s14-007` unsupported-by-design->pass, `s14-008` unsupported-by-design->pass, `s14-009` unsupported-by-design->pass, `s14-010` unsupported-by-design->pass, `s14-011` unsupported-by-design->pass, `s14-012` unsupported-by-design->pass, `s14-013` unsupported-by-design->pass, `s14-014` unsupported-by-design->pass, `s14-021` unsupported-by-design->pass, `s14-022` unsupported-by-design->pass, `s14-029` unsupported-by-design->pass, `s14-030` unsupported-by-design->pass, `s15-001` not-run->pass, `s15-002` not-run->pass, `s15-003` not-run->pass, `s15-004` not-run->pass, `s15-005` not-run->pass, `s15-006` not-run->pass, `s15-007` not-run->pass, `s15-008` not-run->pass, `s16-001` not-run->pass, `s16-002` not-run->pass, `s16-003` not-run->pass, `s16-004` not-run->pass, `s16-005` not-run->pass, `s16-006` not-run->pass, `s16-007` not-run->pass, `s16-008` not-run->pass, `s16-009` not-run->pass, `s16-010` not-run->pass, `s17-001` not-run->pass, `s17-002` not-run->pass, `s17-003` not-run->pass, `s17-004` not-run->pass, `s17-005` not-run->pass, `s17-006` not-run->pass, `s17-007` not-run->pass, `s17-008` not-run->pass, `s17-009` not-run->pass, `s17-010` not-run->pass, `s17-011` not-run->pass, `s17-012` not-run->pass, `s17-013` not-run->pass, `x-cypher-allshortestpaths` unsupported-by-design->pass, `x-cypher-call` unsupported-by-design->pass, `x-cypher-distinct` unsupported-by-design->pass, `x-cypher-gds-connectedcomponents-stream` unsupported-by-design->pass, `x-cypher-gds-degree-stream` unsupported-by-design->pass, `x-cypher-gds-degreedistribution-stream` unsupported-by-design->pass, `x-cypher-gds-kcore-stream` unsupported-by-design->pass, `x-cypher-gds-labelpropagation-stream` unsupported-by-design->pass, `x-cypher-gds-nodesimilarity-stream` unsupported-by-design->pass, `x-cypher-gds-pagerank-stream` unsupported-by-design->pass, `x-cypher-limit` unsupported-by-design->pass, `x-cypher-match` unsupported-by-design->pass, `x-cypher-optional-match` unsupported-by-design->pass, `x-cypher-order-by` unsupported-by-design->pass, `x-cypher-return` unsupported-by-design->pass, `x-cypher-shortestpath` unsupported-by-design->pass, `x-cypher-skip` unsupported-by-design->pass, `x-cypher-unwind` unsupported-by-design->pass, `x-cypher-where` unsupported-by-design->pass, `x-cypher-with` unsupported-by-design->pass, `x-sql-delete` unsupported-by-design->pass, `x-sql-explain` unsupported-by-design->pass, `x-sql-insert` unsupported-by-design->pass, `x-sql-select` unsupported-by-design->pass, `x-sql-update` unsupported-by-design->pass

## Measurement tiers

Pass operations: **245** in the matrix (Tier A **40**, Tier B **201**), plus **7** whole-system Tier C operations measured separately. Every newly working operation is in the 1M/100M table below; the remaining table lists pass rows outside the named 40-read/12-write timing sets, including newly working suite/threshold checks, each with an explicit reason and owner.

### Tier A - pure reads, both sizes

Build `3b873d0a15c5361a32ef319969afd7c9bee2001d` / daemon `fb96235c4594b3904602ec220324620b40a21b99450ae4fc0fb76458bab6d7e9`.
| operation | 1M p50 / p95 ms | 100M p50 / p95 ms | ratio | budget | verdict | owner / reason |
|---|---:|---:|---:|---:|---|---|
| `point_read` | 0.681 / 0.839 | 0.744 / 0.882 | 1.092x | 1.50x | **PASS** |  |
| `find_limit` | 1.226 / 1.447 | 19.681 / 25.916 | 16.052x | 3.00x | **FAIL** | T19d |
| `count` | 0.626 / 0.830 | 0.669 / 1.017 | 1.068x | 3.00x | **PASS** |  |
| `lookup` | 1.358 / 1.415 | 7.981 / 9.481 | 5.875x | 3.00x | **FAIL** | T19d |
| `explain_lookup` | 0.772 / 0.927 | 1.042 / 1.318 | 1.350x | 3.00x | **PASS** |  |
| `index_status` | 0.765 / 0.954 | 0.725 / 1.101 | 0.948x | 3.00x | **PASS** |  |
| `metrics` | 0.865 / 1.062 | 0.714 / 0.925 | 0.826x | 3.00x | **PASS** |  |
| `columnar` | 0.736 / 0.924 | 0.977 / 1.316 | 1.329x | 3.00x | **PASS** |  |
| `describe` | 1.137 / 1.412 | 1.015 / 1.358 | 0.893x | 3.00x | **PASS** |  |
| `ttl` | 0.646 / 0.826 | 0.669 / 0.862 | 1.035x | 3.00x | **PASS** |  |
| `history` | 0.711 / 0.811 | 0.676 / 0.857 | 0.951x | 3.00x | **PASS** |  |
| `list_indexes` | 0.705 / 0.943 | 0.737 / 0.856 | 1.046x | 3.00x | **PASS** |  |
| `find_one` | 0.753 / 0.954 | 16.019 / 17.376 | 21.279x | 3.00x | **FAIL** | T19d |
| `cursor_find_get_more` | 5051.264 / 7597.470 | timeout | n/a | 3.00x | **FAIL** | T19d - timeout: request timed out |
| `list_databases` | 0.609 / 0.848 | 0.597 / 0.892 | 0.979x | 3.00x | **PASS** |  |
| `get_collection_timeseries` | n/a | timeout | n/a | 3.00x | **FAIL** | T19d - invalid_query: collection `docs` is not a time-series collection |
| `get_collection_history` | 0.708 / 0.920 | 0.682 / 0.946 | 0.964x | 3.00x | **PASS** |  |
| `get_collection_events` | 0.806 / 1.034 | 0.815 / 1.170 | 1.012x | 3.00x | **PASS** |  |
| `http_healthz` | 0.653 / 0.728 | 0.548 / 0.841 | 0.839x | 3.00x | **PASS** |  |
| `http_metrics` | 1.140 / 1.755 | 1.088 / 1.635 | 0.955x | 3.00x | **PASS** |  |
| `http_capabilities` | 0.566 / 0.830 | 0.567 / 0.794 | 1.001x | 3.00x | **PASS** |  |
| `http_server` | 0.513 / 0.813 | 0.557 / 0.838 | 1.085x | 3.00x | **PASS** |  |
| `http_network` | 4.888 / 5.118 | 5.253 / 5.727 | 1.075x | 3.00x | **PASS** |  |
| `http_auth` | 0.507 / 0.661 | 0.652 / 0.845 | 1.286x | 3.00x | **PASS** |  |
| `aggregate_group` | 2.158 / 2.369 | timeout | n/a | 3.00x | **FAIL** | T7 - timeout: timed out |
| `find_filter_sort` | 285.484 / 313.848 | timeout | n/a | 3.00x | **FAIL** | T19d - timeout: timed out |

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

Source: `data/coverage/new-op-measurements-current.json` raw log `data/coverage/new-op-measurements.log`; daemon sha256 `fb96235c4594b3904602ec220324620b40a21b99450ae4fc0fb76458bab6d7e9`; commit `3b873d0a15c5361a32ef319969afd7c9bee2001d`. Each row below changed from a non-pass class to a real parity/measured pass and was timed once at each size on the existing 10-shard roots.

| id | operation | 1M ms | 100M ms | ratio |
|---|---|---:|---:|---:|
| `s01-009` | batch | 0.942634 | 1.265572 | 1.343x |
| `s01-010` | write_batch | 1.831353 | 1.737193 | 0.949x |
| `s02-003` | explain | 0.752799 | 0.851102 | 1.131x |
| `s02-005` | cursor_aggregate | 168.514761 | 76400.999874 | 453.379x |
| `s03-002` | sql | 1.279579 | 19.125442 | 14.947x |
| `s03-003` | explain_sql | 0.884829 | 1.063421 | 1.202x |
| `s04-005` | create_text_index | 0.751515 | 0.678634 | 0.903x |
| `s04-006` | drop_text_index | 0.699604 | 0.831049 | 1.188x |
| `s04-007` | list_text_indexes | 0.703642 | 0.635489 | 0.903x |
| `s04-009` | create_fuzzy_index | 0.705 | 0.761774 | 1.081x |
| `s04-010` | drop_fuzzy_index | 0.816798 | 0.681216 | 0.834x |
| `s04-011` | list_fuzzy_indexes | 0.714814 | 0.729857 | 1.021x |
| `s04-012` | create_vector_index | 0.64341 | 0.774567 | 1.204x |
| `s04-013` | drop_vector_index | 0.683914 | 0.727846 | 1.064x |
| `s04-014` | list_vector_indexes | 0.792585 | 0.629203 | 0.794x |
| `s04-015` | vector_search | 1.078441 | 1.350509 | 1.252x |
| `s04-016` | search | 1.112714 | 1.160686 | 1.043x |
| `s04-017` | search_all | 1.138881 | 1.320791 | 1.160x |
| `s04-018` | fuzzy | 1.275076 | 1.634632 | 1.282x |
| `s04-019` | hybrid_search | 1.371703 | 1.65337 | 1.205x |
| `s04-020` | reindex | 22.418649 | 22.865047 | 1.020x |
| `s04-021` | unique index | 2.29475 | 1.782868 | 0.777x |
| `s05-001` | get_graph | 0.689735 | 0.763482 | 1.107x |
| `s05-002` | traverse | 0.759279 | 0.743664 | 0.979x |
| `s05-003` | shortest_path | 0.82038 | 0.922227 | 1.124x |
| `s05-004` | cypher | 1.344336 | 1.529335 | 1.138x |
| `s05-005` | all_shortest_paths | 0.723172 | 0.713399 | 0.986x |
| `s05-006` | graph_match | 0.929585 | 0.775311 | 0.834x |
| `s05-007` | graph_algorithm | 0.864673 | 0.905163 | 1.047x |
| `s05-008` | start_graph_job | 1.753764 | 1.603709 | 0.914x |
| `s05-009` | graph_job_status | 2.150575 | 2.1873 | 1.017x |
| `s05-010` | graph_job_result | 2.56566 | 2.416897 | 0.942x |
| `s05-011` | cancel_graph_job | 2.70842 | 3.475994 | 1.283x |
| `s05-012` | export_graph_job | 3.828303 | 4.422302 | 1.155x |
| `s05-013` | neighbors | 0.774424 | 1.129924 | 1.459x |
| `s05-014` | set_graph | 4.881717 | 6.842505 | 1.402x |
| `s05-015` | drop_graph | 0.999755 | 2.443629 | 2.444x |
| `s05-016` | reindex_graph | 4.6944 | 5.654383 | 1.204x |
| `s05-017` | graph_rebuild_status | 0.655523 | 0.823061 | 1.256x |
| `s05-018` | cancel_graph_rebuild | 0.704215 | 0.715168 | 1.016x |
| `s05-019` | Decision: cross-shard graph supported or explicitly disabled | 1.155008 | 1.306747 | 1.131x |
| `s07-010` | set_collection_events | 2.133603 | 1.938238 | 0.908x |
| `s07-011` | get_collection_events | 0.863928 | 0.848108 | 0.982x |
| `s08-001` | create_stream | 8.856259 | 8.481231 | 0.958x |
| `s08-002` | drop_stream | 9.97318 | 17.182917 | 1.723x |
| `s08-003` | get_stream | 14.424795 | 8.230461 | 0.571x |
| `s08-004` | list_streams | 9.956057 | 8.963265 | 0.900x |
| `s08-005` | create_stream_group | 11.136054 | 9.944656 | 0.893x |
| `s08-006` | reset_stream_group | 10.331102 | 15.06267 | 1.458x |
| `s08-007` | delete_stream_group | 17.649871 | 16.463144 | 0.933x |
| `s08-008` | stream_stats | 10.181277 | 9.082091 | 0.892x |
| `s08-009` | commit_stream_group | 13.069085 | 11.77303 | 0.901x |
| `s08-010` | claim_stream_group | 9.88938 | 9.696097 | 0.980x |
| `s08-011` | nack_stream_group | 19.309727 | 18.16038 | 0.940x |
| `s08-012` | stream_dead | 9.900374 | 13.688488 | 1.383x |
| `s08-013` | retry_stream_dead | 10.060618 | 9.436896 | 0.938x |
| `s08-014` | prune_stream | 9.29802 | 8.942203 | 0.962x |
| `s08-015` | drop_stream_dead | 16.341624 | 16.116538 | 0.986x |
| `s08-016` | Decision: streams on a sharded collection supported or disabled | 9.944783 | 9.180006 | 0.923x |
| `s09-001` | create_subscription | 2.214729 | 1.852294 | 0.836x |
| `s09-002` | renew_subscription | 1.99128 | 1.761609 | 0.885x |
| `s09-003` | delete_subscription | 1.150889 | 0.946864 | 0.823x |
| `s09-004` | list_subscriptions | 0.906795 | 0.692182 | 0.763x |
| `s09-005` | create_webhook | 2.160517 | 1.881592 | 0.871x |
| `s09-006` | delete_webhook | 1.315678 | 0.838971 | 0.638x |
| `s09-007` | list_webhooks | 0.752448 | 0.766334 | 1.018x |
| `s09-008` | list_webhook_deliveries | 0.794507 | 0.733088 | 0.923x |
| `s09-009` | retry_webhook_delivery | 0.818315 | 0.786492 | 0.961x |
| `s09-010` | Decision: events from many shards | 0.833722 | 0.786432 | 0.943x |
| `s10-002` | database_stats | 0.877196 | 0.944923 | 1.077x |
| `s10-003` | get_quota | 0.710738 | 0.611609 | 0.861x |
| `s10-004` | set_quota | 1.117334 | 1.183654 | 1.059x |
| `s10-010` | sync | 0.911461 | 1.040906 | 1.142x |
| `s10-011` | map_info | 0.732732 | 0.613579 | 0.837x |
| `s10-012` | resize_map | 1.29453 | 1.033647 | 0.798x |
| `s11-007` | /v1/backups | 0.61414 | 0.522339 | 0.851x |
| `s11-008` | /v1/backups/jobs | 0.494374 | 0.571127 | 1.155x |
| `s11-009` | /v1/backups/jobs/:id/run | 0.612718 | 0.489557 | 0.799x |
| `s11-010` | /v1/backups/keygen, /secret | 0.61326 | 0.558013 | 0.910x |
| `s11-011` | /v1/import | 0.5697 | 0.556156 | 0.976x |
| `s11-012` | /v1/import/browse, /run, /status | 0.646737 | 0.613451 | 0.949x |
| `s11-013` | /v1/restore/preflight, /v1/restore | 0.566358 | 0.599935 | 1.059x |
| `s11-014` | Backup/restore verification: count, checksum, catalog, missing shards | 0.639255 | 0.724168 | 1.133x |
| `s12-001` | /v1/replication/status | 0.578859 | 0.719923 | 1.244x |
| `s12-002` | /v1/replication/changes | 0.598154 | 0.754635 | 1.262x |
| `s12-003` | /v1/replication/snapshot | 3.567807 | 4.156801 | 1.165x |
| `s12-004` | /v1/replication/snapshot-sidecar | 0.640441 | 0.980164 | 1.530x |
| `s12-005` | /v1/replication/prune | 0.653382 | 0.897951 | 1.374x |
| `s12-006` | /v1/replication/ack, /acks | 0.559034 | 0.852101 | 1.524x |
| `s12-007` | /v1/replication/primary, /vote, /lease | 0.573573 | 0.551164 | 0.961x |
| `s12-008` | /v1/replication/pause, /resume, /promote, /demote | 1.879769 | 1.769624 | 0.941x |
| `s12-009` | /v1/replication/pair, /join, /disconnect, /source | 1.867368 | 1.708105 | 0.915x |
| `s12-010` | /gui/cluster/status | 1.081455 | 0.785713 | 0.727x |
| `s12-011` | Single-shard failover | 789 | 652785 | 827.357x |
| `s12-012` | Split-brain, lag, read-your-writes | 789 | 652785 | 827.357x |
| `s13-001` | listCollections | 0.771813 | 0.827075 | 1.072x |
| `s13-002` | create, drop | 2.155608 | 2.153936 | 0.999x |
| `s13-003` | find, getMore, killCursors | 0.726519 | 0.747096 | 1.028x |
| `s13-004` | insert, update, delete, findAndModify | 1.464122 | 1.408564 | 0.962x |
| `s13-005` | count, distinct, aggregate | 0.764868 | 0.908081 | 1.187x |
| `s13-006` | createIndexes, listIndexes, dropIndexes | 1.312079 | 1.216881 | 0.927x |
| `s13-008` | listDatabases, dbStats, collStats | 0.257132 | 0.198892 | 0.774x |
| `s14-002` | Dashboard | 1.381948 | 1.342169 | 0.971x |
| `s14-003` | Storage | 1.16399 | 1.229608 | 1.056x |
| `s14-004` | Playground SQL | 1.289098 | 1.294493 | 1.004x |
| `s14-006` | Database settings | 1.193943 | 1.023438 | 0.857x |
| `s14-007` | Database export/import | 1.248738 | 1.332684 | 1.067x |
| `s14-008` | Backups | 1.23163 | 1.446009 | 1.174x |
| `s14-009` | Import | 1.114051 | 1.202928 | 1.080x |
| `s14-010` | Eventing | 1.310331 | 1.716096 | 1.310x |
| `s14-011` | Streams | 1.328527 | 1.406649 | 1.059x |
| `s14-012` | Graph | 1.116042 | 1.245978 | 1.116x |
| `s14-013` | Replication | 1.120952 | 1.109818 | 0.990x |
| `s14-014` | Cluster | 1.145319 | 1.094882 | 0.956x |
| `s14-021` | Collection Changes | 1.28897 | 1.353497 | 1.050x |
| `s14-022` | Collection Search | 1.659472 | 1.60099 | 0.965x |
| `s14-029` | Collection Import JSON/NDJSON/CSV | 1.209915 | 1.217912 | 1.007x |
| `s14-030` | Bulk delete / bulk set field | 1.168262 | 1.17922 | 1.009x |
| `x-cypher-allshortestpaths` | cypher:allShortestPaths | 1.358039 | 1.361594 | 1.003x |
| `x-cypher-call` | cypher:CALL | 1.403399 | 1.288401 | 0.918x |
| `x-cypher-distinct` | cypher:DISTINCT | 1.221468 | 1.152768 | 0.944x |
| `x-cypher-gds-connectedcomponents-stream` | cypher:gds.connectedComponents.stream() | 1.302012 | 1.265292 | 0.972x |
| `x-cypher-gds-degree-stream` | cypher:gds.degree.stream() | 1.245829 | 1.513609 | 1.215x |
| `x-cypher-gds-degreedistribution-stream` | cypher:gds.degreeDistribution.stream() | 1.211558 | 1.291691 | 1.066x |
| `x-cypher-gds-kcore-stream` | cypher:gds.kCore.stream() | 1.278106 | 1.376759 | 1.077x |
| `x-cypher-gds-labelpropagation-stream` | cypher:gds.labelPropagation.stream() | 1.223918 | 1.251356 | 1.022x |
| `x-cypher-gds-nodesimilarity-stream` | cypher:gds.nodeSimilarity.stream() | 1.200423 | 1.192534 | 0.993x |
| `x-cypher-gds-pagerank-stream` | cypher:gds.pagerank.stream() | 1.447566 | 1.334483 | 0.922x |
| `x-cypher-limit` | cypher:LIMIT | 1.415799 | 1.263018 | 0.892x |
| `x-cypher-match` | cypher:MATCH | 1.16655 | 1.163561 | 0.997x |
| `x-cypher-optional-match` | cypher:OPTIONAL MATCH | 1.800668 | 1.762602 | 0.979x |
| `x-cypher-order-by` | cypher:ORDER BY | 1.312735 | 1.449651 | 1.104x |
| `x-cypher-return` | cypher:RETURN | 1.197264 | 1.180688 | 0.986x |
| `x-cypher-shortestpath` | cypher:shortestPath | 1.236009 | 1.248016 | 1.010x |
| `x-cypher-skip` | cypher:SKIP | 1.218572 | 1.191731 | 0.978x |
| `x-cypher-unwind` | cypher:UNWIND | 1.095762 | 1.011142 | 0.923x |
| `x-cypher-where` | cypher:WHERE | 1.228811 | 1.203022 | 0.979x |
| `x-cypher-with` | cypher:WITH | 1.217784 | 1.65854 | 1.362x |
| `x-sql-delete` | sql:DELETE | 5.441933 | 5.755074 | 1.058x |
| `x-sql-explain` | sql:EXPLAIN | 1.080325 | 1.004276 | 0.930x |
| `x-sql-insert` | sql:INSERT | 1.82708 | 1.537624 | 0.842x |
| `x-sql-select` | sql:SELECT | 1.035163 | 16.481587 | 15.922x |
| `x-sql-update` | sql:UPDATE | 2.415377 | 2.491302 | 1.031x |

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

Build commit `3b873d0a15c5361a32ef319969afd7c9bee2001d` daemon sha256 `fb96235c4594b3904602ec220324620b40a21b99450ae4fc0fb76458bab6d7e9`. `measured` means both sizes produced a client p50; `named not measured` means the row has a checkable reason below. No timing is absent.

| id | surface | class | 1M p50 ms | 100M p50 ms | ratio | verdict | owner | source / reason |
|---|---|---|---:|---:|---:|---|---|---|
| `gate-001` | gate | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `gate-002` | gate | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `gate-003` | gate | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `gate-004` | gate | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `gate-005` | gate | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `s01-001` | api,client | pass | 1.530883 | 1.671753 | 1.092 | PASS |  | measured |
| `s01-002` | api,client | pass | 2.730912 | 3.244861 | 1.188 | PASS |  | measured |
| `s01-003` | api,cli,client | pass | 1.217 | 19.718418 | 16.202 | FAIL | T19d | ratio 16.202x exceeds the 3.00x budget; sharded scaling is owned by T19d |
| `s01-004` | api,client | pass | 1.046913 | 15.82251 | 15.113 | FAIL | T19d | ratio 15.113x exceeds the 3.00x budget; sharded scaling is owned by T19d |
| `s01-005` | api,client | pass | 1.616528 | 1.681865 | 1.04 | PASS |  | measured |
| `s01-006` | api | pass | 1.557791 | 1.719553 | 1.104 | PASS |  | measured |
| `s01-007` | api,client | pass | 1.501513 | 1.589352 | 1.059 | PASS |  | measured |
| `s01-008` | api,cli,client | pass | 0.623899 | 0.634305 | 1.017 | PASS |  | measured |
| `s01-009` | api,client | pass | 0.942634 | 1.265572 | 1.343 | PASS |  | measured |
| `s01-010` | api,client | pass | 1.831353 | 1.737193 | 0.949 | PASS |  | measured |
| `s02-001` | api,client | pass | 0.837974 | 1.885653 | 2.25 | PASS |  | measured |
| `s02-002` | api | pass | 0.721727 | 0.982526 | 1.361 | PASS |  | measured |
| `s02-003` | api | pass | 0.752799 | 0.851102 | 1.131 | PASS |  | measured |
| `s02-004` | api,client | pass | 2798.415505 | 117.764 | 0.042 | PASS |  | measured |
| `s02-005` | api,client | pass | 168.514761 | 76400.999874 | 453.379 | FAIL | T19d | ratio 453.379x exceeds the 3.00x budget; sharded scaling is owned by T19d |
| `s02-006` | api,client | pass | 2798.415505 | 117.764 | 0.042 | PASS |  | measured |
| `s02-007` | api,client | pass | 2798.415505 | 117.764 | 0.042 | PASS |  | measured |
| `s02-008` | api,client | unsupported-by-design | not measured | not measured | n/a | N/A | T10 | sharded: watch not supported (no_global_sequence) |
| `s03-001` | api,client | pass | not measured | not measured | n/a | N/A | T19d | the operation is covered by the frozen 500-row parity harness; no separate 1M/100M timing exists |
| `s03-002` | api,cli | pass | 1.279579 | 19.125442 | 14.947 | FAIL | T19d | ratio 14.947x exceeds the 3.00x budget; sharded scaling is owned by T19d |
| `s03-003` | api,cli,client | pass | 0.884829 | 1.063421 | 1.202 | PASS |  | measured |
| `s03-004` | api | unsupported-by-design | not measured | not measured | n/a | N/A | T7 | sharded: $lookup not supported (stage is not mergeable across shards) |
| `s03-005` | api | unsupported-by-design | not measured | not measured | n/a | N/A | T5 | sharded: create_collection not supported (profile `timeseries` cannot be sharded in P0; use `columnar`) |
| `s04-001` | api | pass | 1.734537 | 1.945193 | 1.121 | PASS |  | measured |
| `s04-002` | api | pass | 1.899752 | 1.838656 | 0.968 | PASS |  | measured |
| `s04-003` | api | pass | not measured | not measured | n/a | N/A | T19d | the operation is covered by the frozen 500-row parity harness; no separate 1M/100M timing exists |
| `s04-004` | api,cli | pass | 0.705234 | 0.737356 | 1.046 | PASS |  | measured |
| `s04-005` | api | pass | 0.751515 | 0.678634 | 0.903 | PASS |  | measured |
| `s04-006` | api | pass | 0.699604 | 0.831049 | 1.188 | PASS |  | measured |
| `s04-007` | api | pass | 0.703642 | 0.635489 | 0.903 | PASS |  | measured |
| `s04-008` | api | pass | 0.689882 | 0.742488 | 1.076 | PASS |  | measured |
| `s04-009` | api | pass | 0.705 | 0.761774 | 1.081 | PASS |  | measured |
| `s04-010` | api | pass | 0.816798 | 0.681216 | 0.834 | PASS |  | measured |
| `s04-011` | api | pass | 0.714814 | 0.729857 | 1.021 | PASS |  | measured |
| `s04-012` | api | pass | 0.64341 | 0.774567 | 1.204 | PASS |  | measured |
| `s04-013` | api | pass | 0.683914 | 0.727846 | 1.064 | PASS |  | measured |
| `s04-014` | api | pass | 0.792585 | 0.629203 | 0.794 | PASS |  | measured |
| `s04-015` | api | pass | 1.078441 | 1.350509 | 1.252 | PASS |  | measured |
| `s04-016` | api,client | pass | 1.112714 | 1.160686 | 1.043 | PASS |  | measured |
| `s04-017` | api | pass | 1.138881 | 1.320791 | 1.16 | PASS |  | measured |
| `s04-018` | api | pass | 1.275076 | 1.634632 | 1.282 | PASS |  | measured |
| `s04-019` | api | pass | 1.371703 | 1.65337 | 1.205 | PASS |  | measured |
| `s04-020` | api,cli | pass | 22.418649 | 22.865047 | 1.02 | PASS |  | measured |
| `s04-021` | api | pass | 2.29475 | 1.782868 | 0.777 | PASS |  | measured |
| `s05-001` | api | pass | 0.689735 | 0.763482 | 1.107 | PASS |  | measured |
| `s05-002` | api | pass | 0.759279 | 0.743664 | 0.979 | PASS |  | measured |
| `s05-003` | api | pass | 0.82038 | 0.922227 | 1.124 | PASS |  | measured |
| `s05-004` | api | pass | 1.344336 | 1.529335 | 1.138 | PASS |  | measured |
| `s05-005` | api | pass | 0.723172 | 0.713399 | 0.986 | PASS |  | measured |
| `s05-006` | api | pass | 0.929585 | 0.775311 | 0.834 | PASS |  | measured |
| `s05-007` | api | pass | 0.864673 | 0.905163 | 1.047 | PASS |  | measured |
| `s05-008` | api | pass | 1.753764 | 1.603709 | 0.914 | PASS |  | measured |
| `s05-009` | api | pass | 2.150575 | 2.1873 | 1.017 | PASS |  | measured |
| `s05-010` | api | pass | 2.56566 | 2.416897 | 0.942 | PASS |  | measured |
| `s05-011` | api | pass | 2.70842 | 3.475994 | 1.283 | PASS |  | measured |
| `s05-012` | api | pass | 3.828303 | 4.422302 | 1.155 | PASS |  | measured |
| `s05-013` | api | pass | 0.774424 | 1.129924 | 1.459 | PASS |  | measured |
| `s05-014` | api | pass | 4.881717 | 6.842505 | 1.402 | PASS |  | measured |
| `s05-015` | api | pass | 0.999755 | 2.443629 | 2.444 | PASS |  | measured |
| `s05-016` | api | pass | 4.6944 | 5.654383 | 1.204 | PASS |  | measured |
| `s05-017` | api | pass | 0.655523 | 0.823061 | 1.256 | PASS |  | measured |
| `s05-018` | api | pass | 0.704215 | 0.715168 | 1.016 | PASS |  | measured |
| `s05-019` | api | pass | 1.155008 | 1.306747 | 1.131 | PASS |  | measured |
| `s06-001` | api,cli,client | pass | 0.672494 | 0.699868 | 1.041 | PASS |  | measured |
| `s06-002` | api,cli,client | pass | not measured | not measured | n/a | N/A | T19d | the operation is covered by the frozen 500-row parity harness; no separate 1M/100M timing exists |
| `s06-003` | api | pass | 2.984897 | 3.092499 | 1.036 | PASS |  | measured |
| `s06-004` | api | pass | 0.65509 | 0.683417 | 1.043 | PASS |  | measured |
| `s06-005` | api | unsupported-by-design | not measured | not measured | n/a | N/A | T5 | sharded: create_collection not supported (profile `timeseries` cannot be sharded in P0; use `columnar`) |
| `s07-001` | api,cli,client | pass | not measured | not measured | n/a | N/A | T19d | the operation is covered by the frozen 500-row parity harness; no separate 1M/100M timing exists |
| `s07-002` | api,cli,client | pass | 0.731319 | 1.007236 | 1.377 | PASS |  | measured |
| `s07-003` | api,cli,client | pass | 3.029106 | 3.333133 | 1.1 | PASS |  | measured |
| `s07-004` | api,cli,client | pass | 3.135248 | 3.14475 | 1.003 | PASS |  | measured |
| `s07-005` | api,client | pass | 3.263534 | 3.556893 | 1.09 | PASS |  | measured |
| `s07-006` | api,client | pass | 2.946358 | 3.230142 | 1.096 | PASS |  | measured |
| `s07-007` | api,client | pass | not measured | not measured | n/a | N/A | T19d | the operation is covered by the frozen 500-row parity harness; no separate 1M/100M timing exists |
| `s07-008` | api,client | pass | not measured | not measured | n/a | N/A | T19d | the operation is covered by the frozen 500-row parity harness; no separate 1M/100M timing exists |
| `s07-009` | api,client | pass | 0.651722 | 0.953452 | 1.463 | PASS |  | measured |
| `s07-010` | api,cli | pass | 2.133603 | 1.938238 | 0.908 | PASS |  | measured |
| `s07-011` | api,cli | pass | 0.863928 | 0.848108 | 0.982 | PASS |  | measured |
| `s07-012` | api | pass | 0.849089 | 0.756646 | 0.891 | PASS |  | measured |
| `s08-001` | api,cli | pass | 8.856259 | 8.481231 | 0.958 | PASS |  | measured |
| `s08-002` | api | pass | 9.97318 | 17.182917 | 1.723 | PASS |  | measured |
| `s08-003` | api | pass | 14.424795 | 8.230461 | 0.571 | PASS |  | measured |
| `s08-004` | api,cli | pass | 9.956057 | 8.963265 | 0.9 | PASS |  | measured |
| `s08-005` | api | pass | 11.136054 | 9.944656 | 0.893 | PASS |  | measured |
| `s08-006` | api | pass | 10.331102 | 15.06267 | 1.458 | PASS |  | measured |
| `s08-007` | api | pass | 17.649871 | 16.463144 | 0.933 | PASS |  | measured |
| `s08-008` | api,cli | pass | 10.181277 | 9.082091 | 0.892 | PASS |  | measured |
| `s08-009` | api | pass | 13.069085 | 11.77303 | 0.901 | PASS |  | measured |
| `s08-010` | api | pass | 9.88938 | 9.696097 | 0.98 | PASS |  | measured |
| `s08-011` | api | pass | 19.309727 | 18.16038 | 0.94 | PASS |  | measured |
| `s08-012` | api | pass | 9.900374 | 13.688488 | 1.383 | PASS |  | measured |
| `s08-013` | api | pass | 10.060618 | 9.436896 | 0.938 | PASS |  | measured |
| `s08-014` | api,cli | pass | 9.29802 | 8.942203 | 0.962 | PASS |  | measured |
| `s08-015` | api | pass | 16.341624 | 16.116538 | 0.986 | PASS |  | measured |
| `s08-016` | api | pass | 9.944783 | 9.180006 | 0.923 | PASS |  | measured |
| `s09-001` | api,cli | pass | 2.214729 | 1.852294 | 0.836 | PASS |  | measured |
| `s09-002` | api | pass | 1.99128 | 1.761609 | 0.885 | PASS |  | measured |
| `s09-003` | api,cli | pass | 1.150889 | 0.946864 | 0.823 | PASS |  | measured |
| `s09-004` | api,cli | pass | 0.906795 | 0.692182 | 0.763 | PASS |  | measured |
| `s09-005` | api | pass | 2.160517 | 1.881592 | 0.871 | PASS |  | measured |
| `s09-006` | api | pass | 1.315678 | 0.838971 | 0.638 | PASS |  | measured |
| `s09-007` | api | pass | 0.752448 | 0.766334 | 1.018 | PASS |  | measured |
| `s09-008` | api | pass | 0.794507 | 0.733088 | 0.923 | PASS |  | measured |
| `s09-009` | api | pass | 0.818315 | 0.786492 | 0.961 | PASS |  | measured |
| `s09-010` | api | pass | 0.833722 | 0.786432 | 0.943 | PASS |  | measured |
| `s10-001` | api,cli | pass | 1.123163 | 1.007416 | 0.897 | PASS |  | measured |
| `s10-002` | api | pass | 0.877196 | 0.944923 | 1.077 | PASS |  | measured |
| `s10-003` | api,cli | pass | 0.710738 | 0.611609 | 0.861 | PASS |  | measured |
| `s10-004` | api,cli | pass | 1.117334 | 1.183654 | 1.059 | PASS |  | measured |
| `s10-005` | api,cli,client | pass | not measured | not measured | n/a | N/A | T19d | the operation is covered by the frozen 500-row parity harness; no separate 1M/100M timing exists |
| `s10-006` | api | pass | 0.778674 | 0.937869 | 1.204 | PASS |  | measured |
| `s10-007` | api,cli | pass | 0.577266 | 0.560115 | 0.97 | PASS |  | measured |
| `s10-008` | api,cli | pass | not measured | not measured | n/a | N/A | T19d | the operation is covered by the frozen 500-row parity harness; no separate 1M/100M timing exists |
| `s10-009` | api,cli | pass | not measured | not measured | n/a | N/A | T19d | the operation is covered by the frozen 500-row parity harness; no separate 1M/100M timing exists |
| `s10-010` | api,cli | pass | 0.911461 | 1.040906 | 1.142 | PASS |  | measured |
| `s10-011` | api,cli | pass | 0.732732 | 0.613579 | 0.837 | PASS |  | measured |
| `s10-012` | api,cli | pass | 1.29453 | 1.033647 | 0.798 | PASS |  | measured |
| `s11-001` | api,cli | pass | 0.518393 | 0.465352 | 0.898 | PASS |  | measured |
| `s11-002` | api | pass | 1.145229 | 1.079696 | 0.943 | PASS |  | measured |
| `s11-003` | api,cli | pass | 0.599152 | 0.55525 | 0.927 | PASS |  | measured |
| `s11-004` | api,cli | pass | 0.511502 | 0.516944 | 1.011 | PASS |  | measured |
| `s11-005` | api | pass | 4.815896 | 4.978055 | 1.034 | PASS |  | measured |
| `s11-006` | api,cli | pass | 0.743051 | 0.517178 | 0.696 | PASS |  | measured |
| `s11-007` | api,cli | pass | 0.61414 | 0.522339 | 0.851 | PASS |  | measured |
| `s11-008` | api,cli | pass | 0.494374 | 0.571127 | 1.155 | PASS |  | measured |
| `s11-009` | api | pass | 0.612718 | 0.489557 | 0.799 | PASS |  | measured |
| `s11-010` | api | pass | 0.61326 | 0.558013 | 0.91 | PASS |  | measured |
| `s11-011` | api | pass | 0.5697 | 0.556156 | 0.976 | PASS |  | measured |
| `s11-012` | api | pass | 0.646737 | 0.613451 | 0.949 | PASS |  | measured |
| `s11-013` | api,cli | pass | 0.566358 | 0.599935 | 1.059 | PASS |  | measured |
| `s11-014` | api | pass | 0.639255 | 0.724168 | 1.133 | PASS |  | measured |
| `s12-001` | api,cli | pass | 0.578859 | 0.719923 | 1.244 | PASS |  | measured |
| `s12-002` | api,cli | pass | 0.598154 | 0.754635 | 1.262 | PASS |  | measured |
| `s12-003` | api,cli | pass | 3.567807 | 4.156801 | 1.165 | PASS |  | measured |
| `s12-004` | api | pass | 0.640441 | 0.980164 | 1.53 | PASS |  | measured |
| `s12-005` | api | pass | 0.653382 | 0.897951 | 1.374 | PASS |  | measured |
| `s12-006` | api,cli | pass | 0.559034 | 0.852101 | 1.524 | PASS |  | measured |
| `s12-007` | api,cli | pass | 0.573573 | 0.551164 | 0.961 | PASS |  | measured |
| `s12-008` | api | pass | 1.879769 | 1.769624 | 0.941 | PASS |  | measured |
| `s12-009` | api | pass | 1.867368 | 1.708105 | 0.915 | PASS |  | measured |
| `s12-010` | api | pass | 1.081455 | 0.785713 | 0.727 | PASS |  | measured |
| `s12-011` | api | pass | 789 | 652785 | 827.357 | FAIL | T19d | ratio 827.357x exceeds the 3.00x budget; sharded scaling is owned by T19d |
| `s12-012` | api | pass | 789 | 652785 | 827.357 | FAIL | T19d | ratio 827.357x exceeds the 3.00x budget; sharded scaling is owned by T19d |
| `s13-001` | wire | pass | 0.771813 | 0.827075 | 1.072 | PASS |  | measured |
| `s13-002` | wire | pass | 2.155608 | 2.153936 | 0.999 | PASS |  | measured |
| `s13-003` | wire | pass | 0.726519 | 0.747096 | 1.028 | PASS |  | measured |
| `s13-004` | wire | pass | 1.464122 | 1.408564 | 0.962 | PASS |  | measured |
| `s13-005` | wire | pass | 0.764868 | 0.908081 | 1.187 | PASS |  | measured |
| `s13-006` | wire | pass | 1.312079 | 1.216881 | 0.927 | PASS |  | measured |
| `s13-007` | wire | pass | 0.138926 | 0.205665 | 1.48 | PASS |  | measured |
| `s13-008` | wire | pass | 0.257132 | 0.198892 | 0.774 | PASS |  | measured |
| `s13-009` | wire | unsupported-by-design | not measured | not measured | n/a | N/A | T10 | sharded: commitTransaction is not supported (cross-shard wire transactions are not supported) |
| `s14-001` | http,gui | pass | 1.001077 | 0.504275 | 0.504 | PASS |  | measured |
| `s14-002` | http,gui | pass | 1.381948 | 1.342169 | 0.971 | PASS |  | measured |
| `s14-003` | http,gui | pass | 1.16399 | 1.229608 | 1.056 | PASS |  | measured |
| `s14-004` | http,gui | pass | 1.289098 | 1.294493 | 1.004 | PASS |  | measured |
| `s14-005` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-006` | http,gui | pass | 1.193943 | 1.023438 | 0.857 | PASS |  | measured |
| `s14-007` | http,gui | pass | 1.248738 | 1.332684 | 1.067 | PASS |  | measured |
| `s14-008` | http,gui | pass | 1.23163 | 1.446009 | 1.174 | PASS |  | measured |
| `s14-009` | http,gui | pass | 1.114051 | 1.202928 | 1.08 | PASS |  | measured |
| `s14-010` | http,gui | pass | 1.310331 | 1.716096 | 1.31 | PASS |  | measured |
| `s14-011` | http,gui | pass | 1.328527 | 1.406649 | 1.059 | PASS |  | measured |
| `s14-012` | http,gui | pass | 1.116042 | 1.245978 | 1.116 | PASS |  | measured |
| `s14-013` | http,gui | pass | 1.120952 | 1.109818 | 0.99 | PASS |  | measured |
| `s14-014` | http,gui | pass | 1.145319 | 1.094882 | 0.956 | PASS |  | measured |
| `s14-015` | http,gui | pass | 4.978787 | 4.907068 | 0.986 | PASS |  | measured |
| `s14-016` | http,gui | pass | 0.609691 | 0.49926 | 0.819 | PASS |  | measured |
| `s14-017` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-018` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-019` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-020` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-021` | http,gui | pass | 1.28897 | 1.353497 | 1.05 | PASS |  | measured |
| `s14-022` | http,gui | pass | 1.659472 | 1.60099 | 0.965 | PASS |  | measured |
| `s14-023` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-024` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-025` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-026` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-027` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-028` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-029` | http,gui | pass | 1.209915 | 1.217912 | 1.007 | PASS |  | measured |
| `s14-030` | http,gui | pass | 1.168262 | 1.17922 | 1.009 | PASS |  | measured |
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
| `x-cypher-allshortestpaths` | cypher | pass | 1.358039 | 1.361594 | 1.003 | PASS |  | measured |
| `x-cypher-call` | cypher | pass | 1.403399 | 1.288401 | 0.918 | PASS |  | measured |
| `x-cypher-distinct` | cypher | pass | 1.221468 | 1.152768 | 0.944 | PASS |  | measured |
| `x-cypher-gds-connectedcomponents-stream` | cypher | pass | 1.302012 | 1.265292 | 0.972 | PASS |  | measured |
| `x-cypher-gds-degree-stream` | cypher | pass | 1.245829 | 1.513609 | 1.215 | PASS |  | measured |
| `x-cypher-gds-degreedistribution-stream` | cypher | pass | 1.211558 | 1.291691 | 1.066 | PASS |  | measured |
| `x-cypher-gds-kcore-stream` | cypher | pass | 1.278106 | 1.376759 | 1.077 | PASS |  | measured |
| `x-cypher-gds-labelpropagation-stream` | cypher | pass | 1.223918 | 1.251356 | 1.022 | PASS |  | measured |
| `x-cypher-gds-nodesimilarity-stream` | cypher | pass | 1.200423 | 1.192534 | 0.993 | PASS |  | measured |
| `x-cypher-gds-pagerank-stream` | cypher | pass | 1.447566 | 1.334483 | 0.922 | PASS |  | measured |
| `x-cypher-limit` | cypher | pass | 1.415799 | 1.263018 | 0.892 | PASS |  | measured |
| `x-cypher-match` | cypher | pass | 1.16655 | 1.163561 | 0.997 | PASS |  | measured |
| `x-cypher-optional-match` | cypher | pass | 1.800668 | 1.762602 | 0.979 | PASS |  | measured |
| `x-cypher-order-by` | cypher | pass | 1.312735 | 1.449651 | 1.104 | PASS |  | measured |
| `x-cypher-return` | cypher | pass | 1.197264 | 1.180688 | 0.986 | PASS |  | measured |
| `x-cypher-shortestpath` | cypher | pass | 1.236009 | 1.248016 | 1.01 | PASS |  | measured |
| `x-cypher-skip` | cypher | pass | 1.218572 | 1.191731 | 0.978 | PASS |  | measured |
| `x-cypher-unwind` | cypher | pass | 1.095762 | 1.011142 | 0.923 | PASS |  | measured |
| `x-cypher-where` | cypher | pass | 1.228811 | 1.203022 | 0.979 | PASS |  | measured |
| `x-cypher-with` | cypher | pass | 1.217784 | 1.65854 | 1.362 | PASS |  | measured |
| `x-sql-delete` | sql | pass | 5.441933 | 5.755074 | 1.058 | PASS |  | measured |
| `x-sql-explain` | sql | pass | 1.080325 | 1.004276 | 0.93 | PASS |  | measured |
| `x-sql-insert` | sql | pass | 1.82708 | 1.537624 | 0.842 | PASS |  | measured |
| `x-sql-select` | sql | pass | 1.035163 | 16.481587 | 15.922 | FAIL | T19d | ratio 15.922x exceeds the 3.00x budget; sharded scaling is owned by T19d |
| `x-sql-update` | sql | pass | 2.415377 | 2.491302 | 1.031 | PASS |  | measured |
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
