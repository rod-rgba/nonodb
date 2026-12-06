# Program: sharded = standard (full usability)

Goal: a sharded collection must achieve **the same usability as single-collection**.
`expected_error` is not a PASS result in the parity program - it is backlog. In Appendix B acceptance an explicit typed `unsupported_operation` is acceptable.

Initial state (Appendix B, 2026-12-06):

| result | count |
|---|---:|
parity (identical result) | 20 |
`expected_error` (explicit lack of support) | 134 |
pending / coverage gaps | 31 |
other (exec/api/shape/metadata) | 29 |

Distribution of `expected_error` per Appendix B section:

| section | items | scope | difficulty |
|---|---:|---|---|
s01 CRUD | 3 | CRUD leftovers on sharded | low |
s02 query/cursor/lookup/watch | 5 | cursor pagination, $lookup, watch | medium |
s03 aggregations | 4 | $lookup/$out/$merge, aggs beyond partials | medium |
s04 indexes and search | 16 | per-shard indexes, unique cross-shard, search/vector | medium-high |
s05 graph | 19 | get_graph, traverse, shortest_path, cypher, neighbors | high |
s06 history and versions | 5 | per-shard versions + merge | medium |
s07 TTL/profile/settings | 12 | broadcast per shard | low |
s08 streams | 16 | change streams, resume token | high |
s09 subscriptions and webhooks | 10 | coordinator, dedupe, order | high |
s10 administration | 1 | leftover | low |
s11 HTTP/backup/import/restore | 8 | sharded endpoints, import with manifest | medium |
s12 replication and cluster | 12 | WAL shipping, failover, rebalance | very high |
s13 Mongo wire | 8 | routing, cursors, $lookup broadcast | medium-high |
s14 GUI | 15 | HTTP endpoints called by the GUI | low (after HTTP) |

## Phase 0 - foundation (blocks everything)

Without it, every feature will be patched separately.

1. **Query router** - capability registry per operation: `single-shard`, `scatter-gather`,
   `needs-coordinator`, `unsupported`. Today the decision is scattered across `shard.rs`/`columnar.rs`.
2. **Per-shard oplog** - an ordered change log (seq, ts, op, doc id, payload, retention).
   Foundation for s08 (streams), s09 (webhooks), s12 (replication), s06 (history).
3. **Global catalog with statistics** - per shard: rows, min/max per column, size,
   zones (zone maps). Foundation for pruning and the planner.
4. **Global uniqueness** - key reservation (distributed unique) for a unique index
   and cross-shard `_id`; without it s04 and s13 make no sense.
5. **Cross-shard write protocol** - outbox + idempotent retry (or 2PC) for `write_batch`,
   `$out`, `$merge`, transactions.

Phase 0 gate: the `capability` for every Appendix B item is computable from the code
(one registry), not from the document.

## Phase 1 - broadcast (s07, s10) ~3-5 days

TTL, profile, collection settings, database administration: execution on all shards,
aggregation of responses, explicit differences (e.g. per-shard TTL may differ by seconds).
Gate: 0 `expected_error`, response parity.

## Phase 2 - indexes and search (s04) ~1-2 weeks

Per-shard indexes with routing by field, `create/drop/list`, uniqueness through global
reservation, text/vector search as scatter-gather with k-way merge.
Search compares **documents and score values** (BM25), not just the `_id` set.
Gate: plan and result parity, cross-shard unique enforced.

**Vault: out of scope until sync with `upstream/main`** (`vault-000`).
`upstream/main` has per-field encryption with an explicit tenant field and
deterministic equality indexes - for sharded this means shard key =
tenant field and per-shard equality indexes. This branch still has the whole-document
encryption model and no `field_vault.rs`; vault items
enter the matrix only after the merge with `upstream/main`.

## Phase 3 - query, cursor, lookup, aggregations (s02, s03) ~2 weeks

Cursor pagination with k-way merge and stable sorting, `$lookup` as a broadcast join
(for small right sides) or a hash join with materialization, `$out`/`$merge` through
the outbox, non-mergeable aggregations through the coordinator.
Gate: parity on 1M for all shapes, cross-shard `$lookup` with a two-shard test.

## Phase 4 - HTTP, GUI, Mongo wire (s11, s14, s13) ~2 weeks

Exposing the router through HTTP and Mongo wire: query routing, cursors, `getMore`,
`$lookup`, errors. The GUI gets the same because it calls these endpoints.
Import with manifest and resume; backup/restore per shard with a global snapshot.
Gate: parity of HTTP and Mongo response bodies for the same queries.

## Phase 5 - streams, watch, subscriptions, webhooks (s08, s09) ~3 weeks

On the oplog from phase 0: change streams with resume token, watch (single and cross-shard),
subscriptions with dedupe and per-shard ordering guarantee, webhooks with retry and DLQ.
Gate: no lost or duplicated events on restart; resume after a disconnect.

## Phase 6 - history and versions (s06) ~2 weeks

Per-shard versions, time-travel queries with merge by ts, retention.
Gate: parity for `as_of` and the version list.

## Phase 7 - cross-shard graph (s05) ~4-6 weeks

This is not an `expected_error` to unwind, but a new component:
- edges sharded by `from`, with a reverse replica (or a bidirectional index),
- BFS scatter-gather with a hop limit and a budget (fan-out control),
- `shortest_path`/`all_shortest_paths` through bidirectional BFS with a coordinator,
- `cypher` as a subset: MATCH with a bounded pattern, no unbounded paths.
Gate: result parity on a graph of 1M nodes / 5M edges, p95 <= 2x single.

## Phase 8 - replication and cluster (s12) ~4-6 weeks

WAL shipping from the oplog, follower per shard, failover, rebalancing, read preference.
Gate: loss of one node without data loss, failover < 30 s, no split-brain.

## Program rules

- Every phase: 0 `expected_error` in its section, parity on 1M, thresholds from Appendix B.
- Section 15 (single-collection) must not regress - gate before every phase.
- `expected_error` in the parity program = backlog, not PASS; in Appendix B acceptance it is an acceptable result.
- Replication (phase 8) starts only after phase 0 (oplog) and phase 3 (query).
