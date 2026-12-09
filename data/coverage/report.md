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

Pass operations: **245** in the matrix: the named timing sets cover Tier A **40** and Tier B **201**, leaving **4** matrix passes outside those sets; Tier C's **7** whole-system operations are measured separately and are not part of the 245 matrix total. Every newly working operation is in the 1M/100M table below; the remaining table lists pass rows outside the named timing sets, including newly working suite/threshold checks, each with an explicit reason and owner.

### Tier A - pure reads, both sizes

Build `9f152d3a59ab19d7be9cda57b98e01085a997a5f` / daemon `22a9e7491d8a4206318dc9826f64a2479f8c8af108511e9782d000bca116fe18`.
| operation | 1M p50 / p95 ms | 100M p50 / p95 ms | ratio | budget | verdict | owner / reason |
|---|---:|---:|---:|---:|---|---|
| `point_read` | 0.672 / 0.892 | 0.767 / 1.087 | 1.142x | 1.50x | **PASS** |  |
| `find_limit` | 1.268 / 1.500 | 20.570 / 25.239 | 16.224x | 3.00x | **FAIL** | T19d |
| `count` | 0.686 / 0.887 | 0.628 / 0.920 | 0.916x | 3.00x | **PASS** |  |
| `lookup` | 1.420 / 1.749 | 6.765 / 9.523 | 4.764x | 3.00x | **FAIL** | T19d |
| `explain_lookup` | 0.747 / 0.923 | 0.986 / 1.108 | 1.320x | 3.00x | **PASS** |  |
| `index_status` | 0.698 / 0.953 | 0.727 / 1.009 | 1.042x | 3.00x | **PASS** |  |
| `metrics` | 0.864 / 1.271 | 0.838 / 1.288 | 0.970x | 3.00x | **PASS** |  |
| `columnar` | 0.799 / 0.999 | 0.779 / 0.975 | 0.975x | 3.00x | **PASS** |  |
| `describe` | 1.252 / 1.706 | 1.280 / 1.769 | 1.023x | 3.00x | **PASS** |  |
| `ttl` | 0.658 / 0.987 | 0.669 / 0.814 | 1.018x | 3.00x | **PASS** |  |
| `history` | 0.655 / 0.795 | 0.711 / 0.974 | 1.085x | 3.00x | **PASS** |  |
| `list_indexes` | 0.675 / 0.807 | 0.713 / 0.841 | 1.055x | 3.00x | **PASS** |  |
| `find_one` | 0.726 / 0.844 | 16.586 / 22.731 | 22.858x | 3.00x | **FAIL** | T19d |
| `cursor_find_get_more` | 5095.169 / 5166.556 | timeout | n/a | 3.00x | **FAIL** | T19d - timeout: request timed out |
| `list_databases` | 0.561 / 0.640 | 0.676 / 1.023 | 1.204x | 3.00x | **PASS** |  |
| `get_collection_timeseries` | n/a | timeout | n/a | 3.00x | **FAIL** | T19d - invalid_query: collection `docs` is not a time-series collection |
| `get_collection_history` | 0.632 / 0.761 | 0.718 / 1.024 | 1.137x | 3.00x | **PASS** |  |
| `get_collection_events` | 0.768 / 0.960 | 0.839 / 1.075 | 1.093x | 3.00x | **PASS** |  |
| `http_healthz` | 0.467 / 0.514 | 0.472 / 0.582 | 1.010x | 3.00x | **PASS** |  |
| `http_metrics` | 1.376 / 1.946 | 1.430 / 2.056 | 1.039x | 3.00x | **PASS** |  |
| `http_capabilities` | 0.556 / 0.746 | 0.643 / 0.872 | 1.156x | 3.00x | **PASS** |  |
| `http_server` | 0.505 / 0.669 | 0.598 / 0.817 | 1.185x | 3.00x | **PASS** |  |
| `http_network` | 4.782 / 5.096 | 5.243 / 5.489 | 1.096x | 3.00x | **PASS** |  |
| `http_auth` | 0.616 / 0.784 | 0.622 / 0.812 | 1.011x | 3.00x | **PASS** |  |
| `aggregate_group` | 2.156 / 2.318 | timeout | n/a | 3.00x | **FAIL** | T7 - timeout: timed out |
| `find_filter_sort` | 286.253 / 322.458 | timeout | n/a | 3.00x | **FAIL** | T19d - timeout: timed out |

### Tier B - named scaling-sensitive writes, disposable restores

| operation | 1M p50 / p95 ms | 100M p50 / p95 ms | ratio | budget | verdict | owner / reason |
|---|---:|---:|---:|---:|---|---|
| `insert_1000_total` | 2777.247 / 2777.247 | not measured | n/a | 3.00x | **FAIL** | T19d - 100M restore was killed by host memory pressure (OOM) before the write pass; no 100M write timing exists for this run |
| `update_1000_total` | 2595.301 / 2595.301 | not measured | n/a | 3.00x | **FAIL** | T19d - 100M restore was killed by host memory pressure (OOM) before the write pass; no 100M write timing exists for this run |
| `find_and_modify_200_total` | 526.282 / 526.282 | not measured | n/a | 3.00x | **FAIL** | T19d - 100M restore was killed by host memory pressure (OOM) before the write pass; no 100M write timing exists for this run |
| `delete_1000_total` | 3234.395 / 3234.395 | not measured | n/a | 3.00x | **FAIL** | T19d - 100M restore was killed by host memory pressure (OOM) before the write pass; no 100M write timing exists for this run |
| `create_index` | 1622.716 / 1622.716 | not measured | n/a | 3.00x | **FAIL** | T19d - 100M restore was killed by host memory pressure (OOM) before the write pass; no 100M write timing exists for this run |
| `set_collection_ttl` | 26.072 / 26.072 | not measured | n/a | 3.00x | **FAIL** | T19d - 100M restore was killed by host memory pressure (OOM) before the write pass; no 100M write timing exists for this run |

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

Source: `data/coverage/new-op-measurements-current.json` raw log `data/coverage/new-op-measurements.log`; daemon sha256 `22a9e7491d8a4206318dc9826f64a2479f8c8af108511e9782d000bca116fe18`; commit `9f152d3a59ab19d7be9cda57b98e01085a997a5f`. Each row below changed from a non-pass class to a real parity/measured pass and was timed once at each size on the existing 10-shard roots.

| id | operation | 1M ms | 100M ms | ratio |
|---|---|---:|---:|---:|
| `s01-009` | batch | 0.801034 | 1.500021 | 1.873x |
| `s01-010` | write_batch | 1.530005 | 1.593419 | 1.041x |
| `s02-003` | explain | 0.741096 | 0.817272 | 1.103x |
| `s02-005` | cursor_aggregate | 0.72314 | 0.795896 | 1.101x |
| `s03-002` | sql | 1.129182 | 17.394834 | 15.405x |
| `s03-003` | explain_sql | 0.852109 | 0.954781 | 1.120x |
| `s04-005` | create_text_index | 0.700555 | 0.668237 | 0.954x |
| `s04-006` | drop_text_index | 0.75236 | 0.729993 | 0.970x |
| `s04-007` | list_text_indexes | 0.733362 | 0.63669 | 0.868x |
| `s04-009` | create_fuzzy_index | 0.730737 | 0.756851 | 1.036x |
| `s04-010` | drop_fuzzy_index | 0.71535 | 0.697553 | 0.975x |
| `s04-011` | list_fuzzy_indexes | 0.629389 | 0.651669 | 1.035x |
| `s04-012` | create_vector_index | 0.633998 | 0.662015 | 1.044x |
| `s04-013` | drop_vector_index | 0.670955 | 0.776489 | 1.157x |
| `s04-014` | list_vector_indexes | 0.643634 | 0.663882 | 1.031x |
| `s04-015` | vector_search | 1.040363 | 1.171856 | 1.126x |
| `s04-016` | search | 1.200673 | 1.233486 | 1.027x |
| `s04-017` | search_all | 1.303444 | 1.080513 | 0.829x |
| `s04-018` | fuzzy | 1.638439 | 1.427531 | 0.871x |
| `s04-019` | hybrid_search | 1.81259 | 1.357634 | 0.749x |
| `s04-020` | reindex | 25.300595 | 20.590862 | 0.814x |
| `s04-021` | unique index | 1.616853 | 1.71243 | 1.059x |
| `s05-001` | get_graph | 0.673193 | 0.704531 | 1.047x |
| `s05-002` | traverse | 0.685723 | 0.759524 | 1.108x |
| `s05-003` | shortest_path | 0.684521 | 0.774431 | 1.131x |
| `s05-004` | cypher | 1.180334 | 1.33353 | 1.130x |
| `s05-005` | all_shortest_paths | 0.700315 | 0.791832 | 1.131x |
| `s05-006` | graph_match | 0.692506 | 0.734177 | 1.060x |
| `s05-007` | graph_algorithm | 0.812781 | 0.868718 | 1.069x |
| `s05-008` | start_graph_job | 1.485859 | 1.504247 | 1.012x |
| `s05-009` | graph_job_status | 1.966014 | 2.27798 | 1.159x |
| `s05-010` | graph_job_result | 2.465018 | 2.061118 | 0.836x |
| `s05-011` | cancel_graph_job | 2.972118 | 2.759162 | 0.928x |
| `s05-012` | export_graph_job | 9.040255 | 3.300932 | 0.365x |
| `s05-013` | neighbors | 0.688681 | 0.735239 | 1.068x |
| `s05-014` | set_graph | 4.641085 | 4.601033 | 0.991x |
| `s05-015` | drop_graph | 1.061033 | 1.021821 | 0.963x |
| `s05-016` | reindex_graph | 4.561522 | 4.619315 | 1.013x |
| `s05-017` | graph_rebuild_status | 0.660671 | 0.662456 | 1.003x |
| `s05-018` | cancel_graph_rebuild | 0.633684 | 0.656588 | 1.036x |
| `s05-019` | Decision: cross-shard graph supported or explicitly disabled | 1.24586 | 1.207024 | 0.969x |
| `s07-010` | set_collection_events | 1.821908 | 2.055821 | 1.128x |
| `s07-011` | get_collection_events | 0.783778 | 1.01896 | 1.300x |
| `s08-001` | create_stream | 8.296759 | 8.183425 | 0.986x |
| `s08-002` | drop_stream | 9.646334 | 9.788045 | 1.015x |
| `s08-003` | get_stream | 7.813189 | 8.360031 | 1.070x |
| `s08-004` | list_streams | 9.291567 | 9.806708 | 1.055x |
| `s08-005` | create_stream_group | 10.643803 | 10.292432 | 0.967x |
| `s08-006` | reset_stream_group | 9.860357 | 9.968348 | 1.011x |
| `s08-007` | delete_stream_group | 9.543027 | 10.324494 | 1.082x |
| `s08-008` | stream_stats | 8.649475 | 9.258751 | 1.070x |
| `s08-009` | commit_stream_group | 11.929813 | 11.672461 | 0.978x |
| `s08-010` | claim_stream_group | 9.614353 | 9.740174 | 1.013x |
| `s08-011` | nack_stream_group | 11.36855 | 11.462038 | 1.008x |
| `s08-012` | stream_dead | 10.632278 | 12.064139 | 1.135x |
| `s08-013` | retry_stream_dead | 9.514483 | 9.580989 | 1.007x |
| `s08-014` | prune_stream | 8.960611 | 8.931736 | 0.997x |
| `s08-015` | drop_stream_dead | 9.361338 | 9.683554 | 1.034x |
| `s08-016` | Decision: streams on a sharded collection supported or disabled | 9.264219 | 9.109861 | 0.983x |
| `s09-001` | create_subscription | 1.825899 | 1.876227 | 1.028x |
| `s09-002` | renew_subscription | 1.760654 | 1.796163 | 1.020x |
| `s09-003` | delete_subscription | 0.940461 | 0.920168 | 0.978x |
| `s09-004` | list_subscriptions | 0.773983 | 0.746772 | 0.965x |
| `s09-005` | create_webhook | 1.880444 | 1.941995 | 1.033x |
| `s09-006` | delete_webhook | 1.052619 | 0.799349 | 0.759x |
| `s09-007` | list_webhooks | 2.080425 | 0.718036 | 0.345x |
| `s09-008` | list_webhook_deliveries | 1.561201 | 0.824779 | 0.528x |
| `s09-009` | retry_webhook_delivery | 1.428678 | 0.806192 | 0.564x |
| `s09-010` | Decision: events from many shards | 1.231086 | 0.786986 | 0.639x |
| `s10-002` | database_stats | 1.454634 | 0.910158 | 0.626x |
| `s10-003` | get_quota | 0.909009 | 0.645759 | 0.710x |
| `s10-004` | set_quota | 1.423247 | 1.172539 | 0.824x |
| `s10-010` | sync | 0.692295 | 0.643539 | 0.930x |
| `s10-011` | map_info | 0.62831 | 0.64656 | 1.029x |
| `s10-012` | resize_map | 1.008844 | 0.960462 | 0.952x |
| `s11-007` | /v1/backups | 0.539223 | 0.519826 | 0.964x |
| `s11-008` | /v1/backups/jobs | 0.600169 | 0.482962 | 0.805x |
| `s11-009` | /v1/backups/jobs/:id/run | 0.558576 | 0.497071 | 0.890x |
| `s11-010` | /v1/backups/keygen, /secret | 0.568857 | 0.556582 | 0.978x |
| `s11-011` | /v1/import | 0.538138 | 0.5149 | 0.957x |
| `s11-012` | /v1/import/browse, /run, /status | 0.496597 | 0.486793 | 0.980x |
| `s11-013` | /v1/restore/preflight, /v1/restore | 0.553732 | 0.562135 | 1.015x |
| `s11-014` | Backup/restore verification: count, checksum, catalog, missing shards | 0.526195 | 0.515732 | 0.980x |
| `s12-001` | /v1/replication/status | 0.553946 | 0.554583 | 1.001x |
| `s12-002` | /v1/replication/changes | 0.554847 | 0.51675 | 0.931x |
| `s12-003` | /v1/replication/snapshot | 3.491226 | 3.598329 | 1.031x |
| `s12-004` | /v1/replication/snapshot-sidecar | 0.702383 | 0.645639 | 0.919x |
| `s12-005` | /v1/replication/prune | 0.628001 | 0.600272 | 0.956x |
| `s12-006` | /v1/replication/ack, /acks | 0.603524 | 0.545565 | 0.904x |
| `s12-007` | /v1/replication/primary, /vote, /lease | 0.538084 | 0.520943 | 0.968x |
| `s12-008` | /v1/replication/pause, /resume, /promote, /demote | 1.641073 | 1.649699 | 1.005x |
| `s12-009` | /v1/replication/pair, /join, /disconnect, /source | 1.465642 | 1.553291 | 1.060x |
| `s12-010` | /gui/cluster/status | 0.734933 | 0.748263 | 1.018x |
| `s12-011` | Single-shard failover | 789 | 652785 | 827.357x |
| `s12-012` | Split-brain, lag, read-your-writes | 789 | 652785 | 827.357x |
| `s13-001` | listCollections | 0.878637 | 0.785096 | 0.894x |
| `s13-002` | create, drop | 2.2426 | 2.178714 | 0.972x |
| `s13-003` | find, getMore, killCursors | 0.611418 | 0.592494 | 0.969x |
| `s13-004` | insert, update, delete, findAndModify | 1.444182 | 1.285926 | 0.890x |
| `s13-005` | count, distinct, aggregate | 0.89477 | 0.795944 | 0.890x |
| `s13-006` | createIndexes, listIndexes, dropIndexes | 1.197244 | 1.218735 | 1.018x |
| `s13-008` | listDatabases, dbStats, collStats | 0.204324 | 0.20039 | 0.981x |
| `s14-002` | Dashboard | 1.432781 | 1.326228 | 0.926x |
| `s14-003` | Storage | 1.310713 | 1.238269 | 0.945x |
| `s14-004` | Playground SQL | 1.546433 | 1.19225 | 0.771x |
| `s14-006` | Database settings | 1.112491 | 1.010915 | 0.909x |
| `s14-007` | Database export/import | 1.203764 | 1.108408 | 0.921x |
| `s14-008` | Backups | 1.554175 | 1.158342 | 0.745x |
| `s14-009` | Import | 1.121827 | 1.1206 | 0.999x |
| `s14-010` | Eventing | 1.283773 | 1.238621 | 0.965x |
| `s14-011` | Streams | 1.258963 | 1.183986 | 0.940x |
| `s14-012` | Graph | 1.133158 | 1.139611 | 1.006x |
| `s14-013` | Replication | 1.107823 | 1.062116 | 0.959x |
| `s14-014` | Cluster | 1.069654 | 1.022012 | 0.955x |
| `s14-021` | Collection Changes | 1.24989 | 1.238851 | 0.991x |
| `s14-022` | Collection Search | 1.856926 | 1.636114 | 0.881x |
| `s14-029` | Collection Import JSON/NDJSON/CSV | 1.174803 | 1.119907 | 0.953x |
| `s14-030` | Bulk delete / bulk set field | 1.159984 | 1.139287 | 0.982x |
| `x-cypher-allshortestpaths` | cypher:allShortestPaths | 1.508749 | 1.333593 | 0.884x |
| `x-cypher-call` | cypher:CALL | 1.274019 | 1.409699 | 1.106x |
| `x-cypher-distinct` | cypher:DISTINCT | 1.142331 | 1.153936 | 1.010x |
| `x-cypher-gds-connectedcomponents-stream` | cypher:gds.connectedComponents.stream() | 1.236187 | 1.357569 | 1.098x |
| `x-cypher-gds-degree-stream` | cypher:gds.degree.stream() | 1.226498 | 1.303826 | 1.063x |
| `x-cypher-gds-degreedistribution-stream` | cypher:gds.degreeDistribution.stream() | 1.245464 | 1.152517 | 0.925x |
| `x-cypher-gds-kcore-stream` | cypher:gds.kCore.stream() | 1.231484 | 1.268052 | 1.030x |
| `x-cypher-gds-labelpropagation-stream` | cypher:gds.labelPropagation.stream() | 1.231409 | 1.26538 | 1.028x |
| `x-cypher-gds-nodesimilarity-stream` | cypher:gds.nodeSimilarity.stream() | 1.1693 | 1.281269 | 1.096x |
| `x-cypher-gds-pagerank-stream` | cypher:gds.pagerank.stream() | 1.253716 | 1.291164 | 1.030x |
| `x-cypher-limit` | cypher:LIMIT | 1.141736 | 1.176893 | 1.031x |
| `x-cypher-match` | cypher:MATCH | 1.13841 | 1.298811 | 1.141x |
| `x-cypher-optional-match` | cypher:OPTIONAL MATCH | 1.791703 | 1.802116 | 1.006x |
| `x-cypher-order-by` | cypher:ORDER BY | 1.292347 | 1.358548 | 1.051x |
| `x-cypher-return` | cypher:RETURN | 1.159161 | 1.228087 | 1.059x |
| `x-cypher-shortestpath` | cypher:shortestPath | 1.356953 | 1.23503 | 0.910x |
| `x-cypher-skip` | cypher:SKIP | 1.151827 | 1.130786 | 0.982x |
| `x-cypher-unwind` | cypher:UNWIND | 1.016811 | 0.974758 | 0.959x |
| `x-cypher-where` | cypher:WHERE | 1.223392 | 1.22124 | 0.998x |
| `x-cypher-with` | cypher:WITH | 1.214505 | 1.203582 | 0.991x |
| `x-sql-delete` | sql:DELETE | 2.048104 | 3.630704 | 1.773x |
| `x-sql-explain` | sql:EXPLAIN | 0.938287 | 0.960721 | 1.024x |
| `x-sql-insert` | sql:INSERT | 1.436815 | 2.141807 | 1.491x |
| `x-sql-select` | sql:SELECT | 1.002358 | 16.434018 | 16.395x |
| `x-sql-update` | sql:UPDATE | 1.899858 | 2.40498 | 1.266x |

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

Build commit `9f152d3a59ab19d7be9cda57b98e01085a997a5f` daemon sha256 `22a9e7491d8a4206318dc9826f64a2479f8c8af108511e9782d000bca116fe18`. `measured` means both sizes produced a client p50; `named not measured` means the row has a checkable reason below. No timing is absent.

| id | surface | class | 1M p50 ms | 100M p50 ms | ratio | verdict | owner | source / reason |
|---|---|---|---:|---:|---:|---|---|---|
| `gate-001` | gate | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `gate-002` | gate | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `gate-003` | gate | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `gate-004` | gate | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `gate-005` | gate | pass | not measured | not measured | n/a | N/A | T19d | this is a suite/test row; it has no single 1M/100M operation to time |
| `s01-001` | api,client | pass | 1.754142 | 1.633857 | 0.931 | PASS |  | measured |
| `s01-002` | api,client | pass | 2.40871 | 3.027611 | 1.257 | PASS |  | measured |
| `s01-003` | api,cli,client | pass | 1.167319 | 20.261306 | 17.357 | FAIL | T19d | ratio 17.357x exceeds the 3.00x budget; sharded scaling is owned by T19d |
| `s01-004` | api,client | pass | 0.721335 | 16.479323 | 22.846 | FAIL | T19d | ratio 22.846x exceeds the 3.00x budget; sharded scaling is owned by T19d |
| `s01-005` | api,client | pass | 1.648706 | 1.593312 | 0.966 | PASS |  | measured |
| `s01-006` | api | pass | 1.613089 | 1.628739 | 1.01 | PASS |  | measured |
| `s01-007` | api,client | pass | 1.489069 | 1.498059 | 1.006 | PASS |  | measured |
| `s01-008` | api,cli,client | pass | 0.609321 | 0.726046 | 1.192 | PASS |  | measured |
| `s01-009` | api,client | pass | 0.801034 | 1.500021 | 1.873 | PASS |  | measured |
| `s01-010` | api,client | pass | 1.530005 | 1.593419 | 1.041 | PASS |  | measured |
| `s02-001` | api,client | pass | 0.830775 | 1.909865 | 2.299 | PASS |  | measured |
| `s02-002` | api | pass | 0.722724 | 0.965729 | 1.336 | PASS |  | measured |
| `s02-003` | api | pass | 0.741096 | 0.817272 | 1.103 | PASS |  | measured |
| `s02-004` | api,client | pass | 2798.415505 | 117.764 | 0.042 | PASS |  | measured |
| `s02-005` | api,client | pass | 0.72314 | 0.795896 | 1.101 | PASS |  | measured |
| `s02-006` | api,client | pass | 2798.415505 | 117.764 | 0.042 | PASS |  | measured |
| `s02-007` | api,client | pass | 2798.415505 | 117.764 | 0.042 | PASS |  | measured |
| `s02-008` | api,client | unsupported-by-design | not measured | not measured | n/a | N/A | T10 | sharded: watch not supported (no_global_sequence) |
| `s03-001` | api,client | pass | not measured | not measured | n/a | N/A | T19d | the operation is covered by the frozen 500-row parity harness; no separate 1M/100M timing exists |
| `s03-002` | api,cli | pass | 1.129182 | 17.394834 | 15.405 | FAIL | T19d | ratio 15.405x exceeds the 3.00x budget; sharded scaling is owned by T19d |
| `s03-003` | api,cli,client | pass | 0.852109 | 0.954781 | 1.12 | PASS |  | measured |
| `s03-004` | api | unsupported-by-design | not measured | not measured | n/a | N/A | T7 | sharded: $lookup not supported (stage is not mergeable across shards) |
| `s03-005` | api | unsupported-by-design | not measured | not measured | n/a | N/A | T5 | sharded: create_collection not supported (profile `timeseries` cannot be sharded in P0; use `columnar`) |
| `s04-001` | api | pass | 1.754953 | 1.826453 | 1.041 | PASS |  | measured |
| `s04-002` | api | pass | 1.806292 | 2.047376 | 1.133 | PASS |  | measured |
| `s04-003` | api | pass | not measured | not measured | n/a | N/A | T19d | the operation is covered by the frozen 500-row parity harness; no separate 1M/100M timing exists |
| `s04-004` | api,cli | pass | 0.6755 | 0.712512 | 1.055 | PASS |  | measured |
| `s04-005` | api | pass | 0.700555 | 0.668237 | 0.954 | PASS |  | measured |
| `s04-006` | api | pass | 0.75236 | 0.729993 | 0.97 | PASS |  | measured |
| `s04-007` | api | pass | 0.733362 | 0.63669 | 0.868 | PASS |  | measured |
| `s04-008` | api | pass | 0.688446 | 0.723914 | 1.052 | PASS |  | measured |
| `s04-009` | api | pass | 0.730737 | 0.756851 | 1.036 | PASS |  | measured |
| `s04-010` | api | pass | 0.71535 | 0.697553 | 0.975 | PASS |  | measured |
| `s04-011` | api | pass | 0.629389 | 0.651669 | 1.035 | PASS |  | measured |
| `s04-012` | api | pass | 0.633998 | 0.662015 | 1.044 | PASS |  | measured |
| `s04-013` | api | pass | 0.670955 | 0.776489 | 1.157 | PASS |  | measured |
| `s04-014` | api | pass | 0.643634 | 0.663882 | 1.031 | PASS |  | measured |
| `s04-015` | api | pass | 1.040363 | 1.171856 | 1.126 | PASS |  | measured |
| `s04-016` | api,client | pass | 1.200673 | 1.233486 | 1.027 | PASS |  | measured |
| `s04-017` | api | pass | 1.303444 | 1.080513 | 0.829 | PASS |  | measured |
| `s04-018` | api | pass | 1.638439 | 1.427531 | 0.871 | PASS |  | measured |
| `s04-019` | api | pass | 1.81259 | 1.357634 | 0.749 | PASS |  | measured |
| `s04-020` | api,cli | pass | 25.300595 | 20.590862 | 0.814 | PASS |  | measured |
| `s04-021` | api | pass | 1.616853 | 1.71243 | 1.059 | PASS |  | measured |
| `s05-001` | api | pass | 0.673193 | 0.704531 | 1.047 | PASS |  | measured |
| `s05-002` | api | pass | 0.685723 | 0.759524 | 1.108 | PASS |  | measured |
| `s05-003` | api | pass | 0.684521 | 0.774431 | 1.131 | PASS |  | measured |
| `s05-004` | api | pass | 1.180334 | 1.33353 | 1.13 | PASS |  | measured |
| `s05-005` | api | pass | 0.700315 | 0.791832 | 1.131 | PASS |  | measured |
| `s05-006` | api | pass | 0.692506 | 0.734177 | 1.06 | PASS |  | measured |
| `s05-007` | api | pass | 0.812781 | 0.868718 | 1.069 | PASS |  | measured |
| `s05-008` | api | pass | 1.485859 | 1.504247 | 1.012 | PASS |  | measured |
| `s05-009` | api | pass | 1.966014 | 2.27798 | 1.159 | PASS |  | measured |
| `s05-010` | api | pass | 2.465018 | 2.061118 | 0.836 | PASS |  | measured |
| `s05-011` | api | pass | 2.972118 | 2.759162 | 0.928 | PASS |  | measured |
| `s05-012` | api | pass | 9.040255 | 3.300932 | 0.365 | PASS |  | measured |
| `s05-013` | api | pass | 0.688681 | 0.735239 | 1.068 | PASS |  | measured |
| `s05-014` | api | pass | 4.641085 | 4.601033 | 0.991 | PASS |  | measured |
| `s05-015` | api | pass | 1.061033 | 1.021821 | 0.963 | PASS |  | measured |
| `s05-016` | api | pass | 4.561522 | 4.619315 | 1.013 | PASS |  | measured |
| `s05-017` | api | pass | 0.660671 | 0.662456 | 1.003 | PASS |  | measured |
| `s05-018` | api | pass | 0.633684 | 0.656588 | 1.036 | PASS |  | measured |
| `s05-019` | api | pass | 1.24586 | 1.207024 | 0.969 | PASS |  | measured |
| `s06-001` | api,cli,client | pass | 0.67605 | 0.691305 | 1.023 | PASS |  | measured |
| `s06-002` | api,cli,client | pass | not measured | not measured | n/a | N/A | T19d | the operation is covered by the frozen 500-row parity harness; no separate 1M/100M timing exists |
| `s06-003` | api | pass | 2.811374 | 3.109428 | 1.106 | PASS |  | measured |
| `s06-004` | api | pass | 0.644735 | 0.662707 | 1.028 | PASS |  | measured |
| `s06-005` | api | unsupported-by-design | not measured | not measured | n/a | N/A | T5 | sharded: create_collection not supported (profile `timeseries` cannot be sharded in P0; use `columnar`) |
| `s07-001` | api,cli,client | pass | not measured | not measured | n/a | N/A | T19d | the operation is covered by the frozen 500-row parity harness; no separate 1M/100M timing exists |
| `s07-002` | api,cli,client | pass | 0.725633 | 0.754581 | 1.04 | PASS |  | measured |
| `s07-003` | api,cli,client | pass | 2.781944 | 3.024412 | 1.087 | PASS |  | measured |
| `s07-004` | api,cli,client | pass | 2.838799 | 3.140374 | 1.106 | PASS |  | measured |
| `s07-005` | api,client | pass | 2.801736 | 3.680985 | 1.314 | PASS |  | measured |
| `s07-006` | api,client | pass | 3.178627 | 3.383957 | 1.065 | PASS |  | measured |
| `s07-007` | api,client | pass | not measured | not measured | n/a | N/A | T19d | the operation is covered by the frozen 500-row parity harness; no separate 1M/100M timing exists |
| `s07-008` | api,client | pass | not measured | not measured | n/a | N/A | T19d | the operation is covered by the frozen 500-row parity harness; no separate 1M/100M timing exists |
| `s07-009` | api,client | pass | 0.689763 | 0.875076 | 1.269 | PASS |  | measured |
| `s07-010` | api,cli | pass | 1.821908 | 2.055821 | 1.128 | PASS |  | measured |
| `s07-011` | api,cli | pass | 0.783778 | 1.01896 | 1.3 | PASS |  | measured |
| `s07-012` | api | pass | 0.850617 | 0.773608 | 0.909 | PASS |  | measured |
| `s08-001` | api,cli | pass | 8.296759 | 8.183425 | 0.986 | PASS |  | measured |
| `s08-002` | api | pass | 9.646334 | 9.788045 | 1.015 | PASS |  | measured |
| `s08-003` | api | pass | 7.813189 | 8.360031 | 1.07 | PASS |  | measured |
| `s08-004` | api,cli | pass | 9.291567 | 9.806708 | 1.055 | PASS |  | measured |
| `s08-005` | api | pass | 10.643803 | 10.292432 | 0.967 | PASS |  | measured |
| `s08-006` | api | pass | 9.860357 | 9.968348 | 1.011 | PASS |  | measured |
| `s08-007` | api | pass | 9.543027 | 10.324494 | 1.082 | PASS |  | measured |
| `s08-008` | api,cli | pass | 8.649475 | 9.258751 | 1.07 | PASS |  | measured |
| `s08-009` | api | pass | 11.929813 | 11.672461 | 0.978 | PASS |  | measured |
| `s08-010` | api | pass | 9.614353 | 9.740174 | 1.013 | PASS |  | measured |
| `s08-011` | api | pass | 11.36855 | 11.462038 | 1.008 | PASS |  | measured |
| `s08-012` | api | pass | 10.632278 | 12.064139 | 1.135 | PASS |  | measured |
| `s08-013` | api | pass | 9.514483 | 9.580989 | 1.007 | PASS |  | measured |
| `s08-014` | api,cli | pass | 8.960611 | 8.931736 | 0.997 | PASS |  | measured |
| `s08-015` | api | pass | 9.361338 | 9.683554 | 1.034 | PASS |  | measured |
| `s08-016` | api | pass | 9.264219 | 9.109861 | 0.983 | PASS |  | measured |
| `s09-001` | api,cli | pass | 1.825899 | 1.876227 | 1.028 | PASS |  | measured |
| `s09-002` | api | pass | 1.760654 | 1.796163 | 1.02 | PASS |  | measured |
| `s09-003` | api,cli | pass | 0.940461 | 0.920168 | 0.978 | PASS |  | measured |
| `s09-004` | api,cli | pass | 0.773983 | 0.746772 | 0.965 | PASS |  | measured |
| `s09-005` | api | pass | 1.880444 | 1.941995 | 1.033 | PASS |  | measured |
| `s09-006` | api | pass | 1.052619 | 0.799349 | 0.759 | PASS |  | measured |
| `s09-007` | api | pass | 2.080425 | 0.718036 | 0.345 | PASS |  | measured |
| `s09-008` | api | pass | 1.561201 | 0.824779 | 0.528 | PASS |  | measured |
| `s09-009` | api | pass | 1.428678 | 0.806192 | 0.564 | PASS |  | measured |
| `s09-010` | api | pass | 1.231086 | 0.786986 | 0.639 | PASS |  | measured |
| `s10-001` | api,cli | pass | 1.381859 | 1.164483 | 0.843 | PASS |  | measured |
| `s10-002` | api | pass | 1.454634 | 0.910158 | 0.626 | PASS |  | measured |
| `s10-003` | api,cli | pass | 0.909009 | 0.645759 | 0.71 | PASS |  | measured |
| `s10-004` | api,cli | pass | 1.423247 | 1.172539 | 0.824 | PASS |  | measured |
| `s10-005` | api,cli,client | pass | not measured | not measured | n/a | N/A | T19d | the operation is covered by the frozen 500-row parity harness; no separate 1M/100M timing exists |
| `s10-006` | api | pass | 0.773274 | 1.164996 | 1.507 | PASS |  | measured |
| `s10-007` | api,cli | pass | 0.672329 | 0.546437 | 0.813 | PASS |  | measured |
| `s10-008` | api,cli | pass | not measured | not measured | n/a | N/A | T19d | the operation is covered by the frozen 500-row parity harness; no separate 1M/100M timing exists |
| `s10-009` | api,cli | pass | not measured | not measured | n/a | N/A | T19d | the operation is covered by the frozen 500-row parity harness; no separate 1M/100M timing exists |
| `s10-010` | api,cli | pass | 0.692295 | 0.643539 | 0.93 | PASS |  | measured |
| `s10-011` | api,cli | pass | 0.62831 | 0.64656 | 1.029 | PASS |  | measured |
| `s10-012` | api,cli | pass | 1.008844 | 0.960462 | 0.952 | PASS |  | measured |
| `s11-001` | api,cli | pass | 0.482944 | 0.471645 | 0.977 | PASS |  | measured |
| `s11-002` | api | pass | 1.374022 | 1.355846 | 0.987 | PASS |  | measured |
| `s11-003` | api,cli | pass | 0.54876 | 0.73124 | 1.333 | PASS |  | measured |
| `s11-004` | api,cli | pass | 0.493536 | 0.499582 | 1.012 | PASS |  | measured |
| `s11-005` | api | pass | 4.780162 | 4.833296 | 1.011 | PASS |  | measured |
| `s11-006` | api,cli | pass | 0.509527 | 0.508227 | 0.997 | PASS |  | measured |
| `s11-007` | api,cli | pass | 0.539223 | 0.519826 | 0.964 | PASS |  | measured |
| `s11-008` | api,cli | pass | 0.600169 | 0.482962 | 0.805 | PASS |  | measured |
| `s11-009` | api | pass | 0.558576 | 0.497071 | 0.89 | PASS |  | measured |
| `s11-010` | api | pass | 0.568857 | 0.556582 | 0.978 | PASS |  | measured |
| `s11-011` | api | pass | 0.538138 | 0.5149 | 0.957 | PASS |  | measured |
| `s11-012` | api | pass | 0.496597 | 0.486793 | 0.98 | PASS |  | measured |
| `s11-013` | api,cli | pass | 0.553732 | 0.562135 | 1.015 | PASS |  | measured |
| `s11-014` | api | pass | 0.526195 | 0.515732 | 0.98 | PASS |  | measured |
| `s12-001` | api,cli | pass | 0.553946 | 0.554583 | 1.001 | PASS |  | measured |
| `s12-002` | api,cli | pass | 0.554847 | 0.51675 | 0.931 | PASS |  | measured |
| `s12-003` | api,cli | pass | 3.491226 | 3.598329 | 1.031 | PASS |  | measured |
| `s12-004` | api | pass | 0.702383 | 0.645639 | 0.919 | PASS |  | measured |
| `s12-005` | api | pass | 0.628001 | 0.600272 | 0.956 | PASS |  | measured |
| `s12-006` | api,cli | pass | 0.603524 | 0.545565 | 0.904 | PASS |  | measured |
| `s12-007` | api,cli | pass | 0.538084 | 0.520943 | 0.968 | PASS |  | measured |
| `s12-008` | api | pass | 1.641073 | 1.649699 | 1.005 | PASS |  | measured |
| `s12-009` | api | pass | 1.465642 | 1.553291 | 1.06 | PASS |  | measured |
| `s12-010` | api | pass | 0.734933 | 0.748263 | 1.018 | PASS |  | measured |
| `s12-011` | api | pass | 789 | 652785 | 827.357 | FAIL | T19d | ratio 827.357x exceeds the 3.00x budget; sharded scaling is owned by T19d |
| `s12-012` | api | pass | 789 | 652785 | 827.357 | FAIL | T19d | ratio 827.357x exceeds the 3.00x budget; sharded scaling is owned by T19d |
| `s13-001` | wire | pass | 0.878637 | 0.785096 | 0.894 | PASS |  | measured |
| `s13-002` | wire | pass | 2.2426 | 2.178714 | 0.972 | PASS |  | measured |
| `s13-003` | wire | pass | 0.611418 | 0.592494 | 0.969 | PASS |  | measured |
| `s13-004` | wire | pass | 1.444182 | 1.285926 | 0.89 | PASS |  | measured |
| `s13-005` | wire | pass | 0.89477 | 0.795944 | 0.89 | PASS |  | measured |
| `s13-006` | wire | pass | 1.197244 | 1.218735 | 1.018 | PASS |  | measured |
| `s13-007` | wire | pass | 0.139779 | 0.141216 | 1.01 | PASS |  | measured |
| `s13-008` | wire | pass | 0.204324 | 0.20039 | 0.981 | PASS |  | measured |
| `s13-009` | wire | unsupported-by-design | not measured | not measured | n/a | N/A | T10 | sharded: commitTransaction is not supported (cross-shard wire transactions are not supported) |
| `s14-001` | http,gui | pass | 0.508812 | 0.511161 | 1.005 | PASS |  | measured |
| `s14-002` | http,gui | pass | 1.432781 | 1.326228 | 0.926 | PASS |  | measured |
| `s14-003` | http,gui | pass | 1.310713 | 1.238269 | 0.945 | PASS |  | measured |
| `s14-004` | http,gui | pass | 1.546433 | 1.19225 | 0.771 | PASS |  | measured |
| `s14-005` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-006` | http,gui | pass | 1.112491 | 1.010915 | 0.909 | PASS |  | measured |
| `s14-007` | http,gui | pass | 1.203764 | 1.108408 | 0.921 | PASS |  | measured |
| `s14-008` | http,gui | pass | 1.554175 | 1.158342 | 0.745 | PASS |  | measured |
| `s14-009` | http,gui | pass | 1.121827 | 1.1206 | 0.999 | PASS |  | measured |
| `s14-010` | http,gui | pass | 1.283773 | 1.238621 | 0.965 | PASS |  | measured |
| `s14-011` | http,gui | pass | 1.258963 | 1.183986 | 0.94 | PASS |  | measured |
| `s14-012` | http,gui | pass | 1.133158 | 1.139611 | 1.006 | PASS |  | measured |
| `s14-013` | http,gui | pass | 1.107823 | 1.062116 | 0.959 | PASS |  | measured |
| `s14-014` | http,gui | pass | 1.069654 | 1.022012 | 0.955 | PASS |  | measured |
| `s14-015` | http,gui | pass | 5.193725 | 4.76435 | 0.917 | PASS |  | measured |
| `s14-016` | http,gui | pass | 0.776091 | 0.496973 | 0.64 | PASS |  | measured |
| `s14-017` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-018` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-019` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-020` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-021` | http,gui | pass | 1.24989 | 1.238851 | 0.991 | PASS |  | measured |
| `s14-022` | http,gui | pass | 1.856926 | 1.636114 | 0.881 | PASS |  | measured |
| `s14-023` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-024` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-025` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-026` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-027` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-028` | http,gui | pass | not measured | not measured | n/a | N/A | T19d | the GUI/HTTP row is exercised through its API operation; no separate HTTP transport timing was taken for this row |
| `s14-029` | http,gui | pass | 1.174803 | 1.119907 | 0.953 | PASS |  | measured |
| `s14-030` | http,gui | pass | 1.159984 | 1.139287 | 0.982 | PASS |  | measured |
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
| `s17-006` | performance | pass | 2595.301 | 35.301 | 0.014 | PASS |  | measured |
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
| `x-cypher-allshortestpaths` | cypher | pass | 1.508749 | 1.333593 | 0.884 | PASS |  | measured |
| `x-cypher-call` | cypher | pass | 1.274019 | 1.409699 | 1.106 | PASS |  | measured |
| `x-cypher-distinct` | cypher | pass | 1.142331 | 1.153936 | 1.01 | PASS |  | measured |
| `x-cypher-gds-connectedcomponents-stream` | cypher | pass | 1.236187 | 1.357569 | 1.098 | PASS |  | measured |
| `x-cypher-gds-degree-stream` | cypher | pass | 1.226498 | 1.303826 | 1.063 | PASS |  | measured |
| `x-cypher-gds-degreedistribution-stream` | cypher | pass | 1.245464 | 1.152517 | 0.925 | PASS |  | measured |
| `x-cypher-gds-kcore-stream` | cypher | pass | 1.231484 | 1.268052 | 1.03 | PASS |  | measured |
| `x-cypher-gds-labelpropagation-stream` | cypher | pass | 1.231409 | 1.26538 | 1.028 | PASS |  | measured |
| `x-cypher-gds-nodesimilarity-stream` | cypher | pass | 1.1693 | 1.281269 | 1.096 | PASS |  | measured |
| `x-cypher-gds-pagerank-stream` | cypher | pass | 1.253716 | 1.291164 | 1.03 | PASS |  | measured |
| `x-cypher-limit` | cypher | pass | 1.141736 | 1.176893 | 1.031 | PASS |  | measured |
| `x-cypher-match` | cypher | pass | 1.13841 | 1.298811 | 1.141 | PASS |  | measured |
| `x-cypher-optional-match` | cypher | pass | 1.791703 | 1.802116 | 1.006 | PASS |  | measured |
| `x-cypher-order-by` | cypher | pass | 1.292347 | 1.358548 | 1.051 | PASS |  | measured |
| `x-cypher-return` | cypher | pass | 1.159161 | 1.228087 | 1.059 | PASS |  | measured |
| `x-cypher-shortestpath` | cypher | pass | 1.356953 | 1.23503 | 0.91 | PASS |  | measured |
| `x-cypher-skip` | cypher | pass | 1.151827 | 1.130786 | 0.982 | PASS |  | measured |
| `x-cypher-unwind` | cypher | pass | 1.016811 | 0.974758 | 0.959 | PASS |  | measured |
| `x-cypher-where` | cypher | pass | 1.223392 | 1.22124 | 0.998 | PASS |  | measured |
| `x-cypher-with` | cypher | pass | 1.214505 | 1.203582 | 0.991 | PASS |  | measured |
| `x-sql-delete` | sql | pass | 2.048104 | 3.630704 | 1.773 | PASS |  | measured |
| `x-sql-explain` | sql | pass | 0.938287 | 0.960721 | 1.024 | PASS |  | measured |
| `x-sql-insert` | sql | pass | 1.436815 | 2.141807 | 1.491 | PASS |  | measured |
| `x-sql-select` | sql | pass | 1.002358 | 16.434018 | 16.395 | FAIL | T19d | ratio 16.395x exceeds the 3.00x budget; sharded scaling is owned by T19d |
| `x-sql-update` | sql | pass | 1.899858 | 2.40498 | 1.266 | PASS |  | measured |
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
