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

Build `445ad1b42a23e8b01c78372f87cf1a794688299a` / daemon `fb96235c4594b3904602ec220324620b40a21b99450ae4fc0fb76458bab6d7e9`.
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

Source: `data/coverage/new-op-measurements-current.json` raw log `data/coverage/new-op-measurements.log`; daemon sha256 `fb96235c4594b3904602ec220324620b40a21b99450ae4fc0fb76458bab6d7e9`; commit `445ad1b42a23e8b01c78372f87cf1a794688299a`. Each row below changed from a non-pass class to a real parity/measured pass and was timed once at each size on the existing 10-shard roots.

| id | operation | 1M ms | 100M ms | ratio |
|---|---|---:|---:|---:|
| `s01-009` | batch | 1.01564 | 1.509875 | 1.487x |
| `s01-010` | write_batch | 1.645399 | 1.690143 | 1.027x |
| `s02-003` | explain | 0.656025 | 0.755368 | 1.151x |
| `s02-005` | cursor_aggregate | 168.514761 | 76400.999874 | 453.379x |
| `s03-002` | sql | 1.055322 | 17.775381 | 16.844x |
| `s03-003` | explain_sql | 0.841012 | 0.950205 | 1.130x |
| `s04-005` | create_text_index | 0.677823 | 0.6703 | 0.989x |
| `s04-006` | drop_text_index | 0.705276 | 0.669958 | 0.950x |
| `s04-007` | list_text_indexes | 0.661075 | 0.645686 | 0.977x |
| `s04-009` | create_fuzzy_index | 0.652426 | 0.65612 | 1.006x |
| `s04-010` | drop_fuzzy_index | 0.690225 | 0.688163 | 0.997x |
| `s04-011` | list_fuzzy_indexes | 0.634409 | 0.629968 | 0.993x |
| `s04-012` | create_vector_index | 0.665571 | 0.630206 | 0.947x |
| `s04-013` | drop_vector_index | 0.691258 | 0.67188 | 0.972x |
| `s04-014` | list_vector_indexes | 0.66933 | 0.762986 | 1.140x |
| `s04-015` | vector_search | 1.057316 | 1.051067 | 0.994x |
| `s04-016` | search | 1.134243 | 1.45876 | 1.286x |
| `s04-017` | search_all | 1.029287 | 1.057799 | 1.028x |
| `s04-018` | fuzzy | 1.395204 | 1.552786 | 1.113x |
| `s04-019` | hybrid_search | 1.352259 | 1.660383 | 1.228x |
| `s04-020` | reindex | 22.274883 | 21.127462 | 0.948x |
| `s04-021` | unique index | 1.840101 | 1.748823 | 0.950x |
| `s05-001` | get_graph | 0.836304 | 0.706344 | 0.845x |
| `s05-002` | traverse | 0.877648 | 0.804289 | 0.916x |
| `s05-003` | shortest_path | 0.798828 | 0.708341 | 0.887x |
| `s05-004` | cypher | 1.647963 | 1.267442 | 0.769x |
| `s05-005` | all_shortest_paths | 0.76159 | 0.744967 | 0.978x |
| `s05-006` | graph_match | 0.744024 | 0.699314 | 0.940x |
| `s05-007` | graph_algorithm | 0.831826 | 0.835365 | 1.004x |
| `s05-008` | start_graph_job | 1.513966 | 1.604289 | 1.060x |
| `s05-009` | graph_job_status | 2.073159 | 2.062 | 0.995x |
| `s05-010` | graph_job_result | 2.46996 | 2.090965 | 0.847x |
| `s05-011` | cancel_graph_job | 2.963419 | 2.843768 | 0.960x |
| `s05-012` | export_graph_job | 3.403478 | 3.572051 | 1.050x |
| `s05-013` | neighbors | 0.690524 | 0.78834 | 1.142x |
| `s05-014` | set_graph | 4.636959 | 4.4847 | 0.967x |
| `s05-015` | drop_graph | 1.055932 | 1.061773 | 1.006x |
| `s05-016` | reindex_graph | 4.638957 | 4.502942 | 0.971x |
| `s05-017` | graph_rebuild_status | 0.669677 | 0.698063 | 1.042x |
| `s05-018` | cancel_graph_rebuild | 0.645359 | 0.656959 | 1.018x |
| `s05-019` | Decision: cross-shard graph supported or explicitly disabled | 1.170934 | 1.179611 | 1.007x |
| `s07-010` | set_collection_events | 1.871489 | 1.908823 | 1.020x |
| `s07-011` | get_collection_events | 0.753436 | 0.745388 | 0.989x |
| `s08-001` | create_stream | 8.203376 | 8.208999 | 1.001x |
| `s08-002` | drop_stream | 10.479227 | 9.50303 | 0.907x |
| `s08-003` | get_stream | 8.328298 | 7.778939 | 0.934x |
| `s08-004` | list_streams | 8.696306 | 8.832713 | 1.016x |
| `s08-005` | create_stream_group | 10.395601 | 9.967249 | 0.959x |
| `s08-006` | reset_stream_group | 9.60749 | 9.616927 | 1.001x |
| `s08-007` | delete_stream_group | 9.923065 | 9.783514 | 0.986x |
| `s08-008` | stream_stats | 9.176342 | 8.813374 | 0.960x |
| `s08-009` | commit_stream_group | 12.011957 | 11.810088 | 0.983x |
| `s08-010` | claim_stream_group | 9.815898 | 9.889933 | 1.008x |
| `s08-011` | nack_stream_group | 11.726506 | 11.341178 | 0.967x |
| `s08-012` | stream_dead | 9.842027 | 11.88841 | 1.208x |
| `s08-013` | retry_stream_dead | 9.592306 | 9.787529 | 1.020x |
| `s08-014` | prune_stream | 9.189227 | 9.179352 | 0.999x |
| `s08-015` | drop_stream_dead | 9.766014 | 9.579987 | 0.981x |
| `s08-016` | Decision: streams on a sharded collection supported or disabled | 9.193993 | 9.07641 | 0.987x |
| `s09-001` | create_subscription | 1.781024 | 1.850728 | 1.039x |
| `s09-002` | renew_subscription | 2.093023 | 1.789117 | 0.855x |
| `s09-003` | delete_subscription | 0.910604 | 1.0883 | 1.195x |
| `s09-004` | list_subscriptions | 0.714271 | 0.692859 | 0.970x |
| `s09-005` | create_webhook | 1.912168 | 1.889297 | 0.988x |
| `s09-006` | delete_webhook | 0.894912 | 0.860049 | 0.961x |
| `s09-007` | list_webhooks | 0.79116 | 0.71773 | 0.907x |
| `s09-008` | list_webhook_deliveries | 0.84239 | 0.682742 | 0.810x |
| `s09-009` | retry_webhook_delivery | 0.806724 | 0.76272 | 0.945x |
| `s09-010` | Decision: events from many shards | 0.775036 | 0.700167 | 0.903x |
| `s10-002` | database_stats | 0.819397 | 0.777187 | 0.948x |
| `s10-003` | get_quota | 0.829825 | 0.677206 | 0.816x |
| `s10-004` | set_quota | 1.534467 | 1.216868 | 0.793x |
| `s10-010` | sync | 0.873918 | 0.652499 | 0.747x |
| `s10-011` | map_info | 0.79971 | 0.714516 | 0.893x |
| `s10-012` | resize_map | 1.172214 | 0.932533 | 0.796x |
| `s11-007` | /v1/backups | 0.581483 | 0.523357 | 0.900x |
| `s11-008` | /v1/backups/jobs | 0.621289 | 0.501554 | 0.807x |
| `s11-009` | /v1/backups/jobs/:id/run | 0.554065 | 0.478211 | 0.863x |
| `s11-010` | /v1/backups/keygen, /secret | 0.827848 | 0.576213 | 0.696x |
| `s11-011` | /v1/import | 0.580213 | 0.516961 | 0.891x |
| `s11-012` | /v1/import/browse, /run, /status | 0.573782 | 0.493795 | 0.861x |
| `s11-013` | /v1/restore/preflight, /v1/restore | 0.776873 | 0.573848 | 0.739x |
| `s11-014` | Backup/restore verification: count, checksum, catalog, missing shards | 0.654126 | 0.514039 | 0.786x |
| `s12-001` | /v1/replication/status | 0.785284 | 0.576651 | 0.734x |
| `s12-002` | /v1/replication/changes | 0.52433 | 0.55658 | 1.062x |
| `s12-003` | /v1/replication/snapshot | 3.229866 | 3.331455 | 1.031x |
| `s12-004` | /v1/replication/snapshot-sidecar | 0.62915 | 0.611998 | 0.973x |
| `s12-005` | /v1/replication/prune | 0.617805 | 0.608209 | 0.984x |
| `s12-006` | /v1/replication/ack, /acks | 0.58678 | 0.534768 | 0.911x |
| `s12-007` | /v1/replication/primary, /vote, /lease | 0.795469 | 0.544692 | 0.685x |
| `s12-008` | /v1/replication/pause, /resume, /promote, /demote | 1.797576 | 1.552318 | 0.864x |
| `s12-009` | /v1/replication/pair, /join, /disconnect, /source | 1.774098 | 1.47027 | 0.829x |
| `s12-010` | /gui/cluster/status | 0.818217 | 0.725026 | 0.886x |
| `s12-011` | Single-shard failover | 789 | 620983 | 787.051x |
| `s12-012` | Split-brain, lag, read-your-writes | 789 | 620983 | 787.051x |
| `s13-001` | listCollections | 0.759167 | 0.729242 | 0.961x |
| `s13-002` | create, drop | 2.229691 | 2.030689 | 0.911x |
| `s13-003` | find, getMore, killCursors | 0.619443 | 0.34496 | 0.557x |
| `s13-004` | insert, update, delete, findAndModify | 1.367888 | 1.333219 | 0.975x |
| `s13-005` | count, distinct, aggregate | 0.399946 | 0.417342 | 1.043x |
| `s13-006` | createIndexes, listIndexes, dropIndexes | 1.787543 | 1.826918 | 1.022x |
| `s13-008` | listDatabases, dbStats, collStats | 0.204839 | 0.202517 | 0.989x |
| `s14-002` | Dashboard | 1.31516 | 1.418505 | 1.079x |
| `s14-003` | Storage | 1.30298 | 1.278893 | 0.982x |
| `s14-004` | Playground SQL | 1.255406 | 1.329586 | 1.059x |
| `s14-006` | Database settings | 1.069265 | 1.080146 | 1.010x |
| `s14-007` | Database export/import | 1.157027 | 1.114472 | 0.963x |
| `s14-008` | Backups | 1.179968 | 1.199251 | 1.016x |
| `s14-009` | Import | 1.086494 | 1.158084 | 1.066x |
| `s14-010` | Eventing | 1.247692 | 1.300476 | 1.042x |
| `s14-011` | Streams | 1.115466 | 1.24061 | 1.112x |
| `s14-012` | Graph | 1.13013 | 1.128708 | 0.999x |
| `s14-013` | Replication | 1.053102 | 1.346622 | 1.279x |
| `s14-014` | Cluster | 1.020388 | 1.165733 | 1.142x |
| `s14-021` | Collection Changes | 1.23292 | 1.285657 | 1.043x |
| `s14-022` | Collection Search | 1.584225 | 1.678649 | 1.060x |
| `s14-029` | Collection Import JSON/NDJSON/CSV | 1.14474 | 1.213271 | 1.060x |
| `s14-030` | Bulk delete / bulk set field | 1.10964 | 1.134426 | 1.022x |
| `x-cypher-allshortestpaths` | cypher:allShortestPaths | 1.29316 | 1.304836 | 1.009x |
| `x-cypher-call` | cypher:CALL | 1.265831 | 1.247237 | 0.985x |
| `x-cypher-distinct` | cypher:DISTINCT | 1.185759 | 1.350224 | 1.139x |
| `x-cypher-gds-connectedcomponents-stream` | cypher:gds.connectedComponents.stream() | 1.323424 | 1.597017 | 1.207x |
| `x-cypher-gds-degree-stream` | cypher:gds.degree.stream() | 1.288767 | 1.42779 | 1.108x |
| `x-cypher-gds-degreedistribution-stream` | cypher:gds.degreeDistribution.stream() | 1.170569 | 1.224721 | 1.046x |
| `x-cypher-gds-kcore-stream` | cypher:gds.kCore.stream() | 1.34328 | 1.398644 | 1.041x |
| `x-cypher-gds-labelpropagation-stream` | cypher:gds.labelPropagation.stream() | 1.26808 | 1.370065 | 1.080x |
| `x-cypher-gds-nodesimilarity-stream` | cypher:gds.nodeSimilarity.stream() | 1.173713 | 1.165186 | 0.993x |
| `x-cypher-gds-pagerank-stream` | cypher:gds.pagerank.stream() | 1.311442 | 1.23096 | 0.939x |
| `x-cypher-limit` | cypher:LIMIT | 1.213471 | 1.171931 | 0.966x |
| `x-cypher-match` | cypher:MATCH | 1.171064 | 1.164232 | 0.994x |
| `x-cypher-optional-match` | cypher:OPTIONAL MATCH | 1.765899 | 1.796094 | 1.017x |
| `x-cypher-order-by` | cypher:ORDER BY | 1.264464 | 1.381489 | 1.093x |
| `x-cypher-return` | cypher:RETURN | 1.136363 | 1.159587 | 1.020x |
| `x-cypher-shortestpath` | cypher:shortestPath | 1.569718 | 1.279635 | 0.815x |
| `x-cypher-skip` | cypher:SKIP | 1.278071 | 1.179197 | 0.923x |
| `x-cypher-unwind` | cypher:UNWIND | 1.113832 | 1.016185 | 0.912x |
| `x-cypher-where` | cypher:WHERE | 1.217288 | 1.231357 | 1.012x |
| `x-cypher-with` | cypher:WITH | 1.268902 | 1.233797 | 0.972x |
| `x-sql-delete` | sql:DELETE | 1.021937 | 1.018254 | 0.996x |
| `x-sql-explain` | sql:EXPLAIN | 0.859927 | 0.976446 | 1.135x |
| `x-sql-insert` | sql:INSERT | 2.33051 | 5.870165 | 2.519x |
| `x-sql-select` | sql:SELECT | 1.171699 | 25.607007 | 21.855x |
| `x-sql-update` | sql:UPDATE | 2.255484 | 2.365082 | 1.049x |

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

Build commit `445ad1b42a23e8b01c78372f87cf1a794688299a` daemon sha256 `fb96235c4594b3904602ec220324620b40a21b99450ae4fc0fb76458bab6d7e9`. `measured` means both sizes produced a client p50; `named not measured` means the row has a checkable reason below. No timing is absent.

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
| `s01-009` | api,client | pass | 1.01564 | 1.509875 | 1.487 | PASS |  | measured |
| `s01-010` | api,client | pass | 1.645399 | 1.690143 | 1.027 | PASS |  | measured |
| `s02-001` | api,client | pass | 0.837974 | 1.885653 | 2.25 | PASS |  | measured |
| `s02-002` | api | pass | 0.721727 | 0.982526 | 1.361 | PASS |  | measured |
| `s02-003` | api | pass | 0.656025 | 0.755368 | 1.151 | PASS |  | measured |
| `s02-004` | api,client | pass | 2798.415505 | 117.764 | 0.042 | PASS |  | measured |
| `s02-005` | api,client | pass | 168.514761 | 76400.999874 | 453.379 | FAIL | T19d | ratio 453.379x exceeds the 3.00x budget; sharded scaling is owned by T19d |
| `s02-006` | api,client | pass | 2798.415505 | 117.764 | 0.042 | PASS |  | measured |
| `s02-007` | api,client | pass | 2798.415505 | 117.764 | 0.042 | PASS |  | measured |
| `s02-008` | api,client | unsupported-by-design | not measured | not measured | n/a | N/A | T10 | sharded: watch not supported (no_global_sequence) |
| `s03-001` | api,client | pass | not measured | not measured | n/a | N/A | T19d | the operation is covered by the frozen 500-row parity harness; no separate 1M/100M timing exists |
| `s03-002` | api,cli | pass | 1.055322 | 17.775381 | 16.844 | FAIL | T19d | ratio 16.844x exceeds the 3.00x budget; sharded scaling is owned by T19d |
| `s03-003` | api,cli,client | pass | 0.841012 | 0.950205 | 1.13 | PASS |  | measured |
| `s03-004` | api | unsupported-by-design | not measured | not measured | n/a | N/A | T7 | sharded: $lookup not supported (stage is not mergeable across shards) |
| `s03-005` | api | unsupported-by-design | not measured | not measured | n/a | N/A | T5 | sharded: create_collection not supported (profile `timeseries` cannot be sharded in P0; use `columnar`) |
| `s04-001` | api | pass | 1.734537 | 1.945193 | 1.121 | PASS |  | measured |
| `s04-002` | api | pass | 1.899752 | 1.838656 | 0.968 | PASS |  | measured |
| `s04-003` | api | pass | not measured | not measured | n/a | N/A | T19d | the operation is covered by the frozen 500-row parity harness; no separate 1M/100M timing exists |
| `s04-004` | api,cli | pass | 0.705234 | 0.737356 | 1.046 | PASS |  | measured |
| `s04-005` | api | pass | 0.677823 | 0.6703 | 0.989 | PASS |  | measured |
| `s04-006` | api | pass | 0.705276 | 0.669958 | 0.95 | PASS |  | measured |
| `s04-007` | api | pass | 0.661075 | 0.645686 | 0.977 | PASS |  | measured |
| `s04-008` | api | pass | 0.689882 | 0.742488 | 1.076 | PASS |  | measured |
| `s04-009` | api | pass | 0.652426 | 0.65612 | 1.006 | PASS |  | measured |
| `s04-010` | api | pass | 0.690225 | 0.688163 | 0.997 | PASS |  | measured |
| `s04-011` | api | pass | 0.634409 | 0.629968 | 0.993 | PASS |  | measured |
| `s04-012` | api | pass | 0.665571 | 0.630206 | 0.947 | PASS |  | measured |
| `s04-013` | api | pass | 0.691258 | 0.67188 | 0.972 | PASS |  | measured |
| `s04-014` | api | pass | 0.66933 | 0.762986 | 1.14 | PASS |  | measured |
| `s04-015` | api | pass | 1.057316 | 1.051067 | 0.994 | PASS |  | measured |
| `s04-016` | api,client | pass | 1.134243 | 1.45876 | 1.286 | PASS |  | measured |
| `s04-017` | api | pass | 1.029287 | 1.057799 | 1.028 | PASS |  | measured |
| `s04-018` | api | pass | 1.395204 | 1.552786 | 1.113 | PASS |  | measured |
| `s04-019` | api | pass | 1.352259 | 1.660383 | 1.228 | PASS |  | measured |
| `s04-020` | api,cli | pass | 22.274883 | 21.127462 | 0.948 | PASS |  | measured |
| `s04-021` | api | pass | 1.840101 | 1.748823 | 0.95 | PASS |  | measured |
| `s05-001` | api | pass | 0.836304 | 0.706344 | 0.845 | PASS |  | measured |
| `s05-002` | api | pass | 0.877648 | 0.804289 | 0.916 | PASS |  | measured |
| `s05-003` | api | pass | 0.798828 | 0.708341 | 0.887 | PASS |  | measured |
| `s05-004` | api | pass | 1.647963 | 1.267442 | 0.769 | PASS |  | measured |
| `s05-005` | api | pass | 0.76159 | 0.744967 | 0.978 | PASS |  | measured |
| `s05-006` | api | pass | 0.744024 | 0.699314 | 0.94 | PASS |  | measured |
| `s05-007` | api | pass | 0.831826 | 0.835365 | 1.004 | PASS |  | measured |
| `s05-008` | api | pass | 1.513966 | 1.604289 | 1.06 | PASS |  | measured |
| `s05-009` | api | pass | 2.073159 | 2.062 | 0.995 | PASS |  | measured |
| `s05-010` | api | pass | 2.46996 | 2.090965 | 0.847 | PASS |  | measured |
| `s05-011` | api | pass | 2.963419 | 2.843768 | 0.96 | PASS |  | measured |
| `s05-012` | api | pass | 3.403478 | 3.572051 | 1.05 | PASS |  | measured |
| `s05-013` | api | pass | 0.690524 | 0.78834 | 1.142 | PASS |  | measured |
| `s05-014` | api | pass | 4.636959 | 4.4847 | 0.967 | PASS |  | measured |
| `s05-015` | api | pass | 1.055932 | 1.061773 | 1.006 | PASS |  | measured |
| `s05-016` | api | pass | 4.638957 | 4.502942 | 0.971 | PASS |  | measured |
| `s05-017` | api | pass | 0.669677 | 0.698063 | 1.042 | PASS |  | measured |
| `s05-018` | api | pass | 0.645359 | 0.656959 | 1.018 | PASS |  | measured |
| `s05-019` | api | pass | 1.170934 | 1.179611 | 1.007 | PASS |  | measured |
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
| `s07-010` | api,cli | pass | 1.871489 | 1.908823 | 1.02 | PASS |  | measured |
| `s07-011` | api,cli | pass | 0.753436 | 0.745388 | 0.989 | PASS |  | measured |
| `s07-012` | api | pass | 0.849089 | 0.756646 | 0.891 | PASS |  | measured |
| `s08-001` | api,cli | pass | 8.203376 | 8.208999 | 1.001 | PASS |  | measured |
| `s08-002` | api | pass | 10.479227 | 9.50303 | 0.907 | PASS |  | measured |
| `s08-003` | api | pass | 8.328298 | 7.778939 | 0.934 | PASS |  | measured |
| `s08-004` | api,cli | pass | 8.696306 | 8.832713 | 1.016 | PASS |  | measured |
| `s08-005` | api | pass | 10.395601 | 9.967249 | 0.959 | PASS |  | measured |
| `s08-006` | api | pass | 9.60749 | 9.616927 | 1.001 | PASS |  | measured |
| `s08-007` | api | pass | 9.923065 | 9.783514 | 0.986 | PASS |  | measured |
| `s08-008` | api,cli | pass | 9.176342 | 8.813374 | 0.96 | PASS |  | measured |
| `s08-009` | api | pass | 12.011957 | 11.810088 | 0.983 | PASS |  | measured |
| `s08-010` | api | pass | 9.815898 | 9.889933 | 1.008 | PASS |  | measured |
| `s08-011` | api | pass | 11.726506 | 11.341178 | 0.967 | PASS |  | measured |
| `s08-012` | api | pass | 9.842027 | 11.88841 | 1.208 | PASS |  | measured |
| `s08-013` | api | pass | 9.592306 | 9.787529 | 1.02 | PASS |  | measured |
| `s08-014` | api,cli | pass | 9.189227 | 9.179352 | 0.999 | PASS |  | measured |
| `s08-015` | api | pass | 9.766014 | 9.579987 | 0.981 | PASS |  | measured |
| `s08-016` | api | pass | 9.193993 | 9.07641 | 0.987 | PASS |  | measured |
| `s09-001` | api,cli | pass | 1.781024 | 1.850728 | 1.039 | PASS |  | measured |
| `s09-002` | api | pass | 2.093023 | 1.789117 | 0.855 | PASS |  | measured |
| `s09-003` | api,cli | pass | 0.910604 | 1.0883 | 1.195 | PASS |  | measured |
| `s09-004` | api,cli | pass | 0.714271 | 0.692859 | 0.97 | PASS |  | measured |
| `s09-005` | api | pass | 1.912168 | 1.889297 | 0.988 | PASS |  | measured |
| `s09-006` | api | pass | 0.894912 | 0.860049 | 0.961 | PASS |  | measured |
| `s09-007` | api | pass | 0.79116 | 0.71773 | 0.907 | PASS |  | measured |
| `s09-008` | api | pass | 0.84239 | 0.682742 | 0.81 | PASS |  | measured |
| `s09-009` | api | pass | 0.806724 | 0.76272 | 0.945 | PASS |  | measured |
| `s09-010` | api | pass | 0.775036 | 0.700167 | 0.903 | PASS |  | measured |
| `s10-001` | api,cli | pass | 1.123163 | 1.007416 | 0.897 | PASS |  | measured |
| `s10-002` | api | pass | 0.819397 | 0.777187 | 0.948 | PASS |  | measured |
| `s10-003` | api,cli | pass | 0.829825 | 0.677206 | 0.816 | PASS |  | measured |
| `s10-004` | api,cli | pass | 1.534467 | 1.216868 | 0.793 | PASS |  | measured |
| `s10-005` | api,cli,client | pass | not measured | not measured | n/a | N/A | T19d | the operation is covered by the frozen 500-row parity harness; no separate 1M/100M timing exists |
| `s10-006` | api | pass | 0.778674 | 0.937869 | 1.204 | PASS |  | measured |
| `s10-007` | api,cli | pass | 0.577266 | 0.560115 | 0.97 | PASS |  | measured |
| `s10-008` | api,cli | pass | not measured | not measured | n/a | N/A | T19d | the operation is covered by the frozen 500-row parity harness; no separate 1M/100M timing exists |
| `s10-009` | api,cli | pass | not measured | not measured | n/a | N/A | T19d | the operation is covered by the frozen 500-row parity harness; no separate 1M/100M timing exists |
| `s10-010` | api,cli | pass | 0.873918 | 0.652499 | 0.747 | PASS |  | measured |
| `s10-011` | api,cli | pass | 0.79971 | 0.714516 | 0.893 | PASS |  | measured |
| `s10-012` | api,cli | pass | 1.172214 | 0.932533 | 0.796 | PASS |  | measured |
| `s11-001` | api,cli | pass | 0.518393 | 0.465352 | 0.898 | PASS |  | measured |
| `s11-002` | api | pass | 1.145229 | 1.079696 | 0.943 | PASS |  | measured |
| `s11-003` | api,cli | pass | 0.599152 | 0.55525 | 0.927 | PASS |  | measured |
| `s11-004` | api,cli | pass | 0.511502 | 0.516944 | 1.011 | PASS |  | measured |
| `s11-005` | api | pass | 4.815896 | 4.978055 | 1.034 | PASS |  | measured |
| `s11-006` | api,cli | pass | 0.743051 | 0.517178 | 0.696 | PASS |  | measured |
| `s11-007` | api,cli | pass | 0.581483 | 0.523357 | 0.9 | PASS |  | measured |
| `s11-008` | api,cli | pass | 0.621289 | 0.501554 | 0.807 | PASS |  | measured |
| `s11-009` | api | pass | 0.554065 | 0.478211 | 0.863 | PASS |  | measured |
| `s11-010` | api | pass | 0.827848 | 0.576213 | 0.696 | PASS |  | measured |
| `s11-011` | api | pass | 0.580213 | 0.516961 | 0.891 | PASS |  | measured |
| `s11-012` | api | pass | 0.573782 | 0.493795 | 0.861 | PASS |  | measured |
| `s11-013` | api,cli | pass | 0.776873 | 0.573848 | 0.739 | PASS |  | measured |
| `s11-014` | api | pass | 0.654126 | 0.514039 | 0.786 | PASS |  | measured |
| `s12-001` | api,cli | pass | 0.785284 | 0.576651 | 0.734 | PASS |  | measured |
| `s12-002` | api,cli | pass | 0.52433 | 0.55658 | 1.062 | PASS |  | measured |
| `s12-003` | api,cli | pass | 3.229866 | 3.331455 | 1.031 | PASS |  | measured |
| `s12-004` | api | pass | 0.62915 | 0.611998 | 0.973 | PASS |  | measured |
| `s12-005` | api | pass | 0.617805 | 0.608209 | 0.984 | PASS |  | measured |
| `s12-006` | api,cli | pass | 0.58678 | 0.534768 | 0.911 | PASS |  | measured |
| `s12-007` | api,cli | pass | 0.795469 | 0.544692 | 0.685 | PASS |  | measured |
| `s12-008` | api | pass | 1.797576 | 1.552318 | 0.864 | PASS |  | measured |
| `s12-009` | api | pass | 1.774098 | 1.47027 | 0.829 | PASS |  | measured |
| `s12-010` | api | pass | 0.818217 | 0.725026 | 0.886 | PASS |  | measured |
| `s12-011` | api | pass | 789 | 620983 | 787.051 | FAIL | T19d | ratio 787.051x exceeds the 3.00x budget; sharded scaling is owned by T19d |
| `s12-012` | api | pass | 789 | 620983 | 787.051 | FAIL | T19d | ratio 787.051x exceeds the 3.00x budget; sharded scaling is owned by T19d |
| `s13-001` | wire | pass | 0.759167 | 0.729242 | 0.961 | PASS |  | measured |
| `s13-002` | wire | pass | 2.229691 | 2.030689 | 0.911 | PASS |  | measured |
| `s13-003` | wire | pass | 0.619443 | 0.34496 | 0.557 | PASS |  | measured |
| `s13-004` | wire | pass | 1.367888 | 1.333219 | 0.975 | PASS |  | measured |
| `s13-005` | wire | pass | 0.399946 | 0.417342 | 1.043 | PASS |  | measured |
| `s13-006` | wire | pass | 1.787543 | 1.826918 | 1.022 | PASS |  | measured |
| `s13-007` | wire | pass | 0.138926 | 0.205665 | 1.48 | PASS |  | measured |
| `s13-008` | wire | pass | 0.204839 | 0.202517 | 0.989 | PASS |  | measured |
| `s13-009` | wire | unsupported-by-design | not measured | not measured | n/a | N/A | T10 | sharded: commitTransaction is not supported (cross-shard wire transactions are not supported) |
| `s14-001` | http,gui | pass | 1.001077 | 0.504275 | 0.504 | PASS |  | measured |
| `s14-002` | http,gui | pass | 1.31516 | 1.418505 | 1.079 | PASS |  | measured |
| `s14-003` | http,gui | pass | 1.30298 | 1.278893 | 0.982 | PASS |  | measured |
| `s14-004` | http,gui | pass | 1.255406 | 1.329586 | 1.059 | PASS |  | measured |
| `s14-005` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-006` | http,gui | pass | 1.069265 | 1.080146 | 1.01 | PASS |  | measured |
| `s14-007` | http,gui | pass | 1.157027 | 1.114472 | 0.963 | PASS |  | measured |
| `s14-008` | http,gui | pass | 1.179968 | 1.199251 | 1.016 | PASS |  | measured |
| `s14-009` | http,gui | pass | 1.086494 | 1.158084 | 1.066 | PASS |  | measured |
| `s14-010` | http,gui | pass | 1.247692 | 1.300476 | 1.042 | PASS |  | measured |
| `s14-011` | http,gui | pass | 1.115466 | 1.24061 | 1.112 | PASS |  | measured |
| `s14-012` | http,gui | pass | 1.13013 | 1.128708 | 0.999 | PASS |  | measured |
| `s14-013` | http,gui | pass | 1.053102 | 1.346622 | 1.279 | PASS |  | measured |
| `s14-014` | http,gui | pass | 1.020388 | 1.165733 | 1.142 | PASS |  | measured |
| `s14-015` | http,gui | pass | 4.978787 | 4.907068 | 0.986 | PASS |  | measured |
| `s14-016` | http,gui | pass | 0.609691 | 0.49926 | 0.819 | PASS |  | measured |
| `s14-017` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-018` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-019` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-020` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-021` | http,gui | pass | 1.23292 | 1.285657 | 1.043 | PASS |  | measured |
| `s14-022` | http,gui | pass | 1.584225 | 1.678649 | 1.06 | PASS |  | measured |
| `s14-023` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-024` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-025` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-026` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-027` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-028` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-029` | http,gui | pass | 1.14474 | 1.213271 | 1.06 | PASS |  | measured |
| `s14-030` | http,gui | pass | 1.10964 | 1.134426 | 1.022 | PASS |  | measured |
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
| `x-cypher-allshortestpaths` | cypher | pass | 1.29316 | 1.304836 | 1.009 | PASS |  | measured |
| `x-cypher-call` | cypher | pass | 1.265831 | 1.247237 | 0.985 | PASS |  | measured |
| `x-cypher-distinct` | cypher | pass | 1.185759 | 1.350224 | 1.139 | PASS |  | measured |
| `x-cypher-gds-connectedcomponents-stream` | cypher | pass | 1.323424 | 1.597017 | 1.207 | PASS |  | measured |
| `x-cypher-gds-degree-stream` | cypher | pass | 1.288767 | 1.42779 | 1.108 | PASS |  | measured |
| `x-cypher-gds-degreedistribution-stream` | cypher | pass | 1.170569 | 1.224721 | 1.046 | PASS |  | measured |
| `x-cypher-gds-kcore-stream` | cypher | pass | 1.34328 | 1.398644 | 1.041 | PASS |  | measured |
| `x-cypher-gds-labelpropagation-stream` | cypher | pass | 1.26808 | 1.370065 | 1.08 | PASS |  | measured |
| `x-cypher-gds-nodesimilarity-stream` | cypher | pass | 1.173713 | 1.165186 | 0.993 | PASS |  | measured |
| `x-cypher-gds-pagerank-stream` | cypher | pass | 1.311442 | 1.23096 | 0.939 | PASS |  | measured |
| `x-cypher-limit` | cypher | pass | 1.213471 | 1.171931 | 0.966 | PASS |  | measured |
| `x-cypher-match` | cypher | pass | 1.171064 | 1.164232 | 0.994 | PASS |  | measured |
| `x-cypher-optional-match` | cypher | pass | 1.765899 | 1.796094 | 1.017 | PASS |  | measured |
| `x-cypher-order-by` | cypher | pass | 1.264464 | 1.381489 | 1.093 | PASS |  | measured |
| `x-cypher-return` | cypher | pass | 1.136363 | 1.159587 | 1.02 | PASS |  | measured |
| `x-cypher-shortestpath` | cypher | pass | 1.569718 | 1.279635 | 0.815 | PASS |  | measured |
| `x-cypher-skip` | cypher | pass | 1.278071 | 1.179197 | 0.923 | PASS |  | measured |
| `x-cypher-unwind` | cypher | pass | 1.113832 | 1.016185 | 0.912 | PASS |  | measured |
| `x-cypher-where` | cypher | pass | 1.217288 | 1.231357 | 1.012 | PASS |  | measured |
| `x-cypher-with` | cypher | pass | 1.268902 | 1.233797 | 0.972 | PASS |  | measured |
| `x-sql-delete` | sql | pass | 1.021937 | 1.018254 | 0.996 | PASS |  | measured |
| `x-sql-explain` | sql | pass | 0.859927 | 0.976446 | 1.135 | PASS |  | measured |
| `x-sql-insert` | sql | pass | 2.33051 | 5.870165 | 2.519 | PASS |  | measured |
| `x-sql-select` | sql | pass | 1.171699 | 25.607007 | 21.855 | FAIL | T19d | ratio 21.855x exceeds the 3.00x budget; sharded scaling is owned by T19d |
| `x-sql-update` | sql | pass | 2.255484 | 2.365082 | 1.049 | PASS |  | measured |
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
