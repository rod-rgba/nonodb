# T51 — sharded coverage matrix

Final audit for the sharded feature waves **T38d, T40, T41, T43, T44, T45,
T46, T49 and T50**, on branch `wip/t35-typed-partials` at `cb3f708`.

Scope is the supported sharded surface delivered or changed by those waves. It
is **not** a standard-profile comparison and it makes **no 100M claim**.
`data/shard-perf-write` was not read or measured.

Status meaning:

| Status | Meaning |
|---|---|
| `PASS` | A committed automated test or a committed measurement artifact verifies the row. |
| `EXPECTED_ERROR` | A committed test verifies the typed rejection/limit; the operation is deliberately unsupported or bounded. |
| `NOT_RUN` | The implementation exists, but no committed automated test or measurement verifies it; no PASS is claimed. |
| `DEFERRED` | Explicitly out of scope for this wave, with an owner, a number and a reason. |

T51 did not execute cargo build/test because the task forbids it. `PASS` therefore
means "verified by the committed test/artifact named in the row at the wave
commit", not "re-run by T51". The only executed full-workspace logs predate
T40; no post-T50 workspace log exists in the repository.

## T38d — sharded search

| id | feature | status | evidence | owner | notes |
|---|---|---|---|---|---|
| S01 | create text index | PASS | `shard_search.rs::sharded_search_index_crud_and_reindex`; `39b3e9e` | T38d | Per shard. |
| S02 | drop text index | PASS | `shard_search.rs::sharded_search_index_crud_and_reindex`; `39b3e9e` | T38d | Per shard. |
| S03 | list text indexes | PASS | `shard_search.rs::sharded_search_index_crud_and_reindex`; `39b3e9e` | T38d | Union over shards. |
| S04 | create fuzzy index | PASS | `shard_search.rs::sharded_search_index_crud_and_reindex`; `39b3e9e` | T38d | Per shard. |
| S05 | drop fuzzy index | PASS | `shard_search.rs::sharded_search_index_crud_and_reindex`; `39b3e9e` | T38d | Per shard. |
| S06 | list fuzzy indexes | PASS | `shard_search.rs::sharded_search_index_crud_and_reindex`; `39b3e9e` | T38d | Union over shards. |
| S07 | create vector index | PASS | `shard_search.rs::sharded_search_index_crud_and_reindex`; `39b3e9e` | T38d | Per shard. |
| S08 | drop vector index | PASS | `shard_search.rs::sharded_search_index_crud_and_reindex`; `39b3e9e` | T38d | Per shard. |
| S09 | list vector indexes | PASS | `shard_search.rs::sharded_search_index_crud_and_reindex`; `39b3e9e` | T38d | Union over shards. |
| S10 | search index status | PASS | `shard_search.rs::sharded_search_index_crud_and_reindex`; `t38d-sharded-search-evidence.json` | T38d | 10/10 shards, text+fuzzy, vector 0 on frozen 1M. |
| S11 | reindex | PASS | `shard_search.rs::sharded_search_index_crud_and_reindex`; `6a27dc0` | T38d/T41 | Per-shard serial reindex. |
| S12 | resumable reindex with per-shard progress | PASS | `shard_reindex_resume.rs::sharded_reindex_resumes_after_restart_with_per_shard_progress`; `t38d-reindex-resume-1m.json` | T38d/T41 | 1M: stopped after 3/10, resumed 7, 30 indexes. |
| S13 | search | PASS | `shard_search.rs::sharded_search_matches_local_ids_and_is_deterministic` | T38d | Global merge, deterministic `_id` tie-break. |
| S14 | search_all | PASS | same test | T38d | Dedup and candidate count. |
| S15 | fuzzy | PASS | same test | T38d | Matches local reference ids. |
| S16 | vector_search | PASS | same test | T38d | TopK 4, deterministic tie-break. |
| S17 | hybrid_search | PASS | `shard_search.rs::sharded_hybrid_search_merges_and_deduplicates` | T38d | 3-shard graph, 12 nodes merged, limit 10. |
| S18 | `$search` aggregation stage | PASS | `shard_search.rs::sharded_search_aggregation_stage_is_explicit` | T38d | 3 matched rows. |
| S19 | `$searchMeta` exact count | PASS | `shard_search.rs::sharded_search_meta_counts_every_match_exactly`; `t38d-sharded-search-evidence.json` | T38d | 2,400 functional; 1,000,000 exact on 1M, `capped=false`. |
| S20 | `$searchMeta` facets | PASS | `shard_search.rs::sharded_search_meta_counts_every_match_exactly`; `t38d-sharded-search-evidence.json` | T38d | status 2 buckets and tenant 1,000 buckets sum to 1,000,000. |
| S21 | `$vectorSearch` stage | PASS | `shard_search.rs::sharded_search_meta_and_vector_stage_are_global` | T38d | Global limit 4, ids c,d,a,b. |
| S22 | replayable shallow pagination | PASS | `shard_search.rs::sharded_search_page_replay_is_stable_and_lossless` | T38d | 2 pages, 3 rows, no loss or duplicate. |
| S23 | deep pagination | PASS | `shard_search.rs::sharded_search_deep_pagination_replays_without_truncation`; `t38d-sharded-search-evidence.json` | T38d | 2,500 functional rows paged at 400; 1M skip=50,000 limit=10 replays identically. |
| S24 | page beyond `MAX_SEARCH_PAGE` | EXPECTED_ERROR | `t38d-sharded-search-evidence.json::deep_page_budget` | T38d | skip 999,990 + limit 10 > 100,000 row budget; typed page-budget error, no short page. |
| S25 | filtered search | PASS | `shard_search.rs::sharded_search_filters_empty_and_missing_indexes_are_typed` | T38d | `_id=a` returns 1 row. |
| S26 | empty text index | PASS | same test | T38d | 0 rows, typed empty result. |
| S27 | missing text/fuzzy/vector index | EXPECTED_ERROR | `shard_search.rs::sharded_empty_or_missing_index_is_typed`; same test | T38d | Typed index error, never silent empty. |
| S28 | partial shard failure names the shard | EXPECTED_ERROR | `shard_search.rs::sharded_search_partial_shard_failure_names_the_shard` | T38d | Shard 1 index dropped; error names shard 1 and keeps reason. |
| S29 | 1M sharded search measurement | PASS | `t38-search-measurements.json`; `t38d-sharded-search-evidence.json` | T38d | 1M docs: meta 11,529.6 ms, exact 1,000,000; deep page 9,945.1 ms. |
| S30 | hybrid search 1M measurement | NOT_RUN | `t38d-sharded-search-evidence.json::hybrid_decision` | T38d | 0 hybrid queries on 1M; frozen fixture has no graph definition. |
| S31 | vector measurement on frozen 1M | NOT_RUN | `t38d-sharded-search-evidence.json::vector_decision` | T38d | 0 vector fields, 0 vector indexes, 0 measured vector queries. |

## T40 — bounded streaming aggregation

| id | feature | status | evidence | owner | notes |
|---|---|---|---|---|---|
| A01 | document-local stages (`$match`, `$project`, `$sort`, `$skip`, `$limit`, `$addFields`) | PASS | `shard_aggregate_stream.rs::sharded_stream_matches_local_for_all_blocking_stages`; `e1cc7d7` | T40 | Matches local reference. |
| A02 | `$group` across shards | PASS | `shard.rs::sharded_aggregation_merges_groups_across_shards`; `e1cc7d7` | T40 | Merge partials, global id order. |
| A03 | all 13 group accumulators | PASS | `shard.rs::sharded_all_group_accumulators_match_local_reference`; `shard.rs::sharded_native_sidecar_all_thirteen_match_local_reference` | T40 | Functional parity, small/1M-scale, not 100M. |
| A04 | order-sensitive accumulators | PASS | `shard.rs::sharded_order_sensitive_accumulators_are_repeatable_across_shard_boundaries`; `shard.rs::sharded_native_sidecar_first_last_exact_above_one_page` | T40 | Deterministic across shard boundaries and above one page. |
| A05 | `$facet` | PASS | `shard_aggregate_stream.rs::sharded_facet_branches_do_not_double_count_or_truncate` | T40 | 3,500 rows; branches do not double count or truncate. |
| A06 | `$bucket` | PASS | `shard_aggregate_stream.rs::sharded_stream_matches_local_for_all_blocking_stages` | T40 | Matches local reference. |
| A07 | `$bucketAuto` | PASS | `shard_aggregate_stream.rs::sharded_bucket_auto_and_window_are_exact_when_spilling` | T40 | Exact on disk-backed external sort. |
| A08 | `$sample` | PASS | `shard_aggregate_stream.rs::sharded_sample_is_seeded_and_distinct` | T40 | Seeded, 43 distinct rows, byte-identical replay. |
| A09 | `$unwind` | PASS | `shard_aggregate_stream.rs::sharded_stream_matches_local_for_all_blocking_stages` | T40 | Includes `includeArrayIndex` case. |
| A10 | `$setWindowFields` | PASS | `shard_aggregate_stream.rs::sharded_stream_matches_local_for_all_blocking_stages`; `sharded_bucket_auto_and_window_are_exact_when_spilling` | T40 | Rank, shift, running sum. |
| A11 | `$sortByCount` | PASS | `shard_aggregate_stream.rs::sharded_stream_matches_local_for_all_blocking_stages` | T40 | Matches local reference. |
| A12 | `$lookup` equality | PASS | `shard.rs::sharded_lookup_equality_matches_local_across_shards`; `sharded_query_parity.rs::lookup_corpus_matches_local_reference` | T40 | Includes null/missing/duplicates/arrays in later test. |
| A13 | `$unionWith` | PASS | `shard.rs::sharded_unionwith_appends_without_dedup`; `sharded_query_parity.rs::union_corpus_appends_many_collections_and_preserves_duplicates` | T40 | Append, preserve duplicates. |
| A14 | `$graphLookup` | PASS | `shard.rs::sharded_graphlookup_bfs_cycle_depth_and_limit`; `sharded_query_parity.rs::graph_corpus_cycles_depth_restriction_and_deep_chain` | T40 | BFS, cycles, depth restriction. |
| A15 | `$out` | PASS | `shard.rs::sharded_out_and_merge_are_idempotent_and_roll_back_on_failure`; `sharded_out_restores_stale_rows_when_deletion_phase_fails` | T40 | Idempotent, rollback on failure. |
| A16 | `$merge` | PASS | `shard.rs::sharded_out_and_merge_are_idempotent_and_roll_back_on_failure`; `sharded_merge_restores_modified_rows_when_later_row_fails` | T40 | Idempotent, restores modified rows. |
| A17 | bounded streaming, no full materialization | PASS | `shard_aggregate_stream.rs::sharded_stream_does_not_materialize_all_docs` | T40 | Materialized counter stays 0, fallback stays 0. |
| A18 | blocking stages under a low find budget | PASS | `shard_aggregate_stream.rs::sharded_stream_blocking_stages_survive_low_find_budget` | T40 | `NONODB_FIND_MAX_DOCS=5`, still exact. |
| A19 | filtered `$group` without `NONODB_AGGREGATE_ALLOW_SCAN` | PASS | `shard.rs::sharded_filtered_group_matches_local_without_allow_scan`; `sharded_project_before_group_matches_local_without_allow_scan` | T40 | No silent full scan. |
| A20 | window partition over budget | EXPECTED_ERROR | `shard_aggregate_stream.rs::sharded_window_over_budget_partition_is_a_typed_resource_error` | T40 | Typed `ResourceExhausted`, no silent scan. |
| A21 | T42 heavy accumulators at 100M | DEFERRED | `.pi/TODO-FUTURE.md`; `docs/known-gaps.md` | T42 | Implemented/tested at small and 1M scale only; 100M memory proof is outside the no-100M constraint. Number: 100,000,000 documents; 0 measured. |

## T41 — index integrity and global uniqueness

| id | feature | status | evidence | owner | notes |
|---|---|---|---|---|---|
| I01 | secondary index create fan-out | PASS | `shard.rs::sharded_secondary_index_fanout_and_sorted_find`; `shard_index_integrity.rs::sharded_secondary_index_create_partial_failure_rolls_back_catalog_and_disk`; `97b2fc7` | T41 | Catalog and disk rollback on partial failure. |
| I02 | secondary index drop fan-out | PASS | `shard_index_integrity.rs::sharded_secondary_index_drop_partial_failure_names_shard_and_is_retryable` | T41 | Retryable typed partial. |
| I03 | list indexes | PASS | `shard.rs::sharded_secondary_index_fanout_and_sorted_find`; daemon `sharded_aggregate_and_indexes_are_user_facing` | T41 | User-facing list. |
| I04 | `_id` uniqueness per shard | PASS | `shard.rs::sharded_duplicate_and_multi_writes_are_applied`; `shard_write_atomicity.rs` single-shard duplicate case | T41 | Duplicate aborts the shard-local transaction. |
| I05 | unique index outside `_id` | EXPECTED_ERROR | `shard_index_integrity.rs::sharded_unique_index_outside_id_is_rejected_by_core`; daemon `sharded_unique_index_outside_id_is_rejected_on_every_surface` | T41 | Global uniqueness is explicitly rejected, not faked. |
| I06 | search index create partial failure | PASS | `shard_index_integrity.rs::sharded_search_index_create_partial_failure_names_shard_and_rolls_back` | T41 | Names shard, rolls back. |
| I07 | search index drop partial failure | PASS | `shard_index_integrity.rs::sharded_search_index_drop_partial_failure_names_shard_and_is_retryable` | T41 | Names shard, retryable. |
| I08 | search index create rollback preserves pre-existing index | PASS | `shard_index_integrity.rs::sharded_search_index_create_rollback_never_drops_a_preexisting_index` | T41 | No destructive rollback. |
| I09 | search index create through definition rolls back | PASS | `shard_index_integrity.rs::sharded_search_index_create_through_definition_rolls_back` | T41 | Definition path also rolls back. |
| I10 | reindex after a real shard error | PASS | `shard_reindex_resume.rs::sharded_reindex_resumes_after_a_real_shard_error`; `sharded_reindex_progress_reports_per_shard_and_per_index`; `66ccaed` | T41 | Per-shard/per-index progress. |
| I11 | stale reindex marker rejected | PASS | `shard_reindex_resume.rs::sharded_reindex_rejects_stale_marker`; `sharded_reindex_resumes_after_reopen` | T41 | Catalog identity checked. |

## T43 — sharded write atomicity and idempotency

| id | feature | status | evidence | owner | notes |
|---|---|---|---|---|---|
| W01 | insert | PASS | `shard.rs::sharded_point_ops_and_scatter_find`; `shard.rs::sharded_insert_assigns_ids_like_the_single_collection_path` | T43 | Deterministic routing. |
| W02 | insert_many partial commit | PASS | `shard_write_atomicity.rs::sharded_writes_are_honest_and_retry_idempotent`; daemon `sharded_insert_many_partial_commit_is_a_typed_error_not_success` | T43 | Typed `partial_commit`, never plain `ok`. |
| W03 | insert_many retry with same `request_id` | PASS | `shard_write_atomicity.rs::sharded_writes_are_honest_and_retry_idempotent` | T43 | Retries before/after commit without duplicates. |
| W04 | insert_many without `request_id` | PASS | same test | T43 | `retry_safe=false`; partial write is not reported as success. |
| W05 | multi-shard update partial commit | PASS | same test | T43 | Typed `partial_commit` with `retry_safe=false`. |
| W06 | exact-`_id` update/delete | PASS | `shard.rs::sharded_point_ops_and_scatter_find`; `shard.rs::sharded_duplicate_and_multi_writes_are_applied` | T43 | Point operations stay shard-local. |
| W07 | guarded `write_batch` | EXPECTED_ERROR | daemon `p0_unsupported_matrix_has_one_assertion_per_group`; `sharding.rs` unsupported preflight | T43 | Cross-shard atomicity not wired; typed `unsupported_operation`. |
| W08 | find_and_modify | PASS | `shard.rs::sharded_find_and_modify_is_shard_atomic_and_upserts` | T43 | Shard-atomic, upsert supported. |
| W09 | interrupted batch resumes after reopen | PASS | `shard.rs::sharded_interrupted_batch_can_resume_after_reopen` | T43 | No duplicate completion. |
| W10 | single-shard batch remains all-or-nothing | PASS | `shard_write_atomicity.rs::sharded_writes_are_honest_and_retry_idempotent` final case | T43 | Duplicate rolls the shard batch back completely. |
| W11 | Mongo wire sharding error mapping | PASS | `mongo_wire.rs::sharding_error_codes_have_explicit_mongo_mappings`; `1f3e5da` | T43 | `PartialCommit`, `BadValue`, `HostUnreachable` etc. are explicit. |
| W12 | Mongo sharded insert `request_id` | NOT_RUN | `31267b4` | T43 | Code accepts `request_id`/`requestId`; no committed wire test exercises the retry. |
| W13 | unsupported-operation matrix per group | EXPECTED_ERROR | daemon `p0_unsupported_matrix_has_one_assertion_per_group` | T43 | `batch`, `write_batch`, `watch`, graph, streams and similar return typed errors. |
| W14 | `batch` read on a sharded collection | EXPECTED_ERROR | daemon `p0_unsupported_matrix_has_one_assertion_per_group`; `sharding.rs` preflight | T43 | Single read transaction cannot span shards. |

## T44 — add shard, resume and rollback

| id | feature | status | evidence | owner | notes |
|---|---|---|---|---|---|
| R01 | add shard moves only the new route | PASS | `shard.rs::sharded_add_shard_moves_only_the_new_route_and_loses_nothing`; `416afd9` | T44 | Routing-step tree; no whole-collection copy. |
| R02 | add shard boundary ids | PASS | `shard.rs::sharded_add_shard_handles_boundary_ids_exactly` | T44 | Exact modulo-boundary coverage. |
| R03 | resume after copy/delete interruption | PASS | `shard.rs::sharded_add_shard_resumes_after_copy_and_delete_interruptions` | T44 | Durable `migration` phases. |
| R04 | rollback completed add | PASS | `shard.rs::sharded_add_shard_rolls_back_to_the_previous_topology` | T44 | Restores routing epoch and removes shard. |
| R05 | rollback interrupted copy | PASS | `shard.rs::sharded_rollback_finishes_an_interrupted_copy` | T44 | Rollback is allowed in-flight. |
| R06 | suffix routing rejected | EXPECTED_ERROR | `shard.rs::sharded_add_shard_rejects_suffix_routing_with_a_typed_error` | T44 | Typed `unsupported_operation`. |
| R07 | catalog lock blocks a second writer | PASS | `shard.rs::catalog_lock_blocks_a_second_writer_and_recovery_finishes_building` | T44 | Single-writer CLI path. |
| R08 | CLI `shard-add`, `shard-resume`, `shard-rollback` | NOT_RUN | `3226596`; `nonodb-cli/src/main.rs` | T44 | CLI controls exist; no committed CLI test exercises them. |
| R09 | daemon META-DB registry after offline reshard | DEFERRED | `.pi/TODO-FUTURE.md`; `docs/known-gaps.md` | T44 | CLI updates `catalog.json`; daemon `META_DB` registry is not rewritten. Accepted limitation, no routing bug. Number: 1 registry copy per database. |

## T45 — backup, restore and repair

| id | feature | status | evidence | owner | notes |
|---|---|---|---|---|---|
| B01 | backup mixed root hashes every shard | PASS | `backup_root.rs::backup_walks_mixed_root_with_readers_and_hashes_every_shard`; `e941265` | T45 | 10 shards, per-shard documents and SHA-256. |
| B02 | backup records failed entries | PASS | `backup_root.rs::records_failed_entries_instead_of_hardcoding_zero` | T45 | Missing shard reported, not zero. |
| B03 | backup while daemon serves reads | PASS | `backup_root.rs::backup_while_real_daemon_serves_reads` | T45 | Live backup, 10 shards. |
| B04 | manifest binds one catalog version and shard set | PASS | `backup_root.rs` catalog assertions; `restore_root.rs::restore_rejects_mismatched_catalog_version_and_shard_set` | T45 | `catalog_version` and `catalog.sha256` recorded. |
| B05 | restore whole root all-or-nothing | PASS | `restore_root.rs::restores_whole_root_all_or_nothing`; `0a2437f` | T45 | Target fingerprint restored; failures leave target untouched. |
| B06 | restore rejects catalog version mismatch | EXPECTED_ERROR | `restore_root.rs::restore_rejects_mismatched_catalog_version_and_shard_set` | T45 | Typed `catalog_mismatch`, field=version. |
| B07 | restore rejects shard-set mismatch | EXPECTED_ERROR | same test | T45 | Typed `shard_set_mismatch`, field=shards. |
| B08 | restore recovers interrupted staging | PASS | `restore_root.rs::restore_cleans_and_recovers_interrupted_staging` | T45 | Stale staging removed, image restored. |
| B09 | layout reports missing and extra shards | PASS | `shard_repair.rs::layout_reports_missing_and_extra_shards_without_changing_files`; `558d11c` | T45 | Read-only inspection. |
| B10 | repair refuses extra shards and clears recoverable state | PASS | `shard_repair.rs::repair_refuses_extra_shards_then_clears_recoverable_catalog_state` | T45 | Fail-closed. |
| B11 | seal/compact/purge fail closed on a missing shard | EXPECTED_ERROR | `shard_repair.rs::compact_seal_and_purge_refuse_a_missing_shard_and_preserve_sidecars` | T45 | No sidecar loss, typed refusal. |
| B12 | failed shard state is typed | EXPECTED_ERROR | `shard_repair.rs::failed_shard_state_is_reported_as_a_typed_error` | T45 | No silent fallback. |

## T46 — observability

| id | feature | status | evidence | owner | notes |
|---|---|---|---|---|---|
| O01 | per-shard observation and request counters | PASS | daemon `sharded_observability_counts_are_per_logical_collection_and_shard`; `8f940d9` | T46 | Counters keyed by logical collection and physical shard. |
| O02 | metrics keyed by database, collection and shard | PASS | `metrics.rs::shard_metrics_are_keyed_by_database_collection_and_shard`; `dc5b76b` | T46 | No process-global operation-name collision. |
| O03 | Prometheus shard series | PASS | `metrics.rs::shard_metrics_are_keyed_by_database_collection_and_shard`; `docs/monitoring.md` | T46 | `nonodb_shard_*` series. |
| O04 | `explain` sharding metadata | PASS | `shard.rs::sharded_explain_reports_join_side_pushdown_and_limits`; `docs/sharding-backend-contract.md` §10 | T46 | Stable `sharding_metadata` block. |
| O05 | `explain_lookup` join push-down | PASS | same explain test; `shard.rs::sharded_explain_reports_join_side_pushdown_and_limits` | T46 | Join side and limits reported. |
| O06 | slow-query threshold and guards | NOT_RUN | `docs/monitoring.md`; `docs/sharding-backend-contract.md` §10 | T46 | Documented contract only; no committed test asserts the threshold/guards. |

## T49 — TTL, time-series retention, seal and compact

| id | feature | status | evidence | owner | notes |
|---|---|---|---|---|---|
| X01 | TTL sweep every shard and idempotent | PASS | `shard_ttl_compaction.rs::ttl_sweeps_every_shard_and_is_idempotent`; `079ed0f` | T49 | Per-shard transaction. |
| X02 | TTL sweep typed partial and retry | PASS | `shard_ttl_compaction.rs::ttl_sweep_reports_a_typed_partial_and_can_be_retried` | T49 | Typed partial, retry finishes. |
| X03 | maintenance worker sweeps sharded TTL | NOT_RUN | `maintenance.rs::sweep_sharded_ttl`; `816e548`; `shard_ttl_compaction.rs` | T49 | Worker calls the per-shard sweep and core tests verify sweep semantics, but no committed daemon-worker test asserts the wiring. |
| X04 | time-series retention per shard and idempotent | PASS | `shard_ttl_compaction.rs::timeseries_retention_is_per_shard_and_idempotent`; `ab19215` | T49 | One write transaction per shard. |
| X05 | seal round-trip preserves data, indexes, sidecars, catalog | PASS | `shard_ttl_compaction.rs::seal_and_compact_round_trip_preserves_indexes_sidecars_and_catalog` | T49 | Catalog identity preserved. |
| X06 | compact round-trip | PASS | same test | T49 | Point reads and `by_v` index survive. |
| X07 | interrupted compaction rolls back | PASS | `shard_ttl_compaction.rs::interrupted_compaction_rolls_back_without_losing_data_or_catalog_state` | T49 | Data, index and catalog preserved. |
| X08 | compact typed partial leaves catalog version alone | PASS | `shard_ttl_compaction.rs::compact_reports_a_typed_partial_and_leaves_the_catalog_version_alone` | T49 | Typed partial; catalog version unchanged. |
| X09 | missing shard refuses sweep/seal/compact | EXPECTED_ERROR | `shard_ttl_compaction.rs::missing_shard_refuses_sweep_seal_and_compact` | T49 | Fail closed, no partial maintenance. |
| X10 | TTL deletes captured by the replication log | NOT_RUN | `cb3f708` | T49 | Sweeper sets replication origin; no committed end-to-end replication assertion for sharded TTL deletes. |

## T50 — sharded replication and GUI

| id | feature | status | evidence | owner | notes |
|---|---|---|---|---|---|
| P01 | typed sharded catalog and log replication contracts | PASS | `shard_replication.rs::full_sync_copies_catalog_topology_and_data`; `fdf1123` | T50 | Additive contract, typed errors. |
| P02 | full sync copies catalog topology and data | PASS | `shard_replication.rs::full_sync_copies_catalog_topology_and_data` | T50 | Per-shard environments. |
| P03 | incremental sync idempotent and reconnect-safe | PASS | `shard_replication.rs::incremental_sync_is_idempotent_and_reconnect_safe` | T50 | Replay at/below cursor is a no-op. |
| P04 | interrupted shard bootstrap redone on reconnect | PASS | `shard_replication.rs::interrupted_shard_bootstrap_is_redone_on_reconnect`; `7dacd88` | T50 | Incomplete marker forces redo. |
| P05 | catalog ahead/mismatch typed errors | EXPECTED_ERROR | `shard_replication.rs::catalog_ahead_and_topology_mismatch_are_typed_errors` | T50 | `catalog_ahead`, `catalog_mismatch`. |
| P06 | partial apply reported | EXPECTED_ERROR | `shard_replication.rs::partial_apply_is_reported_instead_of_silent_success` | T50 | Typed `partial_apply` carries the report. |
| P07 | per-shard status and health | PASS | `shard_replication.rs::status_and_health_show_missing_shards_and_index_status` | T50 | Missing shard is `missing`, not lag 0. |
| P08 | catalog discovery reports routing epoch/version | PASS | `shard_replication.rs::catalog_discovery_reports_routing_epoch_and_version` | T50 | Catalog identity visible. |
| P09 | sync error display and JSON keep the code | PASS | `shard_replication.rs::sync_error_display_and_json_keep_the_code` | T50 | No generic error. |
| P10 | discovers per-shard local sequences | PASS | `shard_replication.rs::discovers_per_shard_local_sequences` | T50 | Core unit test. |
| P11 | resumes from last applied sequence per shard | PASS | `shard_replication.rs::apply_resumes_from_last_applied_seq_per_shard` | T50 | Core unit test. |
| P12 | lag math reports max and watermark | PASS | `shard_replication.rs::lag_math_reports_max_and_watermark` | T50 | Core unit test. |
| P13 | promotion refuses a lagging shard and requires fencing | PASS | `shard_replication.rs::promotion_refuses_lagging_shard_and_requires_fencing` | T50 | Core unit test. |
| P14 | promotion bumps epoch and fences when caught up | PASS | `shard_replication.rs::promotion_bumps_epoch_and_fences_when_caught_up` | T50 | Core unit test. |
| P15 | prune watermark is min applied and never above it | PASS | `shard_replication.rs::prune_watermark_is_min_applied_and_never_above_it` | T50 | Core per-shard prune function. |
| P16 | hard resync removes stale shard directories | PASS | `shard_replication.rs::hard_resync_removes_stale_shard_directories` | T50 | No fabricated empty shard. |
| P17 | full root copy includes catalog lock and sidecars | PASS | `shard_replication.rs::full_root_copy_includes_catalog_lock_and_sidecars` | T50 | Bootstrap complete. |
| P18 | daemon shard HTTP endpoints | NOT_RUN | `9b707f7`, `95a6940`; `replication_api.rs` | T50 | `/shards`, `/catalog`, `/changes`, `/snapshot`, `/sidecars`, `/sidecar` implemented; no committed daemon integration test. |
| P19 | GUI sharded replication status parser/render | PASS | `gui/tests/replicationStatus.test.ts`; `ae7c731` | T50 | Parser/contract test only, not browser E2E. |
| P20 | daemon promotion/auto-failover gate on shard catch-up | NOT_RUN | `f7dcec5`; `replication_api.rs` | T50 | Gate implemented; core promotion tests exist, no daemon-level assertion of the gate path. |
| P21 | per-shard ACK/min-ack propagation into primary safe pruning | DEFERRED | `.pi/TODO-FUTURE.md`; `docs/known-gaps.md` | T50 | Not wired; standard database-log ACK remains authoritative. Number: 0 per-shard ACKs consumed by prune. |
| P22 | daemon per-shard prune endpoint | DEFERRED | `.pi/TODO-FUTURE.md`; `replication_api.rs::prune` | T50 | Core `prune_replication_through` exists and is tested, but `/v1/replication/prune` still prunes only the standard store. Number: 1 endpoint, shard logs not covered. |
| P23 | shard bootstrap file-resume | DEFERRED | `.pi/TODO-FUTURE.md`; `docs/known-gaps.md` | T50 | Bootstrap is marker-protected but transfers multiple HTTP requests; interruption restarts, not file-resume. Number: all shard files per attempt. |
| P24 | GUI browser E2E for sharded replication | DEFERRED | `.pi/TODO-FUTURE.md`; `docs/known-gaps.md` | T50 | Parser/contract-tested only. Number: 0 browser E2E runs. |
| P25 | `sharded_status` index presence from filesystem | DEFERRED | `.pi/TODO-FUTURE.md`; `docs/known-gaps.md` | T50 | Index presence comes from catalog metadata, not a filesystem re-check. Number: 0 shard index dirs re-checked. |

## Deferred scale items

| id | feature | status | evidence | owner | notes |
|---|---|---|---|---|---|
| D01 | T47 100M and vector scale | DEFERRED | `.pi/TODO-FUTURE.md`; `docs/known-gaps.md` | T47 | No 100M run and no vector fixture; no 100M/vector PASS is claimed. Number: 0 of 100,000,000 documents measured. |
