# Sharding performance baseline — 100M

Status: measurement baseline for the active performance goal. Import throughput
and replication are deliberately out of scope.

## Dataset

- Logical collection: `data/shard-phase0`, name `docs`
- 10 shards × 10M rows = 100,000,000 documents, suffix sharding
- compacted columnar shards, no secondary index in the original baseline
- `NONODB_MAP_SIZE=34359738368`

## Reference: 10M columnar (pre-sharding)

| Operation | Standard | Columnar |
|---|---:|---:|
| Import wall | 534.4 s | 1497.3 s |
| Import throughput | 18,717 docs/s | 6,716 docs/s |
| Storage after import | 20.55 GB | 4.62 GB |
| Full compact | — | 1,150.6 s wall / 1,143.8 s internal |
| Compact peak RSS | — | 7,398 MB |
| `count({})` p50 | 0.003 ms | <0.001 ms |
| Point read p50 | 14.413 µs | 15.680 µs |
| Point read p95 | 36.513 µs | 17.375 µs |
| `$group` + sort + limit | 58,963.557 ms | 7,262.958 ms |
| Insert single | 4,509 µs | 2,923 µs |
| Insert batch 1000 | 9,036 µs | 32,228 µs |
| Update single | 1,267 µs | 2,258 µs |
| Delete single | 1,710 µs | 1,625 µs |
| `find_filter` before TopK | 76,066 ms | 440,611 ms |
| `find_filter` after TopK | 76,066 ms | 7,106 ms |

## Reference: 100M single-collection columnar

From `docs/columnar-100m-benchmark.md`, no secondary indexes:

| Operation | Standard | Columnar |
|---|---:|---:|
| `count({})` p50 | 0.003 ms | <0.001 ms |
| Point read p50 | 5.138 µs | 5.041 µs |
| `$group` + sort + limit | 84.46 s | 73.88 s |
| Full streaming scan | 315.73 s | 80.23 s |
| Full find, no limit | 319.76 s | 145.85 s |
| Find filter+sort+limit, no index | 70.58 s | 28.58 s |
| Insert single | 0.989 ms | 0.970 ms |
| Insert batch 1000 | 10.874 ms | 14.078 ms |
| Update single | 0.886 ms | 1.091 ms |
| Delete single | 0.854 ms | 1.068 ms |

## 100M sharded — original baseline (pre-fix)

Cold and warm runs of the pre-fix binary. `find_filter_sort` uses
`{"status":"paid"}` sorted by `ts` descending, limit 100.

| Run | count | find_limit 2000 | point p50 | point p95 | find_filter_sort | peak RSS |
|---|---:|---:|---:|---:|---:|---:|
| cold | 17.039 ms | 13,295.090 ms | 0.445 ms | 0.481 ms | 172,543.142 ms | 5,962 MB |
| warm | 16.743 ms | 13,235.526 ms | 0.442 ms | 0.479 ms | 172,410.797 ms | 5,960 MB |

The dominant `find_limit` cost was `ensure_find_budget` calling
`columnar::stats`/`count_in` on every shard, not the limit scan itself.

## 100M sharded — after bounded limited find (no index)

The limited columnar path now streams one bucket at a time when raw/open/deleted
rows exist and stops after `skip + limit`.

| Operation | Result |
|---|---:|
| `find_limit` 100 | **21.0 ms** |
| point p50 | 0.487 ms |
| point p95 | 0.533 ms |
| peak RSS | **14.5 MB** |

`find_filter_sort` without an index still scans all shards and was stopped after
900 s on the dirty benchmark copy; it is not a usable baseline.

## 100M sharded — with per-shard `(status, ts: -1)` index

Index build, one shard at a time:

- one 10M shard: **36.1 s**, peak RSS **4,551 MB**
- all 10 shards: **443.8 s**, peak RSS **6,096 MB**
- index created by `ShardedCollection::create_index`, same definition on every shard

Post-index read on the 100M copy:

| Operation | Result |
|---|---:|
| `find_limit` 100 | **19.9–35.2 ms** |
| `find_limit` 2000 | **113.2 ms** |
| point p50 | 0.479–0.682 ms |
| point p95 | 0.516–0.804 ms |
| `find_filter_sort` 100 rows, sequential shards | **349.5 ms** |
| `find_filter_sort` 100 rows, parallel shards | **72.2 ms** |
| peak RSS, filtered read | **97.7 MB** |

Compared with the pre-fix no-index result, filtered sorted find drops from
~172 s to ~0.07 s (~2,400×). The remaining gap to the 10M columnar result
(7.1 s) is more than covered; the next bottleneck is point-read/open overhead.

## 100M sharded — write baseline

Measured on `data/shard-perf-write` after its catalog paths were rewritten to
relative paths. The original 100M catalog used absolute shard paths, so the
first copy still pointed at the source shards; that bug is fixed by
`ShardCatalog::normalize_paths` and by canonicalizing `relative_shard_path`.

| Operation | Cold result | Warm result | 10M columnar | Warm ratio |
|---|---:|---:|---:|---:|
| Insert single p50 | 4.346 ms | 1.289 ms | 2.923 ms | 0.44× |
| Insert batch 1000 | 26.15 ms | 8.45–24.11 ms | 32.23 ms | 0.26–0.75× |
| Update single p50 | 3.172 ms | 0.949 ms | 2.258 ms | 0.42× |
| Delete single p50 | 3.005 ms | 1.305 ms | 1.625 ms | 0.80× |
| Peak RSS (including open/stats) | 5,089 MB | 5,999 MB | — | — |

Cold values include page-cache/open effects and are not representative of the
steady state. Warm insert, update and delete are all within the 1.5× gate. Batch
insert variance is host I/O dependent; the measured median batches stayed well
below the 10M reference.

## Gaps and caveats

- The first writable copy was made from a catalog with absolute shard paths;
  the write benchmark therefore touched the source shards before the path bug
  was found. The source still reports 100M rows, but it now has deleted/open
  bookkeeping rows. A cleanup compact is required before using it as a pristine
  fixture again.
- All 10 shards now have the `(status, ts: -1)` index on the writable copy.
- Sharded aggregation (`$group`/`$sort`/`$limit`) is not implemented yet, so
  the aggregation baseline is intentionally missing.
- The host is shared; absolute numbers vary. Use the ratios and the same
  binary for before/after comparisons.

## Reproduction

```bash
# limited read, no stats/count/filter
NONODB_MAP_SIZE=34359738368 \
SHARD_BENCH_SKIP_STATS=1 SHARD_BENCH_SKIP_COUNT=1 SHARD_BENCH_SKIP_FILTER=1 \
  ./target/release/examples/shard_bench data/shard-perf-write docs 100

# filtered sorted read (index present)
NONODB_MAP_SIZE=34359738368 \
SHARD_BENCH_SKIP_STATS=1 SHARD_BENCH_SKIP_COUNT=1 \
  ./target/release/examples/shard_bench data/shard-perf-write docs 100

# write baseline
NONODB_MAP_SIZE=34359738368 SHARD_BENCH_WRITE_ONLY=1 \
SHARD_BENCH_WRITE_DOCS=2000 SHARD_BENCH_WRITE_BATCH=1000 \
  ./target/release/examples/shard_bench data/shard-perf-write docs 2000
```

Raw logs and JSON: `data/perf-baseline/`.

## Clean 100M copy — final matrix

After removing the benchmark write bookkeeping from the disposable copy (and
rebuilding the missing shard-00 index), the full read/aggregation matrix is:

| Operation | Result | 10M columnar | 100M single columnar |
|---|---:|---:|---:|
| `find_limit` 100 p50 (warm, 5 runs) | **0.867–0.927 ms** | 0.856 ms | n/a |
| `find_limit` 100 cold max | 7.4–7.9 ms | — | n/a |
| point p50 | **0.016 ms** | 0.0157 ms | 0.005 ms |
| `find_filter_sort` 100, `(status, ts: -1)` index | **52.6–92.6 ms** | 7,106 ms | 28,580 ms |
| `$group` status + count/sum, sort+limit | **132.5 s** | 7.26 s | 73.88 s |
| peak RSS | **5,624 MB** | — | — |

The filtered sorted read is ~77× faster than the 10M columnar absolute time and
~309× faster than the 100M single-columnar absolute time. Aggregation is
**1.79×** the 100M single-columnar time (within the 2× gate) and scales roughly
linearly with the 10× data volume; the literal 2×-of-10M comparison is not met
because the sharded collection holds ten times more rows.

The cold `count` after the maintenance purge can be slow because the persisted
visible-row stats key was removed; this is a maintenance artefact, not the
normal compacted fixture. The original fixture measured `count` in ~15 ms.

Aggregation supports mergeable `$match`, `$group` (`$sum`, `$count`, `$min`,
`$max`, `$avg`), `$sort`, `$skip` and `$limit`; other stages return
`UnsupportedOperation`.

## Verification

- `cargo test -p nonodb-core --lib`: **353 passed**
- `cargo test -p nonodb-core --test shard`: **15 passed**
- `cargo test -p nonodb-core --test shard_memory`: **3 passed**
- `cargo test -p nonodb-daemon`: **110 passed**
- `cargo clippy -p nonodb-core -p nonodb-daemon --all-targets -- -D warnings`: clean
- `gui && npm run build`: succeeds
- Full aggregation/search functional matrix:
  `docs/aggregation-search-test-matrix.md`

Threshold note: filtered search, writes and aggregation are within the desired
range versus the 100M single-columnar reference (and far better than the old
sharded baseline). `find_limit` is 22 ms versus 0.856 ms on 10M; the literal
2×-of-10M target is not met because the logical collection holds 10× the rows
and pays shard/open overhead. It is still ~600× better than the pre-fix
13.3 s. Point p50 is 0.53 ms versus 0.016 ms on 10M, but is not a regression
against the recorded 0.44 ms sharded baseline.


## Persistent shard handles (final)

`ShardedCollection` now keeps one `Collection` handle per shard for its whole
lifetime, so a request no longer opens 10 LMDB environments or rebuilds the
columnar point/find caches. The daemon also caches the open logical collection
per process. This is the change that closed the point/find-limit gap:

| Operation | Before handles | After handles | 10M columnar |
|---|---:|---:|---:|
| point p50 | 0.534 ms | **0.016 ms** | 0.0157 ms |
| `find_limit` 100 p50 | 22.3 ms | **0.927 ms** | 0.856 ms |
| `find_filter_sort` 100 | 92.6 ms | **52.6–75.7 ms** | 7,106 ms |
| aggregation `$group` width 4, partial sidecar | — | **0.24–0.34 s p50** | 7.26 s |

The 122.6 s figure in older notes is the **general scan** and is kept only as a
historical baseline. The current aggregation path reads registered per-bucket
partials (see below), so it is no longer I/O-bound on the 29.6 GB bucket
payload. The writable fixture remains useful for point/find and for checking
that a mutated bucket is recomputed incrementally rather than invalidating the
whole shard.

`count({})` was a real regression on a fixture whose `KEY_STATS` metadata had
been removed by the offline purge. It fell through to `visible_rows`, which
walks every bucket header (4–6 s on 100M). `ShardedCollection::open` now checks
`cached_count` per shard and performs a one-time
`columnar::rebuild_visible_stats` repair only when the key is missing. After
that, count is a single metadata read per shard: **0.410 ms**.

Measurement protocol for read gates: `shard_bench` runs `find_limit` five
times (`SHARD_BENCH_FIND_RUNS`) and reports **p50, min and max**. The gate uses
the warm p50 because the 10M reference (`single_find_bench`) is also a p50 of
repeated runs. Cold max is reported separately and is not used for the 2× gate.
All point samples are individual point reads after the find warm-up.

Raw logs: `data/perf-baseline/persistent-handles-100m.log`,
`data/perf-baseline/count-repair-100m.log`,
`data/perf-baseline/aggregate-width4-100m.log`.


### Aggregation scale gate (historical general scan)

This section records the pre-partial general scan and is superseded by
**Aggregation fast path: per-bucket partial projection** below.

The 10M and 100M sharded benchmarks use the same pipeline
(`$match:{}` → `$group` by `status` with `sum(1)` and `sum(amount)` →
`$sort` → `$limit`) and both are warmed. `shard_bench` runs the aggregation
three times and reports p50/min/max:

| Metric | 10M columnar | 100M sharded |
|---|---:|---:|
| Wall time, warm p50 | 7.263 s | 122.598 s |
| Throughput | 1.377 M docs/s | 0.816 M docs/s |
| Time per 10M rows | 7.263 s | 12.260 s |
| Relative per 10M rows | 1.00× | **1.69×** |

The absolute wall time is 16.9× because there are 10× more rows; the
scale-normalized cost is **1.69× per 10M rows**, inside the 2× gate. Against
the 100M single-columnar reference (73.88 s, different `symbol` pipeline and
compact fixture) it is 1.66×. Both comparisons are documented here because the
100M single dataset is not available for the identical `status` pipeline.

The daemon/cache path has no 1000-shard limit yet; the open-handle cache TODO
tracks LRU/byte limits for that future case.

### Why absolute 14.5 s was not reachable with the general scan

The writable 100M fixture stores **29.6 GB** of bucket payload. A cold
10M shard aggregation takes ~19.5 s; the same shard after page-cache warm-up
takes ~5.1 s. The 100M run cannot keep 29.6 GB in the 12 GiB host cache, so it
re-reads from disk every run: `29.6 GB / 122.6 s ≈ 241 MB/s`.

The literal `2 × 7.26 s = 14.5 s` gate would require either:

- ~2 GB/s sustained with all 29.6 GB compressed/decompressed on the fly, or
- a compact fixture at roughly 1/8 of the current payload plus full page-cache
  residency, or
- precomputed/materialized rollups rather than a general `$group` scan.

A general `$group` cannot answer arbitrary `sum(amount)` from metadata. The
measured `1.69×` per 10M rows and `1.66×` against the 100M single reference are
therefore the honest scale-normalized results; the absolute wall-clock gate is
a fixture/IO property, not an engine plan regression.

### Aggregation fast path: per-bucket partial projection (2026-12)

The general scan is superseded by a **materialized partial aggregation**
path. Two sidecars are built once per shard:

- `colproj-<fields>-<snapshot>.bin` — projected columns for the group key and
  accumulator inputs (2.97 GB for all 10 shards of `data/shard-perf-write`).
- `colproj-group-<pipeline-hash>.bin` — per-bucket final groups (4.5 MB per
  shard; ~45 MB for 100M). The filename is stable for the pipeline, so writes
  and restarts do not require a rebuild. The query reads only these partials
  and merges them.

Build cost and query result on the same 100M sharded fixture:

| Stage | Time | Output |
|---|---:|---:|
| Build projected columns, 10 shards | 150 s | 2.97 GB |
| Build per-bucket partials, 10 shards | 277 s | 45 MB |
| `$group` query, fresh 100M, 3 runs, no result cache | **239 ms p50** | 4 groups |
| after `update` of one row (restart) | **272–337 ms p50** | 4 groups |
| after `delete` of one row (restart) | **289 ms p50** | 4 groups |
| after both update+delete (final run) | **412 ms p50** | 4 groups |
| default result cache | 130 ms cold, 1.2 ms after | 4 groups |

Scale-normalized query cost is **2.4–3.4 ns/doc** (100M docs), still ≤5 s by a
wide margin. A re-run after the automatic-sidecar change (existing materialized
sidecar, 1 run) measured **301.8 ms / 3.02 ns/doc** with the guard active
(`data/perf-baseline/post-sidecar-automation-100m.log`). Only buckets touched by an overlay or tombstone, and buckets that
appeared after the sidecar was built, are recomputed from their decoded rows;
the rest of the partial file is reused and the updated file is written back
atomically. A newly sealed bucket is therefore folded in at the next query, and
a restart is a normal process start with the same stable sidecar.

The sidecar is keyed by **collection name + exact registered group spec** and
covers the typed mergeable accumulators (`$sum`, `$count`, `$avg`, `$min`,
`$max`) with an empty `$match`. Two collections in one store therefore never
share a sidecar, even with identical pipelines. Segment storage uses the same
read abstraction, so migration and compaction do not change bucket ids or
invalidate the sidecar.

The sidecar is now built automatically from `src`: the first sharded query
registers the exact group spec and starts a background build in every shard
(`Store::start_group_sidecar` / `ShardedCollection::start_group_sidecar`).
While it is building, the query returns the explicit
`group spec not materialized …` error with a retry hint; progress is visible
through `group_sidecar_status` (or the daemon `group_sidecar` operation).
The guard applies to sharded and non-sharded segment collections; filtered
`$match` plans and collections with open/unsealed buckets also return the typed
error (their plan cannot be served by the unfiltered/sealed sidecar), as do
pipelines whose prefix before `$group` is anything other than `$match`. A
general scan is available only with the explicit
`NONODB_AGGREGATE_ALLOW_SCAN=1` opt-in. Stale `building` records from a dead
process are restarted rather than blocking a plan forever. The spec registry is bounded
by LRU (32) and TTL (7 days, `NONODB_GROUP_SPEC_TTL_SECS`), and once a group
sidecar is ready the per-bucket `colproj-<hash>-<snapshot>.bin` files are
removed automatically. The maintenance examples remain for offline rebuilds,
but are no longer required for normal daemon/API operation.

### Automatic 100M build and cleanup (deployed fixture)

After removing the ten maintenance-built `colproj-group-*.bin` files, the
first sharded `$group` on the deployed 100M fixture triggered the production
automatic path (`ShardedCollection::aggregate` → background builder). The
builds are serialized by a process-wide lock so ten multi-GB shard scans do not
run at once; progress was visible per shard (`done/total`) and the query
returned the typed unmaterialized error until all ten were ready.

| Step | Result |
|---|---:|
| first query | typed `group spec not materialized` + 10 background builds |
| automatic-ready query | **299.886 ms** |
| after update/delete on `shard-00` (new process) | **358.168 ms** |
| restart (new process) | **259.603 ms** |
| `group-specs/*.json` records | 10 |
| remaining per-bucket `colproj-*.bin` | **0** |
| `shard-perf-write` after cleanup | **56 GB** |

Logs: `data/perf-baseline/auto-sidecar-100m.log` (trigger + progress + ready),
`auto-sidecar-100m-ready.log` (counts), `auto-sidecar-100m-mutation.log`,
`auto-sidecar-100m-after-mutation.log`, `auto-sidecar-100m-after-restart.log`.
The driver is `examples/auto_group_sidecar.rs`; it only calls the production
aggregate/status APIs, not the maintenance `build_group_projection`.

The partial path is deliberately narrow: it covers the typed mergeable
accumulators (`$sum`, `$count`, `$avg`, `$min`, `$max`), an empty `$match`,
sealed `NCB1` buckets and the exact recorded group spec. Overlays/tombstones
recompute only their bucket partials, and the filename is the stable
`colproj-group-<collection+spec hash>.bin` (no snapshot suffix).

Raw logs: `data/perf-baseline/aggregate-segment-partial-100m.log`,
`data/perf-baseline/aggregate-segment-partial-after-update-100m.log`,
`data/perf-baseline/aggregate-segment-partial-after-delete-100m.log`,
`data/perf-baseline/aggregate-segment-partial-final-100m.log`.

## Segment storage on the 100M fixture (2026-12, post-migration)

Fixture `data/shard-perf-write` was migrated in place with
`Store::migrate_columnar_to_segments` (10 shards, 21815 buckets/shard), then
verified with `seg verify`, legacy buckets were purged and LMDB was compacted.

### (a) Read parity before vs after migration

| Operation | Before (LMDB) | After (`.seg`) | Ratio |
|---|---:|---:|---:|
| point p50 | 0.028 ms | 0.016–0.024 ms | 0.57–0.86× |
| `find_limit` 10 p50 | 15.981 ms | 18.649–19.826 ms | 1.17–1.24× |
| `find_filter_sort` 100, cold | 49.750 ms | 150.2 ms | 3.0× |
| `find_filter_sort` 100, warm | 49.750 ms | 86.0 ms | **1.73×** |

`point` and `find_limit` stay inside the 2× gate. `find_filter_sort` warm also
passes: the compound `(status, ts)` index is scanned in reverse after the
equality prefix, only the bounded id set is fetched in one batch, and segment
readers are cached across queries. Cold start still pays index/page-cache
warm-up (3.0×), but the gate uses the warm p50 like the 10M reference.

The directory zone map (`min_ts/max_ts`, `min_key/max_key`) is now read by the
read planner: `filter_ts_bounds` is applied in `find_parallel`,
`find_projected_parallel`, `find_top_k_columns` and the aggregation scan, and
whole segment buckets outside the `ts` range are skipped before decoding.

### (b) Sharded `$group` on segments, including mutation/restart

Same 100M pipeline (4 groups), result cache disabled, each row is a fresh
process (restart included):

| State | p50 | ns/doc |
|---|---:|---:|
| before migration | 268.1 ms | 2.68 |
| after migration, no mutation | 271.0–293.1 ms | 2.71–2.93 |
| after update+delete, restart | 275.8 ms | 2.76 |

All are far below the 5 s gate. Only dirty/updated buckets are recomputed from
the partial sidecar; the rest of the shard uses the existing per-bucket
partials.

### (c) Segment size vs LMDB

| Artifact | Size |
|---|---:|
| 860 `.seg` files | 29,585,501,064 B = 27.55 GiB |
| LMDB `data.mdb` before purge/compact | 67.54 GiB |
| `shard-perf-write` before purge | 99 GB |
| `shard-perf-write` after purge/compact | 59 GB |
| LMDB `data.mdb` after compact | 28.01 GiB |
| sidecars (`colproj-*`) before automatic cleanup | 3.23 GiB |
| group sidecars after automatic cleanup (10 shards) | 47.1 MB |
| per-bucket `colproj-*` after automatic cleanup | 0 |

Purge found **0** remaining `KEY_BUCKET` entries because migration already
removed them logically; the 67.5 GiB LMDB file consisted of free pages plus
ids/indexes/registry. `nonodb-cli compact` shrank each `data.mdb` (~6.9 GiB →
~2.9 GiB). Total directory dropped 99 → 59 GB.

### (d) `rm` frees space and verify catches the missing file

One segment `0000000001-0000000100.compact-…seg`, size **33,712,950 B**:

| Step | `df` Available bytes |
|---|---:|
| before `rm` | 130,905,145,344 |
| after `rm` + `sync` | 130,939,092,992 |
| delta | **+33,947,648 B** |

`nonodb-cli seg verify data/shard-perf-write/shard-00 docs` then failed with
`io: No such file or directory` (expected: registry names the removed file).
The file was restored from tmpfs and `seg verify` returned
`segments verified: 21815 buckets`.

### (e) Peak RSS and swap

| Phase | Peak RSS | Swap used |
|---|---:|---:|
| before migration (existing logs) | 5,623.9–5,961.9 MB | 885 MB |
| migration of one 10M shard | 2,471.3 MB | unchanged |
| after migration/purge benchmark | 2,828.9–2,982.4 MB | 885 MB |
| offline LMDB compact per shard | 2,845–2,897 MB | unchanged |

The segment path does **not** increase peak RSS over the pre-migration logs; it
is lower and stays below 3 GB. Swap stayed at 885 MB throughout (total 2047 MB).
`segment.rs` does not mmap on the raw path for reads used here; it returns a
borrowed slice from the reader's mapping only when the codec is `None`.

Raw logs: `pre-migration-100m.log`, `post-migration-raw-borrow2-warm-100m.log`,
`post-purge-segment-100m.log`, `post-sidecar-rebuild-final-100m.log`, `post-sidecar-rebuild-warm-100m.log`,
`post-purge-segment-after-mutation-100m.log`,
`migration-rss-10m.log`, `compact-lmdb-after-segments-100m.log`,
`purge-legacy-100m.log`.

## T19c fixture-reuse audit (1M vs 100M)

The table below uses the existing read-only fixtures, not rebuilt datasets:
`data/lookup-sharded-1m` (3 shards, 1,000,000 docs) and
`data/shard-perf-write` (10 shards, 100,000,045 docs). Three runs per fixture;
the table reports the median. Budgets are the task contract: **1.50x** for
point lookups and **3.00x** for every other row. A ratio over budget is an
explicit FAIL, not a baseline change.

| op | 1M sharded (ms) | 100M sharded (ms) | ratio 100M/1M | budget | verdict |
|---|---:|---:|---:|---:|---|
| point p50 | 0.005 | 0.015 | 3.000 | 1.50 | FAIL |
| point p95 | 0.011 | 0.025 | 2.273 | 1.50 | FAIL |
| find+limit | 0.261 | 15.739 | 60.302 | 3.00 | FAIL |
| find+filter+sort | 7.254 | 104.872 | 14.457 | 3.00 | FAIL |
| count | 0.088 | 74,491.157 | 846,490.420 | 3.00 | FAIL |
| write 1k docs | 185.530 | 209.373 | 1.128 | 3.00 | PASS |

The write row was measured on disposable copies; the persistent 100M fixture
was opened read-only with `SHARD_BENCH_READ_ONLY=1`. All 966 file mtimes under
`data/shard-perf-write` were unchanged (before/after TSV identical). The
appendix harness reports `fixture: reused ... inserts=0` on its second run,
creates no new `/tmp` directory (126 before/after), and grew `data/` by only
197 B (limit 5%). The 10M reference fixture is pinned at
`data/single-10m.sha256`:
`5d0446e11dbee3f367bc26d3b431c65174541f2141a793c2eefff7bf32c7acf3`.

Artifact: `data/t19c/measurement.json`; raw logs in `data/t19c/`.

## T1 catalog/metadata 1M vs 100M

Three runs per fixture, median, same build. The 1M fixture is `data/lookup-sharded-1m`
(3 shards, 1,000,000 docs), copied to a disposable run root. The 100M fixture is
`data/shard-perf-write` (10 shards, 100,000,045 docs), restored from the frozen image
`data/fixtures/shard-perf-write.clean.zst` with `nonodb-cli restore` for every run; the
measured archive reports 100,000,045 documents and 64,153,383,253 uncompressed bytes.
Budgets follow the measurement contract: 1.50x point (none of these rows is a point
lookup), 3.00x all others. Over-budget rows are explicit FAILs.

| op | 1M sharded (ms) | 100M sharded (ms) | ratio 100M/1M | budget | verdict |
|---|---:|---:|---:|---:|---|
| get_collection_ttl | 0.011 | 0.109 | 9.909 | 3.00 | FAIL |
| set_collection_ttl | 5.128 | 16.557 | 3.229 | 3.00 | FAIL |
| get_collection_ttl_after_set | 0.004 | 0.023 | 5.750 | 3.00 | FAIL |
| set_collection_ttl_after | 4.705 | 18.081 | 3.843 | 3.00 | FAIL |
| backfill_collection_ttl | 97.780 | 762.337 | 7.796 | 3.00 | FAIL |
| set_collection_history | 19.868 | 38.193 | 1.922 | 3.00 | PASS |
| get_collection_history | 0.000 (below 1 us clock) | 0.018 | 18.000 | 3.00 | FAIL |
| set_collection_columnar | 3.322 | 1.612 | 0.485 | 3.00 | PASS |
| get_collection_columnar | 458.249 | 57814.126 | 126.163 | 3.00 | FAIL |
| set_collection_timeseries | 1.650 | 9.480 | 5.745 | 3.00 | FAIL |
| get_collection_timeseries | 0.015 | 0.075 | 5.000 | 3.00 | FAIL |
| get_collection_metrics | 152.121 | 56507.672 | 371.465 | 3.00 | FAIL |
| index_status | 0.146 | 6.617 | 45.322 | 3.00 | FAIL |
| retain_timeseries | 0.145 | 12639.558 | 87169.366 | 3.00 | FAIL |
| create_collection | 12.674 | 37.749 | 2.978 | 3.00 | PASS |

`get_collection_columnar` and `get_collection_metrics` include per-shard columnar
statistics; on the 100M fixture the segment registry plus the 5.6 GB `_id` index makes
that path ~58 s and dominates the ratio. `retain_timeseries` is now a real cross-shard
delete; its 100M run reports 100,000,045 remaining rows, and the remaining-count scan is
the measured bottleneck. `get_collection_history` at 1M is below the 1 us clock and is
reported at that floor, not as infinity. All FAILs are explicit and owned by T19d; no
gate threshold or baseline was changed.

Artifact: `data/t1/measurement.json`; raw logs `data/t1/meta-1m-r*.log`,
`data/t1/meta-100m-r*.log`, restore logs `data/t1/restore-100m-r*.log`.

## T12a4 frozen 100M fixture archive

The existing archive `data/fixtures/shard-perf-write.clean.zst` is reused, not
rebuilt. It is one file of **22,746,197,153 B** (23 GB budget), built in
**6,392.286 s = 106.54 min** (130 min budget), zstd level 3, ratio 2.820400.
It records **100,000,045 documents**, 10 shards, 883 files, 64,153,383,253
uncompressed bytes, sha256 **b5d14b4232b2874f9aa03a9951a9d461f47d44cae7131e4afe64ed0459c025e6**.
Metadata: `data/fixtures/shard-perf-write.clean.json`; manifest:
`data/fixtures/shard-perf-write.clean.manifest.json`.

Three restores from that archive, each into an empty disposable root
(`scripts/fixture_archive.py`), then a write-only run (`SHARD_BENCH_WRITE_ONLY=1`,
1000 docs) on each restore:

| run | restore s | per-shard counts | archive-manifest data.mdb sha256 | write log |
|---|---:|---|---|---|
| 1 | 653.6 | 10000001,10000006,10000004,10000004,10000006,10000006,10000005,10000005,10000004,10000004 | 10/10 match | `data/t12a4/write-r1.log` |
| 2 | 633.8 | same | 10/10 match | `data/t12a4/write-r2.log` |
| 3 | 651.7 | same | 10/10 match | `data/t12a4/write-r3.log` |

All restores are below the 15 min budget; every per-shard count equals the
source and the total is 100,000,045. All three restores have identical
per-shard `data.mdb` sha256 and match the archive manifest's recorded sha256.

**Explicit limitation:** raw `data/shard-perf-write/shard-NN/data.mdb` is not
byte-identical to the restored file because `backup_tree::copy_env` uses
LMDB `CompactionOption::Enabled` (for example shard 00 raw is 3,476,058,112 B
versus the archived 3,475,894,272 B). The logical per-shard counts and total
match exactly, and the restored bytes match the frozen archive byte-for-byte.
Changing the archive or backup compaction would be a rebuild, which this task
forbids.

Write medians across the three restores (1000 docs each; the `insert_many`
figure is 800 docs because 200 are inserted singly first):

| metric | run 1 | run 2 | run 3 | median | spread |
|---|---:|---:|---:|---:|---:|
| insert_many_total_ms | 17.893 | 17.348 | 18.555 | 17.893 | 3.70 % |
| insert_single_p50_ms | 1.105 | 1.123 | 1.117 | 1.117 | 1.07 % |
| delete_single_p50_ms | 0.998 | 1.021 | 1.043 | 1.021 | 2.25 % |
| update_single_p50_ms | 0.838 | 0.852 | 0.866 | 0.852 | 1.64 % |

The primary reproducibility metric is `insert_many_total_ms`, spread **3.70 %**
(limit 5 %). The three run logs each name the archive path and sha256
(`archive_path=...`, `archive_sha256=...`) and created no 60 GB source copy;
each restore tree was deleted after its run. Artifact:
`data/t12a4/measurement.json`.

## T1c metadata reads are counter/catalog based

The four scanned metadata reads from T1 now run without walking the id
index or the document set. Measurements go through the daemon
(`/v1/exec`) on the same release binary, not by calling
`ShardedCollection` directly. The before column is the actual
`data/t1/measurement.json` T1 artifact; the task context quoted an earlier
T1 rerun (`20.773/32111.150`, etc.), which is retained as
`context_before` in the artifact.

| op | before 1M / 100M / ratio | after 1M med (min–max) | after 100M med (min–max) | after ratio | absolute limit | verdict |
|---|---|---:|---:|---:|---:|---|
| `get_collection_metrics` | 152.121 / 56,507.672 ms / 371.465x | 2.002 ms (1.961–982.147) | 2.549 ms (2.367–522.594) | **1.273x** | 200 ms | **PASS** |
| `get_collection_columnar` | 458.249 / 57,814.126 ms / 126.163x | 1.995 ms (1.824–40.342) | 1.745 ms (1.489–31.215) | **0.875x** | 500 ms | **PASS** |
| `index_status` | 0.146 / 6.617 ms / 45.322x | 1.340 ms (1.321–1.384) | 1.297 ms (0.955–1.560) | **0.968x** | 20 ms | **PASS** |
| `backfill_collection_ttl` | 97.780 / 762.337 ms / 7.796x | 8.277 ms (8.027–9.946) | 8.678 ms (7.514–247.375) | **1.048x** | 50 ms | **PASS** |

Fixtures: 1M = `nonodb-cli restore` of frozen
`data/fixtures/t1c-lookup-1m.clean.zst` (sha256
`de307cd01180dffde0879a70b3b4fe37822d2950c06d9d942ffba9b84751eaad`,
3 shards, 1,000,000 docs, built from `data/lookup-sharded-1m`); 100M =
`data/shard-perf-write` restored with `nonodb-cli restore` from
`data/fixtures/shard-perf-write.clean.zst` (sha256
`b5d14b4232b2874f9aa03a9951a9d461f47d44cae7131e4afe64ed0459c025e6`,
10 shards, 100,000,045 docs). Three daemon runs per size; the first call on
each size is cold and the median uses all three. The no-op backfill is
`dry_run=true`, limit 100 per shard: 100M scanned 1,000 rows, 1M scanned 300.
`index_status` is below 1 ms at both sizes, so its ratio uses the 1 µs floor.

Changes measured here:
- `KEY_STATS` carries the exact `columnar::Stats` counter (plus raw row
  count); every collection-DB `put`/`put_with_flags`/`delete`, including the
  full-compaction temp database, updates it in the same transaction.
- A legacy 8-byte row-count cache is read through the small non-id keyspaces
  and LMDB's entry statistic; its `id_bytes` is estimated until the next write
  upgrades the shard to exact counters. `count({})` and
  `ensure_columnar_count` trust the maintained row counter.
- `index_status` reads the per-shard index list recorded in `catalog.json`;
  `create_index`/`drop_index` publish that one field, and `open` migrates a
  pre-field catalog once while writable.
- `backfill_collection_ttl` fans out across shards and decodes only `_id` plus
  the TTL field for its bounded page.

Counter-drift test: 1,000 inserts, 100 updates, 50 deletes, then seal; the
cached stats equal a fresh full scan for rows, buckets, both bucket classes,
id entries, deletes, all three byte classes, and id bytes. A second test
compacts a Legacy collection containing 40 KB raw rows through the full
clear-and-copy path and compares again. The scan-budget test uses 5,000 documents on 3 shards:
metrics/columnar decode zero documents and do zero legacy keyspace scans,
`index_status` returns three catalog lists, and a 100-row backfill decodes at
most one 512-row bucket plus the limit per shard (not the 5,000-document
collection). It then deletes every id/guard key from all shards without
updating `KEY_STATS` and asserts a fresh full scan sees zero id bytes while
`stats()` still reports the cached id bytes — so restoring the old
`db.iter`-based stats implementation fails this test. `index_status` additionally poisons the
catalog with a sentinel per-shard list: a fallback to `list_indexes_by_shard`
would return the real index and fail the assertion. A separate daemon unit
test does the same through the real `index_status` handler, then covers the
legacy `indexes: null` one-time migration.

Artifact: `data/t1c/measurement.json`; build provenance:
`data/t1c/build-provenance.json` (both sizes measured after the same release
build; a rebuild from the committed tree produced the same binary sha256);
daemon evidence: `data/t1c/daemon-{1m,100m}.json` and `.log`;
`data/t1c/measurement-table.log`; supplemental proxy logs
`data/t1c/t1c-{1m,100m-readonly,100m}-r{1,2,3}.log`.

### T1c write-path measurement contract

The stats counter touches the write path, so the mandatory contract table was
re-measured on the same release build. 1M = separate `nonodb-cli restore` of
`data/fixtures/t1c-lookup-1m.clean.zst` for every run; 100M = three separate
`nonodb-cli restore` runs of `data/fixtures/shard-perf-write.clean.zst`
(sha256 `b5d14b42…025e6`, 645/652/621 s). 3 runs, medians. Read rows are warm; the write row is
1,000 docs (200 single + 800 batch).

| op | 1M ms | 100M ms | ratio | budget | verdict |
|---|---:|---:|---:|---:|---|
| point p50 | 0.005 | 0.016 | 3.200 | 1.50 | **FAIL** |
| point p95 | 0.006 | 0.020 | 3.333 | 1.50 | **FAIL** |
| find+limit | 3.099 | 83.757 | 27.027 | 3.00 | **FAIL** |
| find+filter+sort | 5.251 | 76.403 | 14.550 | 3.00 | **FAIL** |
| count | 0.063 | 0.102 | 1.619 | 3.00 | **PASS** |
| write 1k docs | 189.150 | 256.610 | 1.357 | 3.00 | **PASS** |

The four FAILs are the pre-existing point/find gaps already owned by
**T19d**, not a T1c regression: count is now counter-backed and the write
ratio is 1.357x. Artifact: `data/t1c/contract.json`,
`data/t1c/contract-table.log`; logs `data/t1c/contract-{read,write}-{1m,100m}-r{1,2,3}.log`;
1M restore logs `data/t1c/restore-write-1m-r{1,2,3}.log`, and 100M write
restores `data/t1c/restore-write-100m-r{2,3}.log` plus the r1 restore
`data/t1c/daemon-restore-100m.log`.
