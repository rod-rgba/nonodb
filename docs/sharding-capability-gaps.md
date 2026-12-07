# Sharded capability gaps (Appendix B)

Unsupported sharded operations never fall back to a single collection. They
return the typed prefix:

```text
sharded: <function> not supported (<reason>)
```

The daemon maps this to `code: "unsupported_operation"` and includes
`operation`, `group`, `reason`, and `catalog_version`/`shard_count` details.
`NONODB_AGGREGATE_ALLOW_SCAN=1` only enables the explicit general `$group`
scan; it does not enable any row below.

## API / core surface

| Function/group | Error | Covered by |
|---|---|---|
| `batch`, `write_batch`, `find_and_modify`, `lookup`, `explain_lookup` | `sharded: <fn> not supported (point_read/...)` | `nonodb-daemon/src/appendix_b_parity.rs`; `data/appendix-b/functional-results.json` |
| `sql`, `explain_sql` | `sharded: sql not supported (sql_without_shard_key)` | parity table + harness `s03-002` |
| `explain` | `sharded: explain not supported (no_global_plan)` | parity table |
| `cursor_aggregate` | `sharded: cursor_aggregate not supported` | parity table |
| `watch` | `sharded: watch not supported (no_global_sequence)` | parity table |
| text/fuzzy/vector index/search/reindex | `sharded: <fn> not supported (search/... )` | parity table; harness `s04-005..s04-020` |
| `index_status` | supported: global build progress plus per-shard index listing (T1) | harness `s04-008` |
| `$lookup`, `$unwind`, `$facet`, `$bucket` and non-mergeable `$group` accumulators | `sharded: <stage> not supported (...)` | `nonodb-core/tests/shard.rs`; harness `s03-004` |
| graph (`get_graph`, `traverse`, `shortest_path`, `cypher`, jobs, `neighbors`, ...) | `sharded: <fn> not supported (cross_shard_traversal)` | parity table; harness graph rows |
| TTL/timeseries/columnar metadata (`set/get_collection_ttl`, `backfill_collection_ttl`, `retain_timeseries`, timeseries/columnar/write-profile metadata) | supported through the catalog and every shard; `retain_timeseries` deletes the shared cutoff on every shard; `write_profile` is `standard`, `columnar`, or `segment` (T1) | harness `s07-*`; `docs/sharding-perf-baseline.md` (T1) |
| events/subscriptions/webhooks (`set/get_collection_events`, `create_subscription`, webhooks, ...) | `sharded: <fn> not supported (no_global_sequence)` | parity table; harness `s09-*` |
| streams (`create_stream`, groups, dead-letter, stats, ...) | `sharded: <fn> not supported (no_global_sequence)` | parity table; harness `s08-*` |
| Mongo wire data commands with any sharded collection in the store | `sharded: <command> not supported` | `nonodb-daemon/src/mongo_wire.rs`; `functional-results.json` `s13-*` |
| transactions across shards | `sharded: <command> not supported` / `cross_shard` for exact-key violations | `mongo_wire.rs`; `shard.rs` tests |

## HTTP pages / endpoints

Any store containing a sharded collection rejects backup, import, restore and
replication HTTP endpoints with `501` and the same `sharded: <feature> not
supported` prefix. Health, readiness, metrics, capabilities, server, network
and auth summary endpoints remain available.

| Endpoint group | Error | Covered by |
|---|---|---|
| `/v1/backups*` | `sharded: backup not supported` | harness `s11-007..s11-010`, `s14-008` |
| `/v1/import*` | `sharded: import not supported` | harness `s11-011..s11-012`, `s14-009`, `s14-029` |
| `/v1/restore*` | `sharded: restore not supported` | harness `s11-013..s11-014` |
| `/v1/replication*` | `sharded: replication not supported` | harness `s12-*`, `s14-013..s14-014` |
| `/gui/cluster/status` | served by the replication guard above (no silent cluster view) | harness `s12-010` |

## Admin / storage metadata

When the database contains at least one sharded collection, these global
handlers would otherwise read only the main `Store` and silently omit shard
data. They now fail closed with the exact typed prefix instead:

| Operation | Error |
|---|---|
| `database_stats` | `sharded: database_stats not supported` |
| `get_quota` | `sharded: get_quota not supported` |
| `set_quota` | `sharded: set_quota not supported` |
| `sync` | `sharded: sync not supported` |
| `map_info` | `sharded: map_info not supported` |
| `resize_map` | `sharded: resize_map not supported` |
| unique `create_index` / `create_indexes` | `sharded: create_index(es) not supported` |

GUI Dashboard/Storage/settings inherit these errors instead of showing
incomplete main-store numbers.

## Intentional typed errors

`cross_shard` remains for upsert and duplicate `_id` conflicts that need an
exact single shard. Multi-shard `update`/`delete` now return
`sharded: update|delete not supported`. These are documented and tested.
