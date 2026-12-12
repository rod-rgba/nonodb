# Known gaps

Deferred or unverified sharded work. Each item is `DEFERRED` or `NOT_RUN`, not
a PASS. The full audit is [data/coverage/t51-coverage-matrix.md](../data/coverage/t51-coverage-matrix.md).

## Deferred

### T42 — heavy accumulators at 100M

Status: DEFERRED. Owner: T42.

Reason: accumulators are implemented and tested at small/1M scale, but the 100M
sidecar/vector memory proof cannot be produced under the current no-100M
constraint. Do not claim a 100M PASS. Number: 100,000,000 documents; 0 measured.

Next: measure bounded sidecar memory and per-accumulator spill only when a 100M
run is explicitly allowed.

### T47 — 100M and vector scale

Status: DEFERRED. Owner: T47.

Reason: no 100M run and no vector fixture. The frozen 1M fixture has 0 vector
fields and 0 vector indexes. Number: 0 of 100,000,000 documents measured.

Next: build a vector-bearing fixture and run scale measurements only when a
100M run is explicitly allowed.

### T44 — daemon META-DB registry after offline reshard

Status: DEFERRED. Owner: T44.

Reason: the CLI reshard path updates `catalog.json`; the daemon `META_DB`
registry copy is not rewritten. This is not a routing bug, but runtime META-DB
sync still needs to be added. Number: 1 registry copy per database.

### T50 — per-shard ACK/min-ack and pruning

Status: DEFERRED. Owner: T50.

Reason: per-shard ACK/min-ack propagation into primary safe-pruning is not
wired; the standard database-log ACK remains authoritative. The core
`prune_replication_through` function prunes shard logs and is tested, but the
daemon `/v1/replication/prune` endpoint still prunes only the standard store.
Numbers: 0 per-shard ACKs consumed by prune; 1 prune endpoint without shard-log
coverage.

### T50 — shard bootstrap resume

Status: DEFERRED. Owner: T50.

Reason: shard bootstrap is marker-protected but transferred in multiple HTTP
requests. An interrupted bootstrap restarts instead of resuming files. Number:
all shard files per attempt.

### T50 — GUI and status verification

Status: DEFERRED. Owner: T50.

Reason: the GUI is parser/contract-tested, not browser E2E. `sharded_status`
index presence comes from catalog metadata, not a filesystem re-check. Numbers:
0 browser E2E runs; 0 shard index directories re-checked.

## Not run (no PASS claimed)

The following are implemented or claimed but have no committed automated test
or measurement:

- T38d: hybrid search 1M measurement (no graph definition in the frozen 1M
  fixture).
- T38d: vector measurement on the frozen 1M fixture (0 vector fields/indexes).
- T43: Mongo sharded insert `request_id` retry path (code exists, no wire test).
- T44: CLI `shard-add`/`shard-resume`/`shard-rollback` invocation (code exists,
  no CLI test).
- T46: slow-query threshold/guards test (documented contract only).
- T49: maintenance-worker sweep of sharded TTL (core sweep tested; daemon wiring
  not directly asserted).
- T49: end-to-end replication of sharded TTL deletes (origin is set, no
  replication assertion).
- T50: daemon shard HTTP endpoints (implemented, no daemon integration test).
- T50: daemon promotion/auto-failover shard-catch-up gate (implemented; core
  promotion tests exist, no daemon-level gate test).
