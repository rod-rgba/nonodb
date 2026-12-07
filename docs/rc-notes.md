# NonoDB 0.39 RC — sharded storage

Status: **release candidate**, not stable. The stable line without sharding is
`main` (0.38.x). This document is required for every `v0.39.0-rc.N` tag.

## What this is

`main` plus the sharding layer: sharded catalog, `ShardedCollection`, N
independent `Store`/LMDB environments, `.seg` segments as the default storage
for new columnar collections.

## Parity — the numbers you must know before enabling

The Appendix B matrix (`docs/appendix-b-report.md`) has 219 rows:

| outcome | rows | meaning |
|---|---|---|
**parity** | 72 | behaves exactly like single-collection |
**explicitly unsupported** (`unsupported_operation`) | 124 | **does not work**; returns an error with a reason, never a silent fallback |
FAIL | 23 | explicit gate/backlog failures, including gate-001..004 |

**124 is not success** — it is backlog. The report has three mechanical
categories, not a binary status, and gate-001..004 remain explicit FAIL against
the original single-store baseline.

Section 15 (single-collection regressions): **8/8 PASS** — segments do not break
standard/columnar/timeseries.

## What is missing (deliberately, in this RC)

- graph and Cypher (18 rows) — `cross_shard_traversal`
- streams, events, subscriptions, webhooks (27) — no global sequence
- search: fuzzy / vector / BM25 / hybrid (15) — merge semantics undefined
- replication, PITR, branching, MongoDB shadow — after the oplog
- sharded timeseries, workers, MongoDB migration, vault (per-field)
- `write_batch` on sharded — all-or-nothing needs 2PC
- Mongo wire: cross-shard transactions

## How to enable

Sharding is **opt-in through the catalog**: a collection becomes sharded only
when a sharded catalog exists. Every other instance behaves like 0.38.

## Rollback (practised before the tag, not just described)

1. Sharded collection: remove the sharded catalog — data stays in the shards on
   disk, but is no longer visible through the API. **There is no automatic
   merge back into a single store.**
2. Columns: `storage=legacy` instead of `segment` (per-collection rollback).
3. Backup: keep the `docs/appendix-b-report.md` artifact together with the tag.

## Promotion gates for 0.39.0 (stable)

1. `scripts/parity_gate.py --docs 20000 --runs 3` → exit 0.
2. Section 15: 8/8 PASS.
3. This document current (72/124/23 table matches the report).
4. One week of dogfooding: dev123 + masdriv dev.
5. Rollback rehearsed on a copy, not only written down.

## Versioning

- tag: `v0.39.0-rc.1`, `-rc.2`, … (`0.39.0rc1` in PEP 440)
- images: `:rc`, never `:latest`
- `main` stays on 0.38.x until promotion; hotfixes go to `main` and are merged
  up into `shard/integration`
