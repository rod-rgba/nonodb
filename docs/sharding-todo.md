# Sharding - plan and status

> **Current priority:** the "sharded = standard" program - bringing sharded
> to the same usefulness as single-collection. 100M performance
> (insert/update/find/aggregation) is closed and described in `Current state`.
> 100M import, backup and replication are deliberately later.
>
> Phase 0 (100M measurement) is complete and serves as a reference point.
> Tests: 646 `#[test]`/`#[tokio::test]` in `nonodb-core` and integration tests;
> clippy `-D warnings` clean, GUI build OK.
> Feature matrix: `docs/aggregation-search-test-matrix.md`,
> acceptance state: `docs/appendix-b-report.md`.
>
> Legend: `[x]` = parity with single-collection (works); `[~]` = explicit,
> documented lack of support on sharded (`unsupported_operation`); `[ ]` = FAIL
> or no run. In Appendix B acceptance an explicit typed `unsupported_operation`
> is an acceptable result; in the "sharded = standard" program `[~]` remains
> backlog to be closed for parity.
> The "Appendix" sections are reference material; execution and status:
> `docs/appendix-b-report.md`.
>
> **100% coverage = Appendix B (operations) + Appendix C (language, CLI, PITR,
> branching, workers, shadow, mTLS, limits, TCK).** Appendix B alone covers
> 219 operations and does not exhaust the surface; Appendix C closes the rest and
> is entirely `[ ]`.

## Overriding order

1. **The "sharded = standard" program** (phases 0-8, section at the end of the file).
2. **Closing section 15** - done: single-collection regressions with segment storage fixed, gate green.
3. 100M import, backup, replication - only after phases 0-3 of the program.
4. **Appendix C** - closing verdicts for the language, CLI, PITR, branching,
   workers, shadow, mTLS, limits and TCK. Without it "100% coverage" does not exist,
   because Appendix B measures only operations from the API documentation.

Phase 0 and section 15 are green; run heavy import/backup deliberately,
keeping the memory and disk-space limits.

## Priorities - state

100M performance (insert/update/find/aggregation) is **closed** - numbers only
in `docs/sharding-perf-baseline.md`. The historical P0-P4 lists were removed as
duplicates of `Phase 0-5` (the same thing twice with opposite status).

Open directions not covered by the parity program:

- [ ] 100M single-pass import: manifest/resume, `trusted_unique` only for
      empty staging shards, deferred guard/locator build, atomic catalog
      publication (details: `Phase 3`).
- [ ] Backup/restore per shard + per-shard metrics (`Phase 4`).
- [ ] Shard split / drain / rebalancing / multi-node placement (`Phase 5`).

## Current state

- Phase 0: **10/10 imports**, **10/10 compacts**, attach and the 100M benchmark **PASS**.
- Report: `docs/sharding-phase0-report.md`, data: `data/shard-phase0`.
- `.seg` segments are **implemented and default** for new columnar collections
  (`storage=segment`, commit `962acd0`); rollback is `storage=legacy`.
- The 100M fixture `data/shard-perf-write` is after migration and purge: 860
  `.seg` files, 21815 verified buckets per shard, 59 GB for the whole directory
  (LMDB 29 GB + segments 27.5 GB + sidecars 3.2 GB). Previously 99 GB.
- `seg verify` passes on all shards; deleting a single file
  immediately frees space, and `verify` reports the missing file (proof in the baseline).
- Aggregation: partials per bucket instead of 122.6 s; numbers only in
  `docs/sharding-perf-baseline.md`. After update/delete/restart still below the
  5 s gate.
- Group sidecars build automatically: the first query registers the spec
  and starts the build in the background, and until it is ready returns an explicit
  `group spec not materialized` (no silent scan); this also applies to unsharded
  collections. Filtered plans, plans with open buckets, or plans with a stage
  before `$group` other than `$match` also return a typed error; scanning only via
  `NONODB_AGGREGATE_ALLOW_SCAN=1`. The spec registry has LRU/TTL; a stale
  `building` after process death is restarted, and unnecessary `colproj-*` are
  removed after the sidecar is ready.
- Point/find work on segments; warm `find_filter_sort` returns to the
  <=2x gate thanks to reverse index scan, batch fetch and reader cache; numbers
  and details are in the baseline. Directory `min_ts/max_ts` is already used to prune
  buckets by `ts` range; the planner still needs extending to further columns.
- Baseline and all numbers: `docs/sharding-perf-baseline.md`.
- Copy of the writes: `data/shard-perf-write` (after purge/compact 59 GB).

## Done

- [x] `ShardedCollection` foundation: `create`, `open`, `attach_existing`,
      `catalog.json`, atomic catalog write (`.tmp` + `rename`).
- [x] `hash(_id) % N` routing and a test `Suffix`.
- [x] `insert`, `insert_many` (parallel per shard), `find_by_key`,
      `update`/`delete` by exact `_id`.
- [x] Rejecting cross-shard writes (`Error::CrossShard`).
- [x] `count` as a sum.
- [x] Scatter-gather `find` with basic global sort and limit.
- [x] `find_stream` for unsorted queries; fixed `skip + limit`.
- [x] Typed errors: `cross_shard`, `resource_exhausted`, `unsupported_operation`,
      `unavailable_shard`, `partial_commit`; tests pass.
- [x] Trusted bulk path (`NONODB_COLUMNAR_TRUSTED`) - skips duplicate
      checking within a batch; still writes guards/locators.
- [x] `shard_import` with manifest, resume, pending-batch repair,
      `IMPORT_LIMIT`/`IMPORT_COMPACT` (smoke 1M and 3k resume).
- [x] `shard_attach`, `shard_bench`, `scripts/shard_phase0.py`.
- [x] Phase 0: 10/10 imports of 10M each, 10/10 `reencode`, attach `docs`,
      `count = 100 000 000`, `shard_bench`, report.
- [x] Documentation: sharding plan, backend contract, GUI plan,
      test harness, this TODO.
- [x] Phase 3 report: `docs/sharding-phase3-import.md`.
- [x] Harness `scripts/shard_parity_gate.py`.
- [x] 100M cold/warm baseline: `count`, `find_limit`, point, filter - numbers
      only in `docs/sharding-perf-baseline.md`.
- [x] Per-shard indexes `(status, ts: -1)` + create/drop/list.
- [x] TopK/k-way merge, parallel read fan-out, indexes in find.
- [x] Cross-shard aggregations: mergeable `$match`/`$project` before `$group`/
      `$sort`/`$skip`/`$limit`, sum/count/min/max/avg accumulators; other plans
      rejected with typed `unsupported_operation`.
- [x] Daemon `aggregate` + secondary-index fan-out.
- [x] Adaptive document/group limit from `MemoryBudget` + explicit typed error
      on cardinality overflow.
- [x] `.seg` segments: append-only format, zstd-1/lz4/raw per block, CRC,
      directory with min/max, `BucketSource`/`CompositeBuckets`.
- [x] Seal by 256 buckets/limit, fsync before the registry, orphans and GC.
- [x] Online migrator per shard, resumable, with checksum verification.
- [x] Single-segment compaction + `seg verify|repair|gc|compact`.
- [x] Default `storage=segment`; explicit rollback `storage=legacy`.
- [x] Legacy bucket purge after `seg verify` + LMDB compact; fixture reduced
      from 99 GB to 59 GB.
- [x] RSS/swap measurement: the segment path does not increase peak RSS; numbers only
      in the baseline.

## Not done / later

The only currently open items (the rest is in the parity program and Appendix B):

- [ ] Rollback of the previous catalog version.
- [ ] Per-shard writers with partial commit and events (`Appendix A`).
- [ ] 100M single-pass import in the final version (`Phase 3`).
- [ ] Backup/restore, replication, per-shard maintenance (`Phase 4`).
- [ ] Rebalancing/multi-node and timeseries sharding.
- [ ] Extend the planner with `min/max` pruning from the directory for columns
      other than `ts`.

Done, but previously wrongly listed here: cursor `_id` keyset and k-way merge
(`Phase 2A`), import with manifest/resume in the smoke version (`Phase 3`), pruning
by `min/max` for `ts`.

## Phase 0 - measurement spike (completed, reference)

- [x] Wait for the import of shards 06-09.
- [x] Wait for `reencode` of all 10 shards.
- [x] Check that every `phase0-import-shard-XX.json` and
      `phase0-reencode-shard-XX.json` has `exit_code: 0`.
- [x] Check free disk space before attach/benchmark.
- [x] Do a logical attach:

      SHARD_KEY=suffix \
      SHARD_MAP_SIZE=34359738368 \
      ./target/release/examples/shard_attach \
        data/shard-phase0 docs \
        $(pwd)/data/shard-phase0/shard-00 \
        ... \
        $(pwd)/data/shard-phase0/shard-09

- [x] Confirm `count = 100000000`.
- [x] Run `shard_bench` on the logical 100M collection.
- [x] Save the report:
      - `docs/sharding-phase0-report.md`
      - `data/shard-phase0/phase0-summary.json`
- [x] Compare with the stopped single-collection 30M:
      - import docs/s,
      - peak RSS,
      - disk size,
      - throughput degradation with size.
- [x] Evaluate the Phase 0 gate:
      - whether 100M fits on disk,
      - whether peak RSS fits the budget,
      - whether there is no OOM.

## Phase 1 - catalog + logical collection

- [x] Basic `catalog.json` + `create`/`open`/`attach_existing`.
- [x] Deterministic `hash(_id) % N`, routing of point ops, cross-shard reject.
- [x] Tests for point ops, duplicate, cross-shard, reopen (`tests/shard.rs`).
- [x] Documented `ShardedCollection` contract in
      `docs/sharding-backend-contract.md` (for daemon integration).
- [x] Catalog versioning v2:
      - `schema`, `version`, `routing_epoch`, lifecycle state,
      - atomic publication (`catalog.json` + META_DB registry).
- [ ] Keeping the previous version for rollback.
- [x] Add recovery:
      - detection of an incomplete catalog,
      - detection of a missing shard (fail-closed),
      - `recover()` finishes `building`, removes stale `.tmp`, reports health.
- [x] Add a lock against two writers/processes (`CATALOG.lock`, `flock`).
- [ ] Add consistency validation:
      - number of shards,
      - map_size,
      - shard key,
      - count per shard.
- [x] Add tests:
      - corrupted catalog,
      - missing shard,
      - interrupted creation/incomplete catalog,
      - reopen after crash and `building` recovery.

## Phase 2 - write performance

- [x] Insert/update/delete baseline on 100M (copy; 10M reference in
      `docs/sharding-perf-baseline.md`).
- [x] Batching of `insert_many` and batch measurement.
- [x] Point `update`/`delete` - one shard, no scatter.
- [x] MemoryBudget for read and write batch (`ResourceExhausted`, 1 KB test).
- [x] Nested `$set`/`$unset` and larger documents (parity path).
- [x] Impact of seal/compact/durability - outside the measurement scope.
- [x] Comparative gate against 10M: insert 0.44x, update 0.42x, delete 0.80x.

## Phase 2A - read and search performance

- [x] `count` as a sum across shards.
- [x] Scatter-gather `find` with basic sort and limit.
- [x] `find_stream` for unsorted queries.
- [x] Fixed `skip + limit` (global skip, no double offset).
- [x] skip+limit and empty-shards test (`tests/shard.rs`).
- [x] Fan-out bounded by `MemoryBudget` (find + find_stream + 1 KB test).
- [x] Clear cross-shard errors.
- [x] Explain and fix `find_limit_2000` = 13.5 s -> 21-35 ms.
- [x] Add per-shard secondary index `(status, ts: -1)` + create/drop fan-out.
      Daemon: `create_index`/`create_indexes`/`drop_index`/`list_indexes` routed.
- [x] Add k-way merge for global sort.
- [x] Add bounded scan for raw/open/deleted rows (without collecting 100M).
- [x] Add parallel scatter-gather instead of sequential.
- [x] Add `_id` keyset cursor pagination (daemon test + core keyset test).
- [ ] Limit the cache of `ShardedCollection` handles: max count/bytes,
      LRU/weak refs, invalidation after an external catalog change and on
      `create`/`drop`/restart. The current cache holds `CatalogLock` and with 1000
      shards eats RAM; today 10 shards is safe.
- [ ] Add per-shard text/fuzzy/vector indexes (secondary `status,ts` done).
- [ ] Add TopK merge for text/fuzzy/vector.
- [x] Add targeted query by `_id` (shard key filter out of scope).
- [x] Add semantics tests:
      - sort + skip + limit,
      - empty shards,
      - different sort types,
      - duplicate results,
      - cancellation under memory budget.

## Phase 2B - aggregation performance

- [x] Detection of mergeable plans.
- [x] `$match`/`$sort`/`$limit` pushdown.
- [x] Partial aggregate + `$group` merge (sum/count/min/max/avg).
- [x] Daemon `aggregate` for sharded (mergeable only; typed error for the rest).
- [x] TopK/global sort after merge.
- [x] MemoryBudget on merge.
- [x] 100M benchmark: `$group` - originally 132.5 s; after partials and
      segments 271-337 ms. Numbers only in `docs/sharding-perf-baseline.md`.
- [x] Typed error for non-mergeable plans.

## Times of all queries - measurement matrix

This section was the third list of the same measurements. The following applies:

- **execution and status:** Appendix B section 17 below + `docs/appendix-b-report.md`,
- **numbers:** only `docs/sharding-perf-baseline.md`,
- **thresholds:** `scripts/shard_parity_gate.py` (`compare_value`: targeted <=1.10x,
  scatter <=1.25x, p95 >1.50x or median >1.25x = regression, >2.00x = fail).

Items still missing from the measurements are marked `[ ]` in section 17.

## Phase 3 - trusted bulk import (later, after the performance gate)

- [x] Trusted path skips duplicate checking within a batch.
- [x] `shard_import` with manifest, resume, `IMPORT_LIMIT` and optional
      `IMPORT_COMPACT` - smoke 3k/3 shards, resume 2k->3k, idempotent repeat.
- [x] `shard_attach` for existing shards.
- [ ] Build a single-pass streaming partitioner:
      - read the source once,
      - route by `hash(_id) % N`,
      - do not parse the source N times.
- [ ] Restrict `trusted_unique` to empty staging shards only.
- [ ] Remove the global `NONODB_COLUMNAR_TRUSTED` from the general insert path
      or make it per-import/per-store.
- [ ] Implement deferred build:
      - sequential raw/open write,
      - later building of guards/locators in sorted order.
- [x] Crash-safe manifest: pending batch before commit; resume distinguishes
      committed/not-committed and fails closed on a partial batch.
- [ ] Add resume after an error.
- [ ] Add seal + compact per shard.
- [ ] Add atomic publication of the new catalog after the import finishes.
- [ ] Add parallel readers/partitioning for 100M.
- [ ] Benchmark 100M single-pass vs 10x separate import.
- [ ] Do not run a full import before the write performance gate.

## Phase 4 - operations: backup/replication (later)

- [ ] Backup/restore per shard.
- [ ] Replication per shard.
- [ ] TTL/history/index maintenance per shard.
- [ ] Metrics:
      - rows/bytes per shard,
      - import lag,
      - fan-out,
      - merge time,
      - catalog version,
      - memory pressure.
- [ ] Recovery procedures after a single shard failure.

## Phase 5 - later

- [ ] Shard split.
- [ ] Drain.
- [ ] Rebalancing.
- [ ] Multi-node placement.
- [ ] Distributed query planning.

## Later - timeseries sharding (separate project)

Status: **do not enable now**. The current `ShardedCollection` is columnar-only
and does not handle timeseries buckets or synthetic `_id`.

### Why this is not a simple extension

- Timeseries groups rows into buckets by `(metaField, time window)`.
- Synthetic `_id` encodes the physical location:
  `series_hash | salt | window | serial | seq`.
- `_id` changes when `timeField` or `metaField` changes.
- The user may supply their own `_id`; then the shard cannot be derived from `_id`.
- Sharding by `hash(_id)` splits the same bucket across many shards,
  breaks compression and the bucket index.

### Recommended shard key

- Default: `hash(metaField) % N`.
- A non-empty `metaField` is required.
- All buckets of one series stay on one shard.
- A query with `metaField` is targeted.
- A time-range query uses the per-shard bucket index.
- A query without `metaField` is a scatter.
- Reject timeseries sharding without `metaField`.
- Separately consider time partitioning with dynamic ranges; do not use
  static `hash(_id) % N` for time.

### Required core changes

- [ ] Add a timeseries profile to the shard catalog; currently the catalog has only
      `ColumnarSettings`.
- [ ] Add `create_timeseries_collection` per shard.
- [ ] Add `ShardedTimeSeries` or extend `ShardedCollection` with the profile.
- [ ] Add insert routing by `metaField`, not by `_id`.
- [ ] Add helpers `timeseries::shard_key_for_doc` and `shard_key_for_id`.
- [ ] Handle documents without `_id`; do not require `_id` before insert.
- [ ] Decide what to do with custom `_id`:
      a global `id -> shard` map or forbid custom `_id`.
- [ ] Preserve bucket locality: do not split `(meta, window)` across shards.
- [ ] Add targeted find by `metaField` and time range.
- [ ] Add shard pruning by time if time partitioning ever exists.
- [ ] Handle a `metaField` change as a cross-shard move.
- [ ] Handle a `timeField` change without a series change as a local move.
- [ ] Ensure stable/remapped synthetic `_id` when moving.
- [ ] TTL `expire_after_seconds`: the same time cutoff on all shards.
- [ ] `retain_timeseries`: fan-out and a consistent report.
- [ ] Bucket index, seal, compact, per-shard stats.

### Query semantics

- [ ] `find` by `metaField` - targeted.
- [ ] `find` by time - per-shard bucket index + merge.
- [ ] `find` by other fields - scatter + merge.
- [ ] Sort by time - k-way merge.
- [ ] `count` - sum; shared `now` for TTL.
- [ ] Aggregations - partial per shard + `$group` merge.
- [ ] Rollups - partial state and merge.
- [ ] Text/fuzzy/vector - per-shard indexes + global TopK.
- [ ] Cross-shard `$lookup` - reject or a separate plan.
- [ ] Global unique - out of scope; unique local only.

### History / events / GUI

- [ ] History per shard; route by `_id`.
- [ ] Events/watch per shard; global order to be designed.
- [ ] GUI: sharded timeseries option only with `metaField`.
- [ ] GUI: show shard key = `hash(metaField)`, not `hash(_id)`.
- [ ] GUI: hot series warning.
- [ ] GUI: TTL/retention as a global setting.
- [ ] GUI: per-shard bucket stats.
- [ ] GUI: disable search/aggregate/events until merge exists.
- [ ] GUI: cursor by `(time, _id)`, not offset.

### Backup / replication / rebalancing

- [ ] Backup of the catalog + all shards; not just `data.mdb`.
- [ ] Restore preserving synthetic `_id`.
- [ ] Replication per shard.
- [ ] Rebalancing: first design the remap of synthetic `_id`.
- [ ] Tests: `metaField` change, time change, TTL at a window boundary,
      crash during import, restore, missing shards.

### Acceptance criteria

- [ ] 100M rows with `metaField` distributed evenly.
- [ ] One series is not split across shards.
- [ ] A series + time-range query does not scan all buckets.
- [ ] Compression no worse than single-store beyond natural balance.
- [ ] TTL/retention consistent on all shards.
- [ ] The lack of global unique is explicitly reported in the GUI/API.

## Replication - what needs checking

Replication is not implemented per shard. The full list of requirements is
in `Phase 4` and in Appendix B section 12 (all items `[~]`, explicitly
unsupported). Design: phase 8 of `docs/sharded-parity-program.md` (WAL shipping
from the oplog, follower per shard, failover, rebalancing, read preference).

## Appendix A - Writers: current and target state

### Currently

- **Daemon:** one `DatabaseRuntime` = one `Store` = one LMDB `Env`.
  There is one `write_tx` queue and one `nonodb-writer-{database}` thread.
  The writer groups requests into one batch and does a group commit in one transaction.
- **Phase 0:** each shard is imported by a separate `import_jsonl` process, so each
  process has its own `Store` and its own writer. Currently processes run `--parallel 1`.
- **`ShardedCollection::insert_many`:** groups documents by shard and creates
  an ad-hoc scoped thread per shard. Each thread opens its own `write_txn`
  and commits. These are not persistent writers.
- **No persistent per-shard writers in the daemon.**

### Why one writer per shard

LMDB allows only one active write transaction per `Env`.
Many threads writing to the same shard will block.
Different shards are different `Env`s, so they can write in parallel.

### Target

- [ ] `ShardWriter` per shard: its own queue, batch, group commit, fsync, metrics.
- [ ] `ShardWriterPool` in `DatabaseRuntime`; not one global writer for the whole database.
- [ ] Route writes by shard key to the right queue.
- [ ] `insert_many` split into N independent transactions, one per shard.
- [ ] No cross-shard atomicity; explicit partial error and idempotent retry.
- [ ] Cross-shard `write_batch` rejected until outbox/2PC.
- [ ] Bounded number of open shards/writers; eviction and memory limit.
- [ ] Tests: parallelism of different shards, serialization of the same shard,
      group commit, fsync, backpressure, partial commit, restart, no deadlock.

## Appendix B - Matrix of all features: whether it works and whether it worsens parameters

> **Vault is not covered by this matrix.** `upstream/main` changed the vault model
> to per-field encryption with an explicit tenant and deterministic equality
> indexes; this branch still has whole-document encryption and no
> `field_vault.rs`. Vault items will be added after syncing with `upstream/main`
> (blocker `vault-000` in `Known weak points`).

Explicit capability gaps: [`sharding-capability-gaps.md`](sharding-capability-gaps.md).
LMDB profile: [`sharding-lmdb-profile.md`](sharding-lmdb-profile.md).

Two tests apply to every feature:

- **F - functional:** result identical to single-collection on the same data set,
  or an explicit, documented error for the unsupported case.
- **P - parameters:** p50/p95/p99, throughput, CPU, peak RSS, I/O, cold/warm cache;
  no OOM, timeout or uncontrolled fan-out.

Thresholds enforced by `scripts/shard_parity_gate.py` (`compare_value`);
current state - **not met** against the original single-store baseline.
The report shows gate-001..004 as an explicit FAIL; optimizing sharded performance
is a separate goal, without redefining the baseline or thresholds:

- [ ] targeted single-shard: median <= 1.10x single-store baseline,
- [ ] scatter/merge: <= 1.25x the sum of the shard baselines,
- [ ] p95 > 1.50x or median > 1.25x = regression to explain,
- [ ] > 2.00x = fail, unless an environment band is explicitly accepted,
- [x] any OOM, timeout, wrong result or silent partial commit = fail.

### 1. CRUD and basic queries

- [x] `insert` - F/P.
- [x] `insert_many` - F/P, including many shards and partial error.
- [x] `find` - F/P, targeted and scatter.
- [x] `find_one` - F/P.
- [x] `update` - F/P, exact `_id`, nested `$set`/`$unset`, upsert.
- [x] `find_and_modify` - F/P; one-shard transaction, before/after, upsert. - `tests/shard.rs::sharded_find_and_modify_is_shard_atomic_and_upserts`
- [x] `delete` - F/P, exact `_id` and multi.
- [x] `count` - F/P, with and without a filter.
- [~] `batch` - F/P. - not supported: `single_read_txn_cannot_span_shards`
- [~] `write_batch` - F/P; cross-shard must be explicitly rejected. - not supported: `cross_shard_atomicity_not_wired`

### 2. Query, cursor, lookup, watch

- [x] `lookup` - F/P; `_id` routes to one shard, input order preserved, 10k/64MiB enforced. - `tests/shard.rs::sharded_lookup_matches_single_on_ten_shards`
- [x] `explain_lookup` - F/P; same counters as single. - `scripts/appendix_b_harness.py` s02-002
- [~] `explain` - F/P; the plan must show targeted/scatter and shards. - not supported: `no_global_plan`
- [x] `cursor_find` - F/P; stable order and no offset.
- [~] `cursor_aggregate` - F/P. - not supported: `aggregate_cursor_needs_catalog_resume_token`
- [x] `get_more` - F/P.
- [x] `close_cursor` - F/P.
- [~] `watch` - F/P; event order and reconnect. - not supported: `no_global_sequence`

### 3. Aggregations and SQL

- [x] `aggregate` - F/P; partial merge for `$match`, `$group`, `$sort`, `$limit`.
- [~] `sql` - F/P; `SELECT`, `ORDER BY`, `LIMIT`, `OFFSET`. - not supported: `sql_without_shard_key`
- [~] `explain_sql` - F/P. - not supported: `sql_without_shard_key`
- [~] Cross-shard `$lookup` - explicit error or a separate plan. - not supported: `unsupported_operation`
- [~] timeseries rollups - only after timeseries sharding is implemented. - not supported: `invalid_collection_profile`

### 4. Indexes and search

- [x] `create_index` - F/P; propagation to all shards.
- [x] `create_indexes` - F/P.
- [x] `drop_index` - F/P.
- [x] `list_indexes` - F/P; aggregation of results.
- [~] `create_text_index` - F/P. - not supported: `merge_or_recall_semantics_undefined`
- [~] `drop_text_index` - F/P. - not supported: `merge_or_recall_semantics_undefined`
- [~] `list_text_indexes` - F/P. - not supported: `merge_or_recall_semantics_undefined`
- [~] `index_status` - F/P; per-shard status. - not supported: `shard_index_progress_not_wired`
- [~] `create_fuzzy_index` - F/P. - not supported: `merge_or_recall_semantics_undefined`
- [~] `drop_fuzzy_index` - F/P. - not supported: `merge_or_recall_semantics_undefined`
- [~] `list_fuzzy_indexes` - F/P. - not supported: `merge_or_recall_semantics_undefined`
- [~] `create_vector_index` - F/P. - not supported: `merge_or_recall_semantics_undefined`
- [~] `drop_vector_index` - F/P. - not supported: `merge_or_recall_semantics_undefined`
- [~] `list_vector_indexes` - F/P. - not supported: `merge_or_recall_semantics_undefined`
- [~] `vector_search` - F/P; global TopK. - not supported: `merge_or_recall_semantics_undefined`
- [~] `search` - F/P; merge and deduplication. - not supported: `merge_or_recall_semantics_undefined`
- [~] `search_all` - F/P. - not supported: `merge_or_recall_semantics_undefined`
- [~] `fuzzy` - F/P; global TopK. - not supported: `merge_or_recall_semantics_undefined`
- [~] `hybrid_search` - F/P. - not supported: `merge_or_recall_semantics_undefined`
- [~] `reindex` - F/P; background job, partial failure. - not supported: `merge_or_recall_semantics_undefined`
- [~] unique index - explicit typed error: `sharded: create_index not supported` (a unique index would be local per shard).

### 5. Graph

- [~] `get_graph` - F/P. - not supported: `cross_shard_traversal`
- [~] `traverse` - F/P. - not supported: `cross_shard_traversal`
- [~] `shortest_path` - F/P. - not supported: `cross_shard_traversal`
- [~] `cypher` - F/P. - not supported: `cross_shard_traversal`
- [~] `all_shortest_paths` - F/P. - not supported: `cross_shard_traversal`
- [~] `graph_match` - F/P. - not supported: `cross_shard_traversal`
- [~] `graph_algorithm` - F/P. - not supported: `cross_shard_traversal`
- [~] `start_graph_job` - F/P. - not supported: `cross_shard_traversal`
- [~] `graph_job_status` - F/P. - not supported: `cross_shard_traversal`
- [~] `graph_job_result` - F/P. - not supported: `cross_shard_traversal`
- [~] `cancel_graph_job` - F/P. - not supported: `cross_shard_traversal`
- [~] `export_graph_job` - F/P. - not supported: `cross_shard_traversal`
- [~] `neighbors` - F/P. - not supported: `cross_shard_traversal`
- [~] `set_graph` - F/P. - not supported: `cross_shard_traversal`
- [~] `drop_graph` - F/P. - not supported: `cross_shard_traversal`
- [~] `reindex_graph` - F/P. - not supported: `cross_shard_traversal`
- [~] `graph_rebuild_status` - F/P. - not supported: `cross_shard_traversal`
- [~] `cancel_graph_rebuild` - F/P. - not supported: `cross_shard_traversal`
- [~] Decision: cross-shard graph supported or explicitly disabled. - not supported: `cross_shard_traversal`

### 6. History and versions

- [x] `history` - F/P; one merged per-shard timeline. - `tests/shard.rs::sharded_history_and_get_version_merge_one_timeline`
- [x] `get_version` - F/P; exact revision from the merged timeline. - `tests/shard.rs::sharded_history_and_get_version_merge_one_timeline`
- [x] `set_collection_history` - F/P; propagates max_versions to every shard and the catalog. - `nonodb-daemon/src/sharding.rs::set_sharded_history`
- [x] `get_collection_history` - F/P; reads the catalog history limit. - `nonodb-daemon/src/sharding.rs::try_execute`
- [~] History after a `metaField`/time change in timeseries - not applicable: sharded timeseries is not supported (T20), explicit `unsupported_operation`.

### 7. TTL, profile and collection settings

- [x] `get_collection_timeseries` - F/P; catalog settings, T1.
- [x] `get_collection_columnar` - F/P; catalog settings plus aggregate shard stats, T1.
- [x] `set_collection_columnar` - F/P; one catalog publish, propagated to every shard, T1.
- [x] `set_collection_timeseries` - F/P; catalog settings, T1 (time-series sharding remains T20).
- [x] `set_collection_ttl` - F/P; catalog TTL plus shard convergence, T1.
- [x] `set_collection_ttl_after` - F/P; catalog date-field TTL plus shard convergence, T1.
- [x] `retain_timeseries` - F/P; routed to the sharded surface with one cutoff and deletes matching rows on every shard, T1.
- [x] `backfill_collection_ttl` - F/P; bounded page on every shard, T1.
- [x] `get_collection_ttl` - F/P; read from the catalog, T1.
- [~] `set_collection_events` - F/P. - not supported: `no_global_sequence`
- [~] `get_collection_events` - F/P. - not supported: `no_global_sequence`
- [x] `get_collection_metrics` - F/P; logical counters plus aggregate shard storage, T1.

### 8. Streams

- [~] `create_stream` - F/P. - not supported: `no_global_sequence`
- [~] `drop_stream` - F/P. - not supported: `no_global_sequence`
- [~] `get_stream` - F/P. - not supported: `no_global_sequence`
- [~] `list_streams` - F/P. - not supported: `no_global_sequence`
- [~] `create_stream_group` - F/P. - not supported: `no_global_sequence`
- [~] `reset_stream_group` - F/P. - not supported: `no_global_sequence`
- [~] `delete_stream_group` - F/P. - not supported: `no_global_sequence`
- [~] `stream_stats` - F/P. - not supported: `no_global_sequence`
- [~] `commit_stream_group` - F/P. - not supported: `no_global_sequence`
- [~] `claim_stream_group` - F/P. - not supported: `no_global_sequence`
- [~] `nack_stream_group` - F/P. - not supported: `no_global_sequence`
- [~] `stream_dead` - F/P. - not supported: `no_global_sequence`
- [~] `retry_stream_dead` - F/P. - not supported: `no_global_sequence`
- [~] `prune_stream` - F/P. - not supported: `no_global_sequence`
- [~] `drop_stream_dead` - F/P. - not supported: `no_global_sequence`
- [~] Decision: streams on a sharded collection supported or disabled. - not supported: `no_global_sequence`

### 9. Subscriptions and webhooks

- [~] `create_subscription` - F/P. - not supported: `no_global_sequence`
- [~] `renew_subscription` - F/P. - not supported: `no_global_sequence`
- [~] `delete_subscription` - F/P. - not supported: `no_global_sequence`
- [~] `list_subscriptions` - F/P. - not supported: `no_global_sequence`
- [~] `create_webhook` - F/P. - not supported: `no_global_sequence`
- [~] `delete_webhook` - F/P. - not supported: `no_global_sequence`
- [~] `list_webhooks` - F/P. - not supported: `no_global_sequence`
- [~] `list_webhook_deliveries` - F/P. - not supported: `no_global_sequence`
- [~] `retry_webhook_delivery` - F/P. - not supported: `no_global_sequence`
- [~] Decision: events from many shards - order and deduplication. - not supported: `no_global_sequence`

### 10. Database and collection administration

- [x] `list_collections` - F/P; logical + metadata + shard health.
- [~] `database_stats` - not supported for databases with sharded: `sharded: database_stats not supported`.
- [~] `get_quota` - not supported for databases with sharded: `sharded: get_quota not supported`.
- [~] `set_quota` - not supported for databases with sharded: `sharded: set_quota not supported`.
- [x] `create_collection` - F/P; standard/columnar/timeseries/sharded.
- [x] `drop_collection` - F/P; catalog + all shards.
- [x] `list_databases` - F/P.
- [x] `create_database` - F/P.
- [x] `drop_database` - F/P; no orphaned shards.
- [~] `sync` - not supported for databases with sharded: `sharded: sync not supported`.
- [~] `map_info` - not supported for databases with sharded: `sharded: map_info not supported`.
- [~] `resize_map` - F/P; per shard or explicit lack of support. - not supported: `unsupported_operation`

### 11. HTTP, backup, import, restore

- [ ] `/healthz`, `/readyz`, `/readyz/write` - F/P. - backlog: no single-vs-sharded measurement (HTTP path only).
- [x] `/metrics`, `/metrics/prometheus` - F/P; per-shard metrics.
- [x] `/v1/capabilities` - F/P; sharding feature flag.
- [ ] `/v1/server` - F/P. - backlog: no single-vs-sharded measurement (HTTP path only).
- [ ] `/v1/network`, firewall - F/P. - backlog: no single-vs-sharded measurement (HTTP path only).
- [~] `/v1/auth` - F/P; logical collection permissions. - not supported: `unsupported_operation`
- [~] `/v1/backups` - F/P; catalog + all shards. - not supported: `unsupported_operation`
- [~] `/v1/backups/jobs` - F/P. - not supported: `unsupported_operation`
- [~] `/v1/backups/jobs/:id/run` - F/P. - not supported: `unsupported_operation`
- [~] `/v1/backups/keygen`, `/secret` - F/P. - not supported: `unsupported_operation`
- [~] `/v1/import` - F/P; sharded target. - not supported: `unsupported_operation`
- [~] `/v1/import/browse`, `/run`, `/status` - F/P. - not supported: `unsupported_operation`
- [~] `/v1/restore/preflight`, `/v1/restore` - F/P; all shards. - not supported: `unsupported_operation`
- [~] Backup/restore verification: count, checksum, catalog, missing shards. - not supported: `unsupported_operation`

### 12. Replication and cluster

- [~] `/v1/replication/status` - F/P; per shard. - not supported: `unsupported_operation`
- [~] `/v1/replication/changes` - F/P. - not supported: `unsupported_operation`
- [~] `/v1/replication/snapshot` - F/P; all shards. - not supported: `unsupported_operation`
- [~] `/v1/replication/snapshot-sidecar` - F/P. - not supported: `unsupported_operation`
- [~] `/v1/replication/prune` - F/P. - not supported: `unsupported_operation`
- [~] `/v1/replication/ack`, `/acks` - F/P. - not supported: `unsupported_operation`
- [~] `/v1/replication/primary`, `/vote`, `/lease` - F/P. - not supported: `unsupported_operation`
- [~] `/v1/replication/pause`, `/resume`, `/promote`, `/demote` - F/P. - not supported: `unsupported_operation`
- [~] `/v1/replication/pair`, `/join`, `/disconnect`, `/source` - F/P. - not supported: `unsupported_operation`
- [~] `/gui/cluster/status` - F/P; shards as topology. - not supported: `unsupported_operation`
- [~] Single-shard failover - F/P. - not supported: `unsupported_operation`
- [~] Split-brain, lag, read-your-writes - F/P. - not supported: `unsupported_operation`

### 13. Mongo wire

- [~] `listCollections` - F/P; logical sharded. - not supported: `unsupported_operation`
- [~] `create`, `drop` - F/P. - not supported: `unsupported_operation`
- [~] `find`, `getMore`, `killCursors` - F/P. - not supported: `unsupported_operation`
- [~] `insert`, `update`, `delete`, `findAndModify` - F/P. - not supported: `unsupported_operation`
- [~] `count`, `distinct`, `aggregate` - F/P. - not supported: `unsupported_operation`
- [~] `createIndexes`, `listIndexes`, `dropIndexes` - F/P. - not supported: `unsupported_operation`
- [ ] `hello`, `buildInfo`, `getParameter` - F/P. - backlog: no single-vs-sharded measurement (commands only).
- [~] `listDatabases`, `dbStats`, `collStats` - F/P. - not supported: `unsupported_operation`
- [~] Cross-shard transactions - explicit error or support. - not supported: `unsupported_operation`

### 14. GUI - pages and tabs

- [ ] Connect / profile / server info - F/P. - backlog: no single-vs-sharded measurement (HTTP path only).
- [~] Dashboard - not supported for databases with sharded: `sharded: database_stats not supported`.
- [~] Storage - not supported for databases with sharded: `sharded: database_stats not supported`.
- [~] Playground SQL - F/P. - not supported: `unsupported_operation`
- [x] Playground JSON - F/P.
- [~] Database settings - not supported for databases with sharded: `sharded: map_info not supported`.
- [~] Database export/import - import via HTTP 501 `sharded: import not supported`; export remains a GUI backlog item.
- [~] Backups - F/P. - not supported: `unsupported_operation`
- [~] Import - F/P. - not supported: `unsupported_operation`
- [~] Eventing - F/P. - not supported: `unsupported_operation`
- [~] Streams - F/P. - not supported: `unsupported_operation`
- [~] Graph - F/P. - not supported: `unsupported_operation`
- [~] Replication - F/P. - not supported: `unsupported_operation`
- [~] Cluster - F/P. - not supported: `unsupported_operation`
- [ ] Network - F/P. - backlog: no single-vs-sharded measurement (HTTP path only).
- [ ] Authorization - F/P; the auth endpoint is global and returns the same result regardless of sharding. - backlog: no single-vs-sharded measurement (HTTP path only).
- [ ] Sidebar / collection list / command palette - F/P. - backlog: no single-vs-sharded measurement (op list_collections only).
- [x] New collection modal - F/P; sharded fields.
- [x] Collection Documents - F/P; cursor and targeted/scatter.
- [x] Collection Indexes - F/P; async and unique warning.
- [~] Collection Changes - F/P. - not supported: `unsupported_operation`
- [~] Collection Search - F/P. - not supported: `unsupported_operation`
- [x] Collection Aggregate - F/P.
- [x] Collection Schema - F/P.
- [~] Collection Metrics - F/P. - not supported: `unsupported_operation`
- [~] Collection Settings - F/P. - not supported: `unsupported_operation`
- [x] Collection History - F/P; `get_collection_history` is wired for sharded.
- [ ] Collection Export JSON/CSV - F/P; without offset. - GUI backlog: real CSV without offset (T17b).
- [~] Collection Import JSON/NDJSON/CSV - F/P. - not supported: `unsupported_operation`
- [~] Bulk delete / bulk set field - F/P; batch by `_id`. - not supported: `cross_shard`

### 15. Single-collection regression tests

Sharding must not worsen the current standard/columnar/timeseries.

- [x] `api_matrix_bench` - `parity_gate.py` x3, 0 failures; API ratios in `target/parity-gate/summary.md`.
- [x] `parity_ops_bench` - exit 0; backup reopen 0.742x, no panic (`data/appendix-b/section15-parity-ops.log`).
- [x] `mutation_matrix` - `delete_multi_1000` 1.148x, `update_multi_1000` 0.986x (`parity-gate-final.log`).
- [x] `point_mutation_bench` - depth-3 nested `$set`/`$unset` and exact delete match 1 document.
- [x] `find_filter_probe` - 100 rows: standard 33.004 ms, columnar 16.425 ms.
- [x] `parity_gate.py` - exit 0, failures=0 (`data/appendix-b/parity-gate-final.log`).
- [x] 646 lib and integration tests - `cargo test --workspace`: 55 suites, 0 failures.
- [x] Clippy `-D warnings`, `cargo fmt --check` - clean (`data/appendix-b/clippy-final.log`).

### 16. Sharded tests - functional

- [x] 1 shard: everything like single. - `nonodb-core/tests/shard.rs` 20/20.
- [x] 2 shards: routing, duplicate, cross-shard reject. - `sharded_point_ops_and_scatter_find`.
- [x] 10 shards: scatter, sort, limit, skip, cursor. - `sharded_skip_and_limit_are_applied_globally`.
- [x] Empty shards. - `sharded_empty_shards_do_not_break_scans_or_reopen`.
- [x] One shard unavailable. - `sharded_open_reports_missing_corrupt_and_incomplete_catalogs`.
- [x] Restart and catalog reopen. - `sharded_catalog_reopens_and_keeps_shards`.
- [x] Interrupted and resumed import. - `sharded_interrupted_batch_can_resume_after_reopen`.
- [x] Partial commit of `insert_many` and retry. - `sharded_insert_many_partial_failure_can_be_retried`.
- [x] Shard key change - explicit error. - `sharded_shard_key_change_is_rejected_in_place`.
- [x] Shard add/remove - only through a new catalog. - `sharded_add_or_remove_shard_requires_a_new_catalog`.

### 17. Sharded tests - parameters

For 10M and 100M, per shard and logical, cold/warm:

- [x] point read p50/p95/p99. - 1M p50 0.270/p95 0.493/p99 16.363 ms; 100M p50 0.014/p95 0.022/p99 12.654 ms (`s17-001-004-shard-*.log`).
- [x] `find` with limit, sort and skip. - 1M find_limit_100 1.056 ms, find_sort_skip 1074.297 ms; 100M find_limit_100 19.329 ms, find_sort_skip 86927.599 ms.
- [x] cursor further pages. - cursor drain in `functional-results-1m.json` (s02-006/007).
- [x] `count` and `aggregate`. - 1M count 0.226 ms, `$group` 44.613 ms; 100M count 25.986 ms, `$group` 325.690 ms.
- [x] `insert` and `insert_many` throughput. - sharded `insert_many`: 800 docs/batch in 69.174 ms (1M) and 10.742 ms (100M) (`s17-006-007-shard-write.log`, `s17-005-007-shard-write-100m.log`).
- [x] `update`/`delete` per `_id` and multi. - 1M update p50 0.940 ms, delete 1.075 ms; 100M update 0.842 ms, delete 1.085 ms; multi update/delete -> typed `sharded: update|delete not supported` (`s17-006-007-shard-write.log`, `s17-005-007-shard-write-100m.log`).
- [x] index build time. - sharded index build 3178.226 ms on 1M and 246707.747 ms on 100M (`s17-006-007-shard-write.log`, `s17-005-007-shard-write-100m.log`).
- [ ] search/fuzzy/vector TopK. - backlog T19b: real fuzzy/vector beyond the capability probe; search returns typed `unsupported_operation`.
- [x] backup/restore time and size. - sharded returns typed `unsupported_operation`.
- [x] replication lag. - sharded returns typed `unsupported_operation`.
- [ ] CPU, peak RSS, I/O, disk. - backlog T19b: 1M CPU 3.402 s user + 0.175 s sys, peak RSS 351 MB; no CPU/RSS measurement for 100M (disk 606 MB/1M and 59.7 GB/100M; `/proc/<pid>/io` unavailable).
- [x] no OOM or timeouts. - shard_bench 1M/100M with a memory limit finished exit 0.
- [x] comparison with 10M single and 10x10M shard baseline. - 10M single find 0.956 ms/agg 3254.876 ms; 100M sharded find100 15.377 ms/group 316.318 ms (`s17-013-*`).

## Known weaknesses / risks

- [ ] `insert_many` is not atomic across shards: partial commit when one shard
      fails (until outbox/2PC from phase 0 of the program).
- [ ] No global `_id` uniqueness beyond local checking.
- [ ] The catalog is visible before the import finishes.
- [ ] `trusted` (`NONODB_COLUMNAR_TRUSTED`) is a global env, not per-import.
- [ ] The `Suffix` shard key is test-only; production = `Hash`.
- [ ] The `ShardedCollection` handle cache has no limit/RAM bound - with 1000 shards
      it eats memory (`Phase 2A`).
- [ ] Segment compaction is per file, but without parallelism across shards.
- [ ] No rebalancing, splits, replication or per-shard failover.
- [ ] **T1 catalog metadata:** T1 recorded 12 of 15 rows over the 3.00x
      budget; T1c closes four of them (`get_collection_metrics` 371x→1.573x,
      `get_collection_columnar` 126x→1.063x, `index_status` 45x→1.172x,
      `backfill_collection_ttl` 7.796x→1.148x). The remaining TTL/retention
      rows and `retain_timeseries`'s 12.6 s remaining-count scan stay explicit
      FAILs owned by **T19d**. Numeric evidence:
      `docs/sharding-perf-baseline.md` (T1, T1c).
- [ ] **T19c measurement:** point p50/p95, find+limit, find+filter+sort and
      count exceed the 1.50x/3.00x contract on the 1M-vs-100M table; explicit
      FAIL, owner **T19d**. Evidence: `docs/sharding-perf-baseline.md`
      (T19c fixture-reuse audit).
- [ ] **T12a4 raw-source byte identity:** the frozen archive and every restore
      are byte-identical to each other and to the archive manifest, but raw
      `data/shard-perf-write/shard-NN/data.mdb` differs because backup compacts
      LMDB free pages (e.g. shard 00 3,476,058,112 vs 3,475,894,272 B);
      per-shard counts and totals match exactly. Changing this would require
      rebuilding the archive or disabling compaction, both out of scope.
      Evidence: `docs/sharding-perf-baseline.md` (T12a4).
- [ ] Deferred locator build does not exist yet (`Phase 3`).
- [x] **Section 15 - fixed (2026-12-06):** `parity_gate.py` exit 0,
      `delete_multi_1000` 1.148x, `update_multi_1000` 0.986x,
      `index_query/descending_ts` 1.017x; nested `$unset` and backup reopen
      pass. Evidence: `docs/appendix-b-report.md`.
- [ ] 124 Appendix B items are an explicit typed lack of support on sharded (`[~]`).
      In the option C report they are counted as `unsupported_operation`, not as PASS;
      in the parity program they remain backlog - see `docs/sharded-parity-program.md`.
- [ ] **`vault-000` - vault out of acceptance scope until sync with
      `upstream/main`.** This branch has the old model (whole-document
      encryption, no `field_vault.rs`); `upstream/main` has **per-field
      encryption with an explicit tenant field and deterministic equality
      indexes**. Drift: 90/170 commits, `docs/vault.md` 188+/393-,
      vault code 3667+/6474-. Vault items in the matrix would test a
      non-existent implementation, so they are absent.
      Design consequence: the shard key for a vault collection = the explicit
      tenant field; the decision belongs to phase 0/2 of the program.

## Order of the nearest work

Binding is the `Program: sharded = standard` section below and
`docs/sharded-parity-program.md`. Work in progress always lives in the goal file
under `.pi/goals/`; this document does not duplicate the queue.

Done (2026-12-06): fixing the segment write path and closing section 15
- evidence: [`appendix-b-report.md`](appendix-b-report.md).

## Program: sharded = standard (binding scope of further work)

Full program: [`docs/sharded-parity-program.md`](sharded-parity-program.md).

Rule: in the parity program `expected_error` **is not PASS** - it is backlog;
in Appendix B acceptance an explicit typed `unsupported_operation` is an acceptable
result (per the objective).
The goal of the program is to bring sharded to the same usefulness as single-collection
(0 `expected_error`, parity on 1M, no section 15 regressions).

Initial state (2026-12-06): 20 parity, **134 unsupported** (92 `expected_error`,
25 `http_expected_error`, 9 `http_api_expected_error`, 8 `mongo_expected_error`,
1 `mongo`), 31 pending/coverage gaps.

Phase order:

| phase | scope | sections | time |
|---|---|---|---|
0 | foundation: capability router, per-shard oplog, catalog with statistics, global uniqueness, outbox/2PC | - | ~2 weeks |
1 | broadcast: TTL, profile, settings, administration | s07, s10 | ~1 week |
2 | indexes and search (unique cross-shard) | s04 | ~2 weeks |
3 | query/cursor/lookup, non-mergeable aggregations, `$out`/`$merge` | s02, s03 | ~2 weeks |
4 | HTTP, Mongo wire, GUI, import with manifest | s11, s13, s14 | ~2 weeks |
5 | streams/watch/subscriptions/webhooks on the oplog | s08, s09 | ~3 weeks |
6 | history and versions | s06 | ~2 weeks |
7 | cross-shard graph (BFS scatter-gather, shortest_path, cypher subset) | s05 | ~5 weeks |
8 | replication and cluster (WAL shipping, failover, rebalance) | s12 | ~5 weeks |

Phase 0 blocks all the others. Phase 8 starts only after 0 and 3.

## Appendix C - 100% coverage of the feature surface (gap relative to Appendix B)

Appendix B measures **219 operations**. That is not the full product surface:
it does not cover the query language (stages, operators, window functions), CLI, PITR,
branching, workers, shadow mode, mTLS, limits, TCK or clients. To have
**100% coverage**, every item below must get a verdict: `[x]` parity,
`[~]` explicit lack of support (backlog), `[ ]` unexamined/FAIL.

| area | in Appendix B | new C items |
|---|---|---|
| C.1 aggregation stages | 3 | 25 |
| C.2 window and analytical functions | 0 | 12 |
| C.3 expression operators | 0 | 12 |
| C.4 filter operators | 4 | 11 |
| C.5 BSON types | 0 | 10 |
| C.6 indexes | 21 | 4 |
| C.7 SQL | 3 | 9 |
| C.8 Cypher | 1 | 8 |
| C.9 graph | 19 | 2 |
| C.10 streams/events | 26 | 2 |
| C.11 history | 5 | 1 |
| C.12 TTL | 9 | 1 |
| C.13 backup/import/CLI ops | 14 | 8 |
| C.14 PITR | 0 | 6 |
| C.15 branching | 0 | 7 |
| C.16 workers | 0 | 8 |
| C.17 MongoDB shadow | 0 | 5 |
| C.18 replication/cluster | 12 | 2 |
| C.19 auth/mTLS/permissions | 3 | 9 |
| C.20 multi-database | 3 | 2 |
| C.21 CLI | 0 | 12 |
| C.22 clients + TCK | 0 | 6 |
| C.23 GUI | 30 | 2 |
| C.24 limits and durability | 0 | 16 |
| C.25 monitoring | 4 | 5 |
| C.26 encryption/volume | 0 | 6 |
| C.28 multi-write semantics | 3 | 6 |
| C.29 timeseries on sharded | 3 | 12 |
| C.30 migration from MongoDB | 0 | 7 |
| C.31 adaptive writer / write profile | 0 | 5 |
| C.32 non-goals: identical rejection | 0 | 8 |
| **total** | **157** | **229** |

The remaining 62 Appendix B items (gate thresholds, sections 15-17, HTTP/Mongo/GUI rows)
do not belong to any C area - that is why the B column sums to 157, not 219.

One C item may group a family of features (e.g. "arithmetic" = 11 operators),
so the **number of C lines != the number of features**. Surface measured in `upstream/main`:

| surface | count | source |
|---|---|---|
| aggregation stages | 24 + 2 domain | table in `docs/api.md` + `$marketSession`, `$timeBucketGapfill` |
| unique `$...` names in Expressions + Group accumulators | 148 | `docs/api.md` (counted with `sort -u`, also includes stages) |
| API headings (operations + endpoints) | 126 | `docs/api.md` |
| CLI commands | 51 | `nonodb-cli/src/help.rs` |
| Mongo wire commands | 25 | `nonodb-daemon/src/mongo_wire.rs` |
| GUI pages | 36 | `docs/gui.md` (headings) + 30 rows of Appendix B section 14 |

Below are the items to close. Each = "on sharded: the same result as
single-collection or an explicit `unsupported_operation` with a backlog entry".

### C.1 Aggregation stages (24)

- [ ] `$match` with a per-shard index (pushdown before scatter).
- [ ] `$project` (include/exclude/rename/expressions) on sharded.
- [ ] `$addFields` / `$set`.
- [ ] `$unset` (single field and list).
- [ ] `$unwind` (with `preserveNullAndEmptyArrays`).
- [ ] `$group` with routing by group key (partial per shard + merge).
- [ ] `$bucket`.
- [ ] `$bucketAuto`.
- [ ] `$sortByCount`.
- [ ] `$replaceRoot` / `$replaceWith`.
- [ ] `$sample` (uniform distribution from N shards).
- [ ] `$facet` (each facet separately scatter-gather).
- [ ] `$lookup` (cross-shard join: 64 MiB budget, 10 000 values, pushdown
      direction per shard).
- [ ] `$unionWith` (same and other collection, also sharded).
- [ ] `$graphLookup` (cross-shard, depth limit).
- [ ] `$setWindowFields` (cross-shard partitioning = global order).
- [ ] `$densify`.
- [ ] `$fill` (`value`, `locf`, linear interpolation).
- [ ] `$out` (writing the result to a sharded collection - atomicity).
- [ ] `$merge` (matched/upsert/merge/replace/keepExisting per shard).
- [ ] `$sort` + `$skip` + `$limit` (global TopK and stability).
- [ ] `$count` as a stage.
- [ ] `$redact`.
- [ ] `$where` / `$function` (if supported - otherwise explicit `[~]`).
- [ ] `$marketSession` (domain stages).

### C.2 Window and analytical functions (31)

- [ ] `$sma`, `$ema`, `$expMovingAvg`.
- [ ] `$rsi`, `$macd`, `$bollinger`, `$vwap`, `$atr`.
- [ ] `$drawdown`, `$maxDrawdown`, `$sharpe`, `$sortino`, `$logReturns`.
- [ ] `$derivative`, `$integral`.
- [ ] `$histogram`, `$percentile`, `$median`.
- [ ] `$corr`, `$covariance`, `$regression`.
- [ ] `$stdDevPop`, `$stdDevSamp`.
- [ ] `$shift`, `$rank`, `$denseRank`, `$documentNumber`.
- [ ] `$counterAgg`, `$gaugeAgg`.
- [ ] `$timeBucketGapfill`.
- [ ] `$first`, `$last` in a window (global cross-shard order).
- [ ] `$push`, `$addToSet`, `$mergeObjects` (order and deduplication after merge).

Note: window functions depend on **global order** - the hardest
part of parity, because it requires a merge over a sorted stream from N shards.

### C.3 Expression operators (~90) - one item per family

- [ ] Arithmetic: `$add $subtract $multiply $divide $mod $pow $abs $ceil $floor $round $sqrt`.
- [ ] Comparisons: `$eq $ne $gt $gte $lt $lte $cmp`.
- [ ] Logical: `$and $or $not`.
- [ ] Conditional: `$cond $ifNull $switch`.
- [ ] String: `$concat $substr $substrCP $strLenCP $toLower $toUpper $trim $ltrim $rtrim $split $indexOfCP`.
- [ ] Arrays: `$size $arrayElemAt $slice $concatArrays $isArray $in $filter $map $reduce $arrayToObject $objectToArray`.
- [ ] Dates: `$dateAdd $dateSubtract $dateDiff $dateTrunc $dateToString $dateFromString $dateFromParts $dateToParts`.
- [ ] Types: `$type $literal $toInt $toLong $toDouble $toDecimal $toString $toBool $toDate $toObjectId`.
- [ ] BSON literals: `$oid $uuid $numberInt $numberLong $numberDouble $numberDecimal $timestamp $binary $regularExpression`.
- [ ] Variables: `$let $meta`.
- [ ] Regex: `$regexMatch $regexFind $regexFindAll`.
- [ ] `$elemMatch` in projection and filter.

### C.4 Filter operators (21)

- [ ] `$in` / `$nin` (10k values, routing by many keys).
- [ ] `$exists`, `$type`, `$regex` + `$options`.
- [ ] `$size`, `$all`, `$elemMatch` (multikey per shard).
- [ ] `$not`, `$and`, `$or`, `$nor` (DNF pushdown).
- [ ] `$expr` (blocks pushdown - must still work correctly).
- [ ] `$jsonSchema` (validation before or after routing).
- [ ] `$text` (BM25 with weights and sorting by score).
- [ ] `$geoWithin`, `$geoIntersects` (cross-shard = bbox per shard).
- [ ] `$near` / `$nearSphere` + `$maxDistance` / `$centerSphere` (global sort by distance).
- [ ] `$comment`, `$natural`.
- [ ] Semantics of a missing field and negation (`$ne`/`$nin` vs a missing field).

### C.5 BSON types (10)

- [ ] ObjectId: `_id` ranges, sorting, generation per shard without collisions.
- [ ] UUID (binary subtype 4), binary, timestamp.
- [ ] Decimal128: precision, ranges, sorting, aggregations.
- [ ] int32/int64: promotion and overflow in `$sum` from N shards.
- [ ] Dates: ms precision, time zones, Extended JSON (`$date`).
- [ ] Extended JSON canonical forms (`$numberInt` etc.) in cursors and export.
- [ ] NaN/Infinity and "special doubles" in indexes and sorting.
- [ ] `$type` with aliases (`number`, `int`, `long`, `double`, `decimal`).
- [ ] Keys with a dot and `$` in field names.
- [ ] Documents > 1 MiB -> `document_too_large` also on sharded.

### C.6 Indexes - 4 missing

- [ ] `describe_collection` (plan, index types, per-shard statistics).
- [ ] `sparse`, `partial_filter_expression`, `include` (covering) on sharded.
- [ ] Geo index (GeoJSON Point, grid lon/lat) on sharded.
- [ ] `reindex` + backfill on sharded (write-blocking or online).

### C.7 SQL (9)

- [ ] `SELECT`: projections, `WHERE`, `ORDER BY`, `LIMIT/OFFSET` cross-shard.
- [ ] `SELECT` with `GROUP BY` + `HAVING` (merge of partials).
- [ ] `SELECT` with JOIN (the `$lookup` equivalent).
- [ ] `SELECT` with subqueries.
- [ ] `INSERT` (VALUES, multi-row).
- [ ] `UPDATE`.
- [ ] `DELETE`.
- [ ] `EXPLAIN` / `explain_sql` (plan shows scatter and merge).
- [ ] Supported syntax + limits (`docs/sql.md`) and authorization.

### C.8 Cypher (8)

- [ ] `MATCH` with patterns and labels.
- [ ] `WHERE` (filters on nodes and edges).
- [ ] `RETURN` with aggregation.
- [ ] Variable-length paths (`*1..n`).
- [ ] `OPTIONAL MATCH`.
- [ ] `UNWIND`, `WITH`, `LIMIT`.
- [ ] Cross-shard semantics (graph cut across shards).
- [ ] Explicit `[~]` if read-only Cypher is not supported on sharded.

### C.9 Graph - 2 missing

- [ ] Cross-shard strategy: cut graph, replicated edge index, or explicit `[~]`.
- [ ] Graph parameters on sharded (BFS/analytics): section 17 has no graph row.

### C.10 Streams/events (2)

- [ ] Order and exactly-once after a merge from N shards (today `[~]`).
- [ ] Live subscription (connection-scoped), long-poll and continuous stream on sharded.

### C.11 History (1)

- [ ] `get_version` cross-shard: per-shard versions vs one timeline.

### C.12 TTL (0)

- [ ] (confirm) TTL per shard: independent reclaim, no duplicates.

### C.13 Backup/restore/import/CLI (8)

- [~] `backup-all` / `restore-all` for sharded collections (manifest of N shards); `nonodb-cli backup ROOT OUT` now copies a mixed root (single + sharded) in one manifest tree, restore is T12a2.
- [ ] `verify-backup` (checksum + count per shard).
- [ ] `compact` per shard (online, without blocking).
- [ ] JSON/CSV/NDJSON export from sharded (one stream, `_id` order).
- [ ] Import manifest + resume for sharded (`docs/sharding-phase3-import.md`).
- [ ] `restore` with catalog and missing-shard validation.
- [ ] Backup keys (`backup-keygen`, `/v1/backups/keygen`, `/secret`) vs shards.
- [x] Backup with segments: sidecars and the registry (`0x0f`) in the image (whole-root backup copies `seg/`, `colproj-*.bin`, and each shard `data.mdb` with SHA-256).

### C.14 PITR (6)

- [ ] `pitr` enable + retention per shard.
- [ ] Restore to timestamp (a consistent point in time for N shards).
- [ ] PITR metrics and alerts.
- [ ] PITR vs segments (`.seg` outside LMDB -> rollback).
- [ ] PITR vs replication (snapshot + oplog per shard).
- [ ] Limits and scope (`docs/pitr.md`).

### C.15 Branching (7)

- [ ] `branch` (CLI) / API: branch from snapshot.
- [ ] Copy-on-write on sharded (shared `.seg` or copies).
- [ ] List/delete branches.
- [ ] Isolation of branch writes vs main per shard.
- [ ] Limits (number of branches, space).
- [ ] Branch vs shard catalog (shard -> file map per branch).
- [ ] CI scenario (branch -> tests -> drop).

### C.16 Workers (8)

- [ ] Job-document model on sharded (distributed queue or per shard).
- [ ] Queue indexes (`status`, `run_at`, lease).
- [ ] Scheduling and lease/reclaim without double execution.
- [ ] `events` from workers vs streams.
- [ ] Python helper (should work unchanged).
- [ ] Security (job permissions on sharded).
- [ ] Retry and dead-letter.
- [ ] Throughput limits.

### C.17 MongoDB shadow (5)

- [ ] `mongodb-shadow` enable on a sharded collection.
- [ ] Order and idempotency of writes to the shadow.
- [ ] Limits (throughput, lag).
- [ ] Comparative test (count/checksum of shadow vs NonoDB).
- [ ] Disable and drain.

### C.18 Replication/cluster (2)

- [ ] `instances` / `promote` / `demote` vs shards (per-shard primary).
- [ ] Read-your-writes and lag per shard.

### C.19 Auth / mTLS / permissions (9)

- [ ] Roles and permissions per collection **and per shard**.
- [ ] mTLS: client certificate registration, revocation, rotation.
- [ ] Tokens: `scopes` on sharded.
- [ ] Rate limiting / quotas per shard.
- [ ] Vault headers (3 headers) - after `vault-000`.
- [ ] `rotate_vault_key` - after `vault-000`.
- [ ] Audit log: no tokens or vault material in logs.
- [ ] `authentication_failed` / `forbidden` consistent on sharded.
- [ ] `network`/firewall vs traffic between shards.

### C.20 Multi-database (2)

- [ ] Cross-database `$lookup`/`$unionWith` on sharded.
- [ ] `drop_database` with shards (cleanup of `.seg`, sidecars, catalog).

### C.21 CLI - 51 commands

Every command must have a verdict for sharded (today: 0 coverage):

- [ ] `ping ready capabilities server instances`
- [ ] `databases collections create-collection`
- [ ] `count find sql search-all`
- [ ] `indexes reindex inspect exec`
- [ ] `history ttl events`
- [ ] `stream streams subscribe subscriptions unsubscribe subscription-ping webhooks`
- [ ] `backup backup-all backup-keygen restore restore-all verify verify-backup compact`
- [ ] `replication`
- [ ] `branch binds`
- [ ] `map resize quota sync`
- [ ] `gui docs shell`
- [ ] `auth`

### C.22 Clients + TCK (6)

- [ ] Rust client (`nonodb-client`) on sharded: all methods.
- [ ] Python client (`docs/python-client.md`).
- [ ] Node.js and Go clients (examples from `docs/streams.md`).
- [ ] Routing of writes to the primary (client).
- [ ] TCK: `docs/tck-report.json` + `tck-baseline.json` run on sharded.
- [ ] MongoDB compatibility matrix (`docs/mongodb-compatibility.md`) x sharded.

### C.23 GUI - 8 missing

- [ ] Branching, Workers, PITR, Instances, Compact/Verify, Quota, Map resize, Shadow mode.
- [ ] Cross-shard indicators: shard count, per-shard size, lag, partial errors.

### C.24 Limits and durability (16)

- [ ] Body 4 MiB, timeout 30 s (`NONODB_REQUEST_TIMEOUT`).
- [ ] Document 1 MiB (`document_too_large`, 413).
- [ ] Search/fuzzy/vector limit: default 10, max 1000.
- [ ] `lookup` max 10 000 values, 64 MiB budget (`result_too_large`).
- [ ] Fuzzy candidates 5 000, vector 1-65 536 dimensions.
- [ ] Graph: 10 000 start ids, `max_depth` 64, node/edge limits, 64 MiB budget (`truncated`).
- [ ] `write_batch` bounded by request size (on sharded: split or reject).
- [ ] LMDB 1024 named DBs (`MDB_DBS_FULL`) - vs N shards x N databases.
- [ ] Durability `relaxed` vs flush: guarantees with N shards.
- [ ] `map_info` / `resize_map` per shard (map size vs N environments).
- [ ] Limit on the number of shards / open `Env`s (LMDB).
- [ ] Limit on catalog size and attach time.
- [ ] Limit on the number of indexes per collection.
- [ ] Limit on database/collection/shard name length.
- [ ] Behavior on overflow: error code and HTTP status identical to single.
- [ ] No silent truncation of results.

### C.25 Monitoring (5)

- [ ] `/metrics` and `/metrics/prometheus`: per-shard metrics.
- [ ] Per-collection metrics on sharded (aggregation from shards).
- [ ] `/readyz`, `/readyz/write` under partial shard availability.
- [ ] `capabilities` and `server` report the sharded mode.
- [ ] Alerts on partial commit and on a missing shard.

### C.26 Encryption / volume (6)

- [ ] Encryption at rest: LUKS/ZFS - whether `.seg` and sidecars are covered.
- [ ] Volume compression (ZFS/Btrfs) - whether `.seg` compresses and does not break CRC.
- [ ] Backup keys vs shards.
- [ ] `vault-000`: per-field model from `upstream/main` (out of scope until sync).
- [ ] Shard key = tenant field for vault collections (phase 0/2 design).
- [ ] Check that vault material does not reach logs, events and changes.

### C.28 Multi-write semantics (6)

Current state (`nonodb-core/src/shard.rs:914`): `insert_many` groups by shard, performs a **separate `write_txn` and separate commit** for each group, collects errors and returns
the first one as a plain `Err`. Consequences: partial write without information for
the client, `_id`s returned in shard order (not input order), retry after an error
creates duplicates. The `partial_commit` type exists in `protocol.rs`, but sharded
does not use it. In addition, `write_batch` remains in the separate `multi_write` group
(`cross_shard_atomicity_not_wired`), so the point-reader work cannot silently
"revive" non-atomic multi-shard writes.

- [ ] `partial_commit` with a per-shard report (`written: [{shard, ids}]`,
      `failed: {shard, code}`) instead of a bare error in `insert_many`.
- [ ] Returned `_id`s in input order, not in shard order.
- [ ] Idempotency: the client supplies `_id` or `idempotency_key`; retry does not duplicate.
- [ ] `write_batch` in a separate `multi_write` group with a verdict: best-effort +
      `partial_commit` (like MongoDB) or all-or-nothing after outbox/2PC.
- [ ] Cross-shard `update_multi` / `delete_multi`: per-shard report (how many
      changed/deleted, which shards failed).
- [ ] Limit on operations per batch and behavior on overflow (split or
      reject) - consistent with C.24.

### C.29 Timeseries on sharded (12)

Parity means: **the same operations and the same restrictions as single** - including
no document history and no TTL on buckets (`docs/timeseries.md`).

- [ ] `create_collection` with `timeseries: {timeField, metaField, granularity}`.
- [ ] `insert`/`insert_many`/`write_batch` into a timeseries collection (bucket per shard).
- [ ] `find`, `find_raw`, `count`, `explain`, projections, sort, `skip`/`limit`, `maxTimeMS`, hints.
- [ ] `expireAfterSeconds` (read-time) per shard: no duplicates, no leak.
- [ ] `retain_timeseries` + bucket compaction on N shards.
- [ ] Indexes on timeseries: `create/drop/reindex`, unique, text/fuzzy/geo/vector.
- [ ] `$search`, `$searchMeta`, `$vectorSearch` as stages on timeseries.
- [ ] `delete` by filter and `_id` (bitmap + locator) on sharded.
- [ ] `findAndModify` (`remove: true` and update with a row move).
- [ ] Rollups/gapfill: `$timeBucketGapfill`, `$densify`, `$fill` cross-shard.
- [ ] `verify_data_dir`/`seg verify` on the buckets of all shards.
- [ ] Bucket format and disk size: identical compression, no split buckets.

### C.30 Migration from MongoDB (7)

`docs/migration.md`: an automatic NDJSON importer with a manifest. On sharded it must
work the same, including validation and cutover.

- [ ] NDJSON -> sharded: partitioning by shard key, not by file.
- [ ] Manifest: checksums, document count, resume after interruption.
- [ ] Post-import validation: `count` + checksum per shard vs manifest.
- [ ] Cutover: no writes during the process, a consistent start point.
- [ ] Vault collection migration (after `vault-000`).
- [ ] Timeseries migration (bucketing on the target side).
- [ ] Limits and error reporting (`docs/migration.md` -> Important limits).

### C.31 Adaptive writer / write profile selection (5)

`docs/adaptive-writer.md`: choosing the write path based on observed
load. On sharded the decision must be **consistent for the whole collection**, not per
shard at its own whim.

- [x] Profile selection recorded in the catalog as `write_profile` (`standard`, `columnar`, or `segment`); the adaptive choice is explicit and survives settings changes.
- [x] Decision per collection, propagated to all shards (no drift); `set_write_profile`/`set_collection_columnar` republish once and every shard reports the catalog value.
- [ ] Path-selection metrics per shard and in aggregate.
- [ ] Benchmark: adaptive mode on sharded is not worse than a manual choice.
- [x] Profile change on the fly: no data loss, no mixed formats (T1 live legacy/segment switch test).

### C.32 Non-goals: identical rejection as single (8)

`docs/roadmap.md` (Non-goals) and `docs/mongodb-compatibility.md` declare what the
product **does not do** even on single-collection. On sharded the criterion is not
"it must work" but **"it rejects the same way"**.

- [ ] `$where`, `$function` (no JS) - the same error as single.
- [ ] Collation per query/index - the same error.
- [ ] Sessions, retryable writes, multi-document transactions - the same error.
- [ ] Change streams (as a Mongo feature) - the same error.
- [ ] Server-side JavaScript - the same error.
- [ ] Cross-database queries/transactions - the same error (relates to C.20).
- [ ] Network filesystem as instance root - the same error.
- [ ] `mongosh` as a client - the same response as single.

### C.27 Deployment (informational, no items)

`docs/docker-compose.md`, `systemd`, `raspberry-pi`, `free-tier` - they are not
API features, but with sharded they require N processes: to check once,
at the end, not per feature.
