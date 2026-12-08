# Coverage instrument — reconnaissance and extensions

## Existing implementation read before editing

| area | file / function | how it is used |
|---|---|---|
| Appendix-B oracle | `scripts/appendix_b_harness.py` (`Harness`, `supported_cases`, `unsupported_cases`) | Captured the raw single-vs-3-shard baseline at build `8bec0d2`; no product code changed for the capture. |
| Matrix source | `docs/appendix-b-matrix.json` (219 records) | Identity anchor for every row. It is never edited by this work. |
| API registry | `nonodb-daemon/src/protocol.rs` (`Request::op_name`) | Canonical API operation names, merged into matrix identities. |
| Sharded catalog | `nonodb-core/src/shard.rs` (`ShardCatalog`, `ShardedCollection::create/open`) | Read and extended only through the existing catalog/registration path. |
| Sharded guard registry | `nonodb-daemon/src/sharding.rs` (`unsupported_for_op`, `try_execute`) | Typed-error reasons and owners in `before/after`. |
| Fixture archive | `scripts/fixture_archive.py`, `nonodb-cli restore` | 100M write runs restore the frozen archive; no `cp -a` write path. |
| 1M source | `data/lookup-single-1m/lookup_bench` | Export is read-only; target fixture is written through the daemon API. |
| CLI backup/restore | `nonodb-cli backup`, `restore`, `compact`, `verify`, `branch` | Tier-C whole-system measurements. |

## Files and functions extended by this goal

- `scripts/coverage/freeze_golden.py` — freezes `data/golden/appendix-b-single.json` from the pre-change harness capture; `--verify` is read-only.
- `scripts/coverage/enumerate.py` — merges matrix, API, CLI, GUI, wire, SQL, Cypher and client documents by operation identity and enforces the two-way orphan guard.
- `scripts/coverage/matrix.py` — classifies every row from the frozen golden plus the live harness and computes per-surface coverage.
- `scripts/coverage/export_lookup_jsonl.py` — read-only export of the frozen 1M source.
- `scripts/coverage/build_comparable.py` — builds `data/comparable-1m` once through the daemon API; writes `manifest.json` with per-shard counts and shape comparison.
- `scripts/coverage/measure_tier_a.py`, `combine_measurements.py` — 1M/100M tier-A reads, three runs, medians.
- `scripts/coverage/measure_tier_b.py`, `combine_tier_b.py` — named scaling-sensitive writes on disposable archive restores.
- `scripts/coverage/measure_tier_c.py` — whole-system CLI operations, once end to end.
- `scripts/coverage/cargo_sharded.py` — runs the existing workspace with `NONODB_TEST_SHARDED=1`.
- `scripts/coverage/report.py` — renders `data/coverage/report.md`.
- `nonodb-core/examples/register_sharded.rs` — restores the catalog/META registration after an archive restore; it calls the existing `Store::register_sharded`, not a second sharding implementation.
- `nonodb-core/examples/shard_import.rs` — added `SHARD_KEY` env selection so the existing importer can build the suffix-key fixture.
- `nonodb-core/src/shard.rs` test `catalog_v2_json_round_trips` — under `NONODB_TEST_SHARDED=1` creates a ten-shard catalog instead of a one-shard smoke.

## Reused, not reimplemented

- Catalog creation/registration, shard routing, metadata guards, archive restore, backup, verify and compact all call the existing implementation listed above. The coverage code only enumerates, invokes, and records.
