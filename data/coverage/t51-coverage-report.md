# T51 — final sharded coverage report

Audit of the sharded waves **T38d, T40, T41, T43, T44, T45, T46, T49 and T50**
on `wip/t35-typed-partials` at `cb3f708`. The per-operation table is
[data/coverage/t51-coverage-matrix.md](t51-coverage-matrix.md).

## Counts

| Status | Rows |
|---|---:|
| PASS | 107 |
| EXPECTED_ERROR | 16 |
| NOT_RUN | 9 |
| DEFERRED | 8 |
| **Total** | **140** |
| FAIL | **0** |

Per wave:

| Wave | Rows | PASS | EXPECTED_ERROR | NOT_RUN | DEFERRED |
|---|---:|---:|---:|---:|---:|
| T38d search | 31 | 26 | 3 | 2 | 0 |
| T40 aggregation | 21 | 19 | 1 | 0 | 1 |
| T41 indexes | 11 | 10 | 1 | 0 | 0 |
| T43 writes | 14 | 10 | 3 | 1 | 0 |
| T44 reshard | 9 | 6 | 1 | 1 | 1 |
| T45 backup/restore/repair | 12 | 8 | 4 | 0 | 0 |
| T46 observability | 6 | 5 | 0 | 1 | 0 |
| T49 TTL/retention/compact | 10 | 7 | 1 | 2 | 0 |
| T50 replication/GUI | 25 | 16 | 2 | 2 | 5 |
| Deferred scale | 1 | 0 | 0 | 0 | 1 |

## Exact deferred items

These are `DEFERRED`, not PASS, and each carries a number and a reason.

| id | item | owner | number | reason |
|---|---|---|---|---|
| A21 | Heavy accumulators at 100M | T42 | 100,000,000 documents; 0 measured | Implemented/tested at small and 1M scale; the 100M memory proof is outside the no-100M constraint. |
| D01 | 100M and vector scale | T47 | 0 of 100,000,000 documents measured | No 100M run and no vector fixture; no 100M/vector PASS is claimed. |
| R09 | Daemon META-DB registry after offline reshard | T44 | 1 registry copy per database | The CLI updates `catalog.json`; the daemon `META_DB` copy is not rewritten. Accepted limitation, no routing bug. |
| P21 | Per-shard ACK/min-ack propagation into primary safe pruning | T50 | 0 per-shard ACKs consumed by prune | Not wired; the standard database-log ACK remains authoritative. |
| P22 | Daemon per-shard prune endpoint | T50 | 1 endpoint; shard logs not covered | Core `prune_replication_through` exists and is tested, but `/v1/replication/prune` prunes only the standard store. |
| P23 | Shard bootstrap file-resume | T50 | All shard files per attempt | Bootstrap is marker-protected but transferred in multiple HTTP requests; interruption restarts instead of resuming a file. |
| P24 | GUI browser E2E for sharded replication | T50 | 0 browser E2E runs | The GUI is parser/contract-tested only. |
| P25 | `sharded_status` index presence from filesystem | T50 | 0 shard index directories re-checked | Index presence comes from catalog metadata, not a filesystem re-check. |

## NOT_RUN (no PASS claimed)

These are implemented or claimed but have no committed automated test or
measurement in the repository:

| id | item | owner | evidence gap |
|---|---|---|---|
| S30 | Hybrid search 1M measurement | T38d | Frozen 1M fixture has no graph definition; functional test only. |
| S31 | Vector measurement on frozen 1M | T38d | 0 vector fields, 0 vector indexes. |
| W12 | Mongo sharded insert `request_id` | T43 | Code accepts the field; no wire retry test. |
| R08 | CLI `shard-add`/`shard-resume`/`shard-rollback` | T44 | CLI exists; no committed CLI invocation test. |
| X03 | Maintenance worker sweeps sharded TTL | T49 | Core sweep is tested; daemon-worker wiring is not directly asserted. |
| X10 | TTL deletes captured by the replication log | T49 | Sweeper sets replication origin; no end-to-end sharded TTL replication test. |
| P18 | Daemon shard HTTP endpoints | T50 | Endpoints implemented; no committed daemon integration test. |
| P20 | Daemon promotion/auto-failover shard-catch-up gate | T50 | Gate implemented; core promotion tests exist, no daemon-level gate test. |
| O06 | Slow-query threshold and guards | T46 | Documented contract only. |

## Bounds and honesty rules

- No standard-profile comparison was made.
- No 100M measurement was made; T42 and T47 are DEFERRED.
- No row is PASS without a committed test or measurement artifact.
- `EXPECTED_ERROR` rows are deliberate typed refusals/limits, not failures.
- The only executed full-workspace test log in the repository predates T40
  (`data/coverage/post-t38d-tests.log`). T51 did not run cargo build/test, so
  PASS means the wave's committed test/artifact verifies the row, not that T51
  re-ran it.
- Deferred and NOT_RUN work is listed in [docs/known-gaps.md](../../docs/known-gaps.md).

## Verification notes

- T38d matrix/artifacts were checked against
  `data/coverage/sharded-search-matrix.json`,
  `data/coverage/t38d-sharded-search-evidence.json`,
  `data/coverage/t38d-reindex-resume-1m.json` and the report.
- T40/T41/T43/T44/T45/T46/T49/T50 rows were checked against the committed
  tests and commits named in the matrix, not against wave summaries.
- The sharded contract in `docs/sharding-backend-contract.md` is used as the
  product contract; current tests are the source of truth where the document
  is older than the implementation.
