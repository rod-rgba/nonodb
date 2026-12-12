//! Daemon-side sharding guard rails for P0.
//!
//! This module deliberately does **not** open shard stores or route data yet.
//! It provides:
//! - the additive `sharded` options of `create_collection` with validation,
//! - a preflight that turns every not-yet-wired sharded request into a typed
//!   `unsupported_operation` instead of a panic or a silently wrong answer,
//! - the P0 unsupported matrix, documented and unit-tested per operation group.
//!
//! The standard (non-sharded) path never enters the matrix: if no catalogue
//! metadata exists for a collection, preflight is a no-op.

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use nonodb_core::shard::{ShardCatalog, ShardKey, ShardedCollection};
use nonodb_core::{CollectionProfile, FindQuery, IndexSpec, Store};

use crate::protocol::{ApiError, LookupBy, Request};

/// Default cap for a single logical collection. Matches the contract env.
pub const DEFAULT_SHARD_MAX_COUNT: usize = 64;
/// Default number of shards when `create_collection` omits it.
pub const DEFAULT_SHARD_COUNT: u32 = 10;

/// Optional `sharded` object accepted by `create_collection`.
///
/// All fields are optional so the wire shape stays additive; when the object is
/// present the daemon validates it even though the P0 writer cannot publish a
/// sharded collection yet.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShardedOptions {
    #[serde(default)]
    pub shards: Option<u32>,
    #[serde(default)]
    pub shard_key: Option<String>,
    #[serde(default)]
    pub map_size: Option<u64>,
}

/// Fully validated create options, ready for the future staging/publish path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedShardedCreate {
    pub shards: usize,
    pub shard_key: ShardKey,
    pub map_size: usize,
    pub profile: CollectionProfile,
}

impl ShardedOptions {
    /// Validates the sharded create options against the daemon environment.
    ///
    /// Error codes are stable: `invalid_collection_profile`, `shard_limit`,
    /// `invalid_query`.
    pub fn validate(
        &self,
        profile: Option<CollectionProfile>,
    ) -> Result<ValidatedShardedCreate, ApiError> {
        let profile = profile.unwrap_or(CollectionProfile::Columnar);
        // P0 only supports columnar shards. Keep the profile field unchanged on
        // the wire; sharding is a separate axis.
        if !profile.is_columnar() {
            return Err(ApiError::new(
                "unsupported_operation",
                format!(
                    "sharded: create_collection not supported (profile `{}` cannot be sharded in P0; use `columnar`)",
                    profile.as_str()
                ),
            )
            .with_details(json!({
                "profile": profile.as_str(),
                "sharded": true,
            })));
        }

        let shards = self.shards.unwrap_or(DEFAULT_SHARD_COUNT) as usize;
        if shards == 0 {
            return Err(ApiError::new(
                "invalid_query",
                "`sharded.shards` must be at least 1".to_string(),
            )
            .with_details(json!({"field": "sharded.shards", "requested": 0})));
        }
        let limit = shard_max_count();
        if shards > limit {
            return Err(ApiError::new(
                "shard_limit",
                format!("requested {shards} shards, limit is {limit}"),
            )
            .with_details(json!({"requested": shards, "limit": limit})));
        }

        let shard_key = match self.shard_key.as_deref() {
            None | Some("") | Some("hash") => ShardKey::Hash,
            Some("suffix") if suffix_shard_key_allowed() => ShardKey::Suffix,
            Some("suffix") => {
                return Err(ApiError::new(
                    "invalid_query",
                    "`shard_key: suffix` requires NONODB_ALLOW_SUFFIX_SHARD_KEY=1",
                )
                .with_details(json!({
                    "field": "sharded.shard_key",
                    "value": "suffix",
                })))
            }
            Some(other) => {
                return Err(
                    ApiError::new("invalid_query", format!("unknown shard key `{other}`"))
                        .with_details(json!({
                            "field": "sharded.shard_key",
                            "value": other,
                            "allowed": ["hash", "suffix"],
                        })),
                )
            }
        };

        let map_size = match self.map_size {
            Some(value) => usize::try_from(value).map_err(|_| {
                ApiError::new(
                    "invalid_query",
                    "`sharded.map_size` is too large".to_string(),
                )
                .with_details(json!({"field": "sharded.map_size", "value": value}))
            })?,
            None => default_map_size(),
        };
        if map_size == 0 || map_size % nonodb_core::PAGE_SIZE != 0 {
            return Err(ApiError::new(
                "invalid_query",
                format!(
                    "`sharded.map_size` must be a positive multiple of {}",
                    nonodb_core::PAGE_SIZE
                ),
            )
            .with_details(json!({
                "field": "sharded.map_size",
                "value": map_size,
                "page_size": nonodb_core::PAGE_SIZE,
            })));
        }

        Ok(ValidatedShardedCreate {
            shards,
            shard_key,
            map_size,
            profile,
        })
    }
}

fn env_usize(name: &str, default: usize) -> usize {
    std::env::var(name)
        .ok()
        .and_then(|value| value.parse().ok())
        .filter(|value| *value > 0)
        .unwrap_or(default)
}

pub fn shard_max_count() -> usize {
    env_usize("NONODB_SHARD_MAX_COUNT", DEFAULT_SHARD_MAX_COUNT)
}

fn default_map_size() -> usize {
    env_usize("NONODB_MAP_SIZE", 32usize * 1024 * 1024 * 1024)
}

fn suffix_shard_key_allowed() -> bool {
    std::env::var("NONODB_ALLOW_SUFFIX_SHARD_KEY")
        .ok()
        .is_some_and(|value| matches!(value.as_str(), "1" | "true" | "yes" | "on"))
}

/// Why an operation cannot be served for a sharded logical collection in P0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnsupportedSpec {
    pub group: &'static str,
    pub reason: &'static str,
}

/// P0 unsupported matrix (see `docs/sharding-backend-contract.md` §2/§7 P0-9).
///
/// A `None` return means the operation has no collection-scoped sharded guard
/// here (metadata/database-level requests), or it is the catalogue listing /
/// create validation that is explicitly handled elsewhere.
pub fn unsupported_for_op(op: &str) -> Option<UnsupportedSpec> {
    let spec = match op {
        // A shard-scoped stream cursor cannot produce a single global event
        // order without a coordinator. Aggregate cursors are materialized per
        // page and do not need a cross-shard resume token.
        "watch" => UnsupportedSpec {
            group: "events",
            reason: "no_global_sequence",
        },
        // Metadata/database-level requests are handled by the root store.
        "list_collections" | "database_stats" | "get_quota" | "set_quota" | "sync" | "map_info"
        | "resize_map" => return None,
        _ => return None,
    };
    Some(spec)
}

/// Stable message for a rejected shard-local unique index.
pub(crate) const LOCAL_UNIQUE_MESSAGE: &str =
    "sharded: unique index is only supported on `_id`; other fields would be local per shard";

/// The single global-uniqueness decision shared by the HTTP handlers and the
/// MongoDB wire path. `_id` routing makes a unique `_id` index globally unique;
/// every other field would only be unique inside one shard, which must be
/// rejected instead of silently documented as something it is not.
pub(crate) fn ensure_global_unique(fields: &[String], unique: bool) -> Result<(), ApiError> {
    if unique && (fields.len() != 1 || fields[0] != "_id") {
        return Err(ApiError::new("unsupported_operation", LOCAL_UNIQUE_MESSAGE));
    }
    Ok(())
}

/// Builds the stable `unsupported_operation` error including contract details.
pub fn unsupported_error(req: &Request, catalog: &ShardCatalog) -> ApiError {
    unsupported_op_error(req.op_name(), catalog)
}

pub fn unsupported_op_error(op: &str, catalog: &ShardCatalog) -> ApiError {
    let spec = unsupported_for_op(op).unwrap_or(UnsupportedSpec {
        group: "sharding",
        reason: "p0_not_wired",
    });
    ApiError::new(
        "unsupported_operation",
        format!("sharded: {op} not supported ({})", spec.reason),
    )
    .with_details(json!({
        "operation": op,
        "group": spec.group,
        "reason": spec.reason,
        "alternatives": [],
        "catalog_version": catalog.version,
        "shard_count": catalog.shard_count(),
        "shard_key": catalog.key,
    }))
}

/// Rejects a request that targets an already-published sharded collection when
/// that operation has no P0 implementation. Standard collections are untouched.
pub fn preflight_request(store: &Store, req: &Request) -> Result<(), ApiError> {
    if let Request::WriteBatch { ops, .. } = req {
        let supported_single = matches!(
            ops.as_slice(),
            [crate::protocol::WriteOp::Insert { .. }]
                | [crate::protocol::WriteOp::InsertMany { .. }]
        );
        if ops.len() != 1 || !supported_single {
            let mut collections = req.collections();
            if collections.is_empty() {
                collections = store.sharded_names().unwrap_or_default();
            }
            for coll in collections {
                if let Ok(Some(catalog)) = store.sharded_catalog(&coll) {
                    let reason = if ops.len() != 1 {
                        "cross_shard_atomicity_not_wired"
                    } else {
                        "single_op_write_batch_not_wired"
                    };
                    return Err(ApiError::new(
                        "unsupported_operation",
                        format!("sharded: write_batch not supported ({reason})"),
                    )
                    .with_details(json!({
                        "operation": "write_batch",
                        "group": "multi_write",
                        "reason": reason,
                        "alternatives": [],
                        "catalog_version": catalog.version,
                        "shard_count": catalog.shard_count(),
                        "shard_key": catalog.key,
                    })));
                }
            }
        }
    }
    for coll in req.collections() {
        // Empty/unknown collection names are left to the normal not-found path.
        let Ok(Some(catalog)) = store.sharded_catalog(&coll) else {
            continue;
        };
        // Creating an existing sharded name is an idempotency conflict, not an
        // unsupported operation. Never fall through to the standard writer and
        // create an empty physical collection next to the shard catalogue.
        if req.op_name() == "create_collection" {
            return Err(ApiError::new(
                "collection_exists",
                format!("collection `{coll}` already exists"),
            )
            .with_details(json!({"coll": coll, "sharded": true})));
        }
        if unsupported_for_op(req.op_name()).is_some() {
            return Err(unsupported_error(req, &catalog));
        }
    }
    // Some guarded operations (streams, webhooks) are database-global and
    // carry no collection, so the loop above never sees them. If the database
    // contains any sharded collection, reject them with the same typed error
    // instead of silently running the standard global path.
    if req.collections().is_empty() && unsupported_for_op(req.op_name()).is_some() {
        if let Ok(names) = store.sharded_names() {
            if let Some(name) = names.first() {
                if let Ok(Some(catalog)) = store.sharded_catalog(name) {
                    return Err(unsupported_op_error(req.op_name(), &catalog));
                }
            }
        }
    }
    Ok(())
}

/// Process-wide open shard handles. Opening a `ShardedCollection` opens all
/// shard LMDB environments and takes the catalog lock; doing that per request
/// dominates point reads and limited finds on a 10-shard collection.
fn collection_cache() -> &'static Mutex<HashMap<std::path::PathBuf, Arc<ShardedCollection>>> {
    static CACHE: OnceLock<Mutex<HashMap<std::path::PathBuf, Arc<ShardedCollection>>>> =
        OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn cache_key(root: &Path, coll: &str) -> std::path::PathBuf {
    root.join(coll)
}

fn replication_context() -> Option<(String, u64)> {
    crate::writer::replication_origin().map(|origin| (origin, crate::replicator::epoch()))
}

fn open_sharded(root: &Path, coll: &str) -> Result<ShardedCollection, ApiError> {
    match replication_context() {
        Some((origin, epoch)) => Ok(ShardedCollection::open_with_replication(
            root, coll, origin, epoch,
        )?),
        None => Ok(ShardedCollection::open(root, coll)?),
    }
}

fn create_sharded_collection(
    root: &Path,
    coll: &str,
    options: nonodb_core::shard::ShardOptions,
) -> Result<ShardedCollection, ApiError> {
    match replication_context() {
        Some((origin, epoch)) => Ok(ShardedCollection::create_with_replication(
            root, coll, options, origin, epoch,
        )?),
        None => Ok(ShardedCollection::create(root, coll, options)?),
    }
}

pub(crate) fn cached_sharded(root: &Path, coll: &str) -> Result<Arc<ShardedCollection>, ApiError> {
    let key = cache_key(root, coll);
    {
        let cache = collection_cache()
            .lock()
            .map_err(|_| ApiError::new("internal", "shard cache poisoned"))?;
        if let Some(collection) = cache.get(&key) {
            return Ok(Arc::clone(collection));
        }
    }
    let collection = Arc::new(open_sharded(root, coll)?);
    let mut cache = collection_cache()
        .lock()
        .map_err(|_| ApiError::new("internal", "shard cache poisoned"))?;
    Ok(cache.entry(key).or_insert(collection).clone())
}

fn invalidate_sharded(root: &Path, coll: &str) {
    if let Ok(mut cache) = collection_cache().lock() {
        cache.remove(&cache_key(root, coll));
    }
}

/// Drops cached shard handles for one logical collection.  Replication installs
/// catalogs and shard files outside the request path, so it must invalidate the
/// daemon cache instead of leaving readers on an old routing map.
pub(crate) fn invalidate_cached(root: &Path, coll: &str) {
    invalidate_sharded(root, coll);
}

/// Drops cached shard handles, runs one catalog-authoritative mutation, and
/// invalidates again so the next request observes the new metadata.
fn mutate_sharded<T>(
    store: &Store,
    coll: &str,
    mutate: impl FnOnce(&mut ShardedCollection) -> Result<T, ApiError>,
) -> Result<T, ApiError> {
    let root = store.env().path();
    invalidate_sharded(root, coll);
    let mut collection = open_sharded(root, coll)?;
    let out = mutate(&mut collection)?;
    drop(collection);
    invalidate_sharded(root, coll);
    Ok(out)
}

/// Additive catalogue metadata for `list_collections`. Kept here so the daemon
/// and future writer share one representation.
#[allow(dead_code)]
pub fn collection_info_fields(catalog: &ShardCatalog) -> Value {
    Value::Object(catalog.info_fields())
}

/// Materialises a new sharded collection and publishes its logical catalog.
///
/// Physical shards are created first; the catalog is registered only after all
/// shard environments exist. A failed registration removes the staging
/// directory so a retry does not see a half-created collection.
pub fn create_sharded(
    store: &Store,
    coll: &str,
    plan: &ValidatedShardedCreate,
    settings: nonodb_core::columnar::Settings,
) -> Result<Value, ApiError> {
    let root = store.env().path();
    invalidate_sharded(root, coll);
    let registered = store.sharded_names()?.iter().any(|name| name == coll);
    if registered || store.collection_profile(coll)?.is_some() {
        return Err(ApiError::new(
            "collection_exists",
            format!("collection `{coll}` already exists"),
        ));
    }
    // A killed create can leave shard directories/catalog.json behind without
    // the META_DB registration. That is an uncommitted attempt, not a
    // collection: remove it before retrying so create is all-or-nothing from
    // the client's point of view.
    let collection_root = root.join(coll);
    if collection_root.exists() {
        std::fs::remove_dir_all(&collection_root).map_err(nonodb_core::Error::from)?;
    }
    let options = nonodb_core::shard::ShardOptions {
        shards: plan.shards,
        map_size: plan.map_size,
        settings,
        key: plan.shard_key,
    };
    let collection = match create_sharded_collection(root, coll, options) {
        Ok(collection) => collection,
        Err(error) => {
            let _ = std::fs::remove_dir_all(&collection_root);
            return Err(error);
        }
    };
    let catalog = collection.catalog().clone();
    let catalog_version = match store.register_sharded(coll, &catalog) {
        Ok(version) => version,
        Err(error) => {
            drop(collection);
            let _ = std::fs::remove_dir_all(root.join(coll));
            return Err(error.into());
        }
    };
    Ok(json!({
        "coll": coll,
        "created": coll,
        "profile": "columnar",
        "sharded": true,
        "shard_count": plan.shards,
        "shard_key": plan.shard_key.as_str(),
        "map_size": plan.map_size,
        "catalog_version": catalog_version,
    }))
}

/// Runtime metrics for a sharded logical collection. The request counters are
/// the logical collection's counters (every routed shard operation increments
/// them) plus the aggregate storage statistics read from every shard.
pub fn collection_metrics(store: &Store, database: &str, coll: &str) -> Result<Value, ApiError> {
    let collection = cached_sharded(store.env().path(), coll)?;
    let stats = collection.stats()?;
    let observation = collection.observation()?;
    let mut value = crate::metrics::collection_snapshot(database, coll);
    value["sharded"] = json!(true);
    value["shards"] = json!(collection.shard_count());
    value["catalog_version"] = json!(collection.catalog_version());
    value["write_profile"] = json!(collection.catalog().effective_write_profile());
    value["storage"] = serde_json::to_value(stats).map_err(nonodb_core::Error::from)?;
    // Stable typed block shared with `explain`: routing, per-shard storage,
    // per-shard request/error/slow counters and the current reindex marker.
    value["routing"] = observation["routing"].clone();
    value["shard_details"] = observation["shards"].clone();
    value["requests"] = observation["requests"].clone();
    value["reindex"] = collection.reindex_progress()?.unwrap_or(Value::Null);
    value["index_builds"] = json!(nonodb_core::progress::snapshot()
        .into_iter()
        .filter(|build| {
            build.collection == coll || build.collection == collection.catalog().collection
        })
        .collect::<Vec<_>>());
    value["guards"] = crate::metrics::snapshot()["memory"].clone();
    Ok(value)
}

/// Executes the P0 point surface against a sharded logical collection.
///
/// Returns `Ok(None)` when the request does not target a sharded collection so
/// the unchanged single-environment path can handle it. Only requests that the
/// preflight matrix allows reach this function; unsupported operations are
/// rejected before touching a shard.
/// Adds the stream offset to a document written through a sharded collection.
///
/// The stream definition and its counter are global root metadata; the document
/// itself lives in a shard. The offset is reserved before the shard write so
/// group claims see a monotonic sequence even though the two LMDB environments
/// cannot share one transaction.
fn stamp_stream_seq(store: &Store, coll: &str, doc: &mut Value) -> Result<(), ApiError> {
    let Some(def) = store.stream(coll).map_err(ApiError::from)? else {
        return Ok(());
    };
    let Some(object) = doc.as_object_mut() else {
        return Err(ApiError::new(
            "invalid_document",
            "document must be an object",
        ));
    };
    if object.contains_key(&def.seq_field) {
        return Err(ApiError::new(
            "invalid_document",
            format!(
                "`{}` is reserved and managed by the stream writer",
                def.seq_field
            ),
        ));
    }
    let mut wtxn = store.write_txn().map_err(ApiError::from)?;
    let seq = store.allocate_stream_seq_in(&mut wtxn, &def.name)?;
    wtxn.commit()
        .map_err(|error| ApiError::from(nonodb_core::Error::from(error)))?;
    object.insert(def.seq_field, Value::from(seq));
    Ok(())
}

pub fn try_execute(store: &Store, req: &Request) -> Result<Option<Value>, ApiError> {
    if let Request::WriteBatch {
        ops, request_id, ..
    } = req
    {
        if ops.len() != 1 {
            return Ok(None);
        }
        return match &ops[0] {
            crate::protocol::WriteOp::Insert { coll, doc, .. } => {
                let Some(_catalog) = store.sharded_catalog(coll)? else {
                    return Ok(None);
                };
                let collection = cached_sharded(store.env().path(), coll)?;
                let mut doc = doc.clone();
                let id = collection.insert_one(doc.clone())?;
                if let Some(object) = doc.as_object_mut() {
                    object.insert("_id".into(), json!(id));
                }
                Ok(Some(json!({"results": [{"inserted_id": id}]})))
            }
            crate::protocol::WriteOp::InsertMany { coll, docs } => {
                let Some(catalog) = store.sharded_catalog(coll)? else {
                    return Ok(None);
                };
                let collection = cached_sharded(store.env().path(), coll)?;
                let mut shards = std::collections::BTreeSet::new();
                for doc in docs {
                    let Some(id) = doc.get("_id").and_then(Value::as_str) else {
                        return Err(unsupported_op_error("write_batch", &catalog).with_details(
                            json!({
                                "operation": "write_batch",
                                "group": "multi_write",
                                "reason": "insert_many_requires_explicit_id",
                                "alternatives": ["send insert_many outside write_batch"],
                                "catalog_version": catalog.version,
                                "shard_count": catalog.shard_count(),
                                "shard_key": catalog.key,
                            }),
                        ));
                    };
                    shards.insert(collection.shard_for(id));
                }
                if shards.len() > 1 {
                    return Err(unsupported_op_error("write_batch", &catalog).with_details(
                        json!({
                            "operation": "write_batch",
                            "group": "multi_write",
                            "reason": "atomic_across_shards",
                            "alternatives": ["send insert_many outside write_batch with a request_id"],
                            "catalog_version": catalog.version,
                            "shard_count": catalog.shard_count(),
                            "shard_key": catalog.key,
                        }),
                    ));
                }
                let ids = collection.insert_many_with_request(docs, request_id.as_deref())?;
                Ok(Some(json!({
                    "results": [{
                        "inserted_ids": ids.into_iter().map(Value::String).collect::<Vec<_>>()
                    }]
                })))
            }
            _ => Ok(None),
        };
    }
    if let Request::Batch { ops } = req {
        let mut results = Vec::with_capacity(ops.len());
        for op in ops {
            let Some(value) = try_execute(store, op)? else {
                return Ok(None);
            };
            results.push(value);
        }
        return Ok(Some(json!({"results": results})));
    }
    let collections = req.collections();
    if collections.len() != 1 {
        return Ok(None);
    }
    let coll = &collections[0];
    let Some(_catalog) = store.sharded_catalog(coll)? else {
        if let Request::GroupSidecar { spec, start, .. } = req {
            let status = if *start {
                store.start_group_sidecar(coll, spec)?
            } else {
                store.group_sidecar_status(coll, spec).unwrap_or(
                    nonodb_core::columnar::GroupSidecarStatus {
                        state: "missing".into(),
                        done: 0,
                        total: 0,
                        error: None,
                        pid: None,
                    },
                )
            };
            return Ok(Some(json!({ "shards": [status] })));
        }
        return Ok(None);
    };
    if matches!(req, Request::DropCollection { .. }) {
        invalidate_sharded(store.env().path(), coll);
        let removed = store.drop_sharded(coll)?;
        if removed {
            let path = store.env().path().join(coll);
            if path.exists() {
                std::fs::remove_dir_all(&path).map_err(nonodb_core::Error::from)?;
            }
        }
        return Ok(Some(json!({ "dropped": removed })));
    }
    if let Request::SetCollectionHistory { max_versions, .. } = req {
        let version = mutate_sharded(store, coll, |collection| {
            collection.set_history(*max_versions)?;
            Ok(collection.catalog_version())
        })?;
        return Ok(Some(json!({
            "coll": coll,
            "max_versions": max_versions,
            "catalog_version": version,
        })));
    }
    if matches!(req, Request::GetCollectionHistory { .. }) {
        let max_versions = store
            .sharded_catalog(coll)?
            .and_then(|catalog| catalog.history_max_versions)
            .unwrap_or(0);
        return Ok(Some(json!({
            "coll": coll,
            "max_versions": max_versions,
        })));
    }

    if let Request::SetCollectionTtl {
        ttl_seconds,
        purge_history,
        ..
    } = req
    {
        let value = mutate_sharded(store, coll, |collection| {
            let version = collection.set_ttl(*ttl_seconds, *purge_history)?;
            let (ttl, field, purge) = collection.ttl();
            Ok(json!({
                "coll": coll,
                "ttl_seconds": ttl,
                "ttl_field": field,
                "purge_history": purge,
                "catalog_version": version,
            }))
        })?;
        return Ok(Some(value));
    }
    if let Request::SetCollectionTtlAfter {
        field,
        ttl_seconds,
        purge_history,
        ..
    } = req
    {
        let value = mutate_sharded(store, coll, |collection| {
            let version = collection.set_ttl_after(field, *ttl_seconds, *purge_history)?;
            let (ttl, ttl_field, purge) = collection.ttl();
            Ok(json!({
                "coll": coll,
                "ttl_seconds": ttl,
                "ttl_field": ttl_field,
                "purge_history": purge,
                "catalog_version": version,
            }))
        })?;
        return Ok(Some(value));
    }
    if let Request::SetCollectionColumnar { settings, .. } = req {
        let value = mutate_sharded(store, coll, |collection| {
            let version = collection.set_columnar_settings(settings)?;
            Ok(json!({
                "coll": coll,
                "columnar": settings,
                "write_profile": collection.catalog().effective_write_profile(),
                "catalog_version": version,
            }))
        })?;
        return Ok(Some(value));
    }
    if let Request::SetCollectionTimeSeries { settings, .. } = req {
        let value = mutate_sharded(store, coll, |collection| {
            let version = collection.set_timeseries_settings(settings)?;
            Ok(json!({
                "coll": coll,
                "timeseries": settings,
                "catalog_version": version,
            }))
        })?;
        return Ok(Some(value));
    }
    if let Request::BackfillCollectionTtl {
        field,
        ttl_seconds,
        after,
        limit,
        dry_run,
        ..
    } = req
    {
        let dry_run = dry_run.unwrap_or(false);
        let limit = limit.unwrap_or(1000);
        invalidate_sharded(store.env().path(), coll);
        let collection = ShardedCollection::open(store.env().path(), coll)?;
        let (result, shards) =
            collection.backfill_ttl(field, *ttl_seconds, after.as_ref(), limit, dry_run)?;
        drop(collection);
        invalidate_sharded(store.env().path(), coll);
        return Ok(Some(json!({
            "coll": coll,
            "field": field,
            "dry_run": dry_run,
            "result": result,
            "shards": shards,
        })));
    }
    if let Request::RetainTimeSeries { before, .. } = req {
        let before_ms = match nonodb_core::date::parse_value(before) {
            Some(ms) => ms,
            None => before.as_i64().ok_or_else(|| {
                ApiError::new(
                    "invalid_query",
                    "`before` must be a date or epoch milliseconds",
                )
            })?,
        };
        invalidate_sharded(store.env().path(), coll);
        let collection = ShardedCollection::open(store.env().path(), coll)?;
        let report = collection.retain_timeseries(before_ms)?;
        drop(collection);
        invalidate_sharded(store.env().path(), coll);
        return Ok(Some(json!({
            "coll": coll,
            "before_ms": before_ms,
            "report": report,
        })));
    }
    if let Request::GetCollectionTtl { .. } = req {
        let catalog = store.sharded_catalog(coll)?.ok_or_else(|| {
            ApiError::new("not_found", format!("collection `{coll}` does not exist"))
        })?;
        return Ok(Some(json!({
            "coll": coll,
            "ttl_seconds": catalog.ttl_seconds,
            "ttl_field": catalog.ttl_field,
            "purge_history": catalog.ttl_purge_history,
        })));
    }
    if let Request::GetCollectionColumnar { .. } = req {
        let catalog = store.sharded_catalog(coll)?.ok_or_else(|| {
            ApiError::new("not_found", format!("collection `{coll}` does not exist"))
        })?;
        let collection = cached_sharded(store.env().path(), coll)?;
        let stats = collection.stats()?;
        return Ok(Some(json!({
            "coll": coll,
            "profile": "columnar",
            "columnar": catalog.settings,
            "write_profile": catalog.effective_write_profile(),
            "stats": stats,
            "shards": collection.shard_count(),
        })));
    }
    if let Request::GetCollectionTimeSeries { .. } = req {
        let catalog = store.sharded_catalog(coll)?.ok_or_else(|| {
            ApiError::new("not_found", format!("collection `{coll}` does not exist"))
        })?;
        let Some(settings) = catalog.timeseries else {
            return Err(ApiError::new(
                "invalid_query",
                format!("collection `{coll}` is not a time-series collection"),
            ));
        };
        return Ok(Some(json!({
            "coll": coll,
            "profile": "timeseries",
            "timeseries": settings,
            "stats": Value::Null,
        })));
    }
    if let Request::IndexStatus { .. } = req {
        // The catalog records per-shard index metadata on every index change.
        // Reading it must not open shard environments or walk document data.
        let mut catalog = store.sharded_catalog(coll)?.ok_or_else(|| {
            ApiError::new("not_found", format!("collection `{coll}` does not exist"))
        })?;
        if catalog.indexes.is_none() {
            // One-time migration for a catalog written before the index field:
            // opening writable records the per-shard lists, then the normal
            // catalog-only path is fast on every later call.
            drop(cached_sharded(store.env().path(), coll)?);
            catalog = store.sharded_catalog(coll)?.ok_or_else(|| {
                ApiError::new("not_found", format!("collection `{coll}` does not exist"))
            })?;
        }
        let builds: Vec<_> = nonodb_core::progress::snapshot()
            .into_iter()
            .filter(|build| {
                build.collection == coll.as_str() || build.collection == catalog.collection
            })
            .collect();
        let per_shard = catalog
            .indexes
            .clone()
            .unwrap_or_else(|| vec![Vec::new(); catalog.shard_count()]);
        let mut shards = Vec::with_capacity(per_shard.len());
        for (shard, indexes) in per_shard.into_iter().enumerate() {
            let shard_builds: Vec<_> = builds
                .iter()
                .filter(|build| build.shard == Some(shard) || build.shard.is_none())
                .collect();
            shards.push(json!({
                "shard": shard,
                "indexes": indexes,
                "builds": shard_builds,
            }));
        }
        let search_status = cached_sharded(store.env().path(), coll)?.search_index_status()?;
        return Ok(Some(json!({
            "builds": builds,
            "shards": shards,
            "search_indexes": search_status
        })));
    }

    if let Request::SetGraph { def, .. } = req {
        let def = def.clone();
        let value = mutate_sharded(
            store,
            coll,
            move |collection| Ok(collection.set_graph(def)?),
        )?;
        return Ok(Some(value));
    }
    if matches!(req, Request::DropGraph { .. }) {
        let value = mutate_sharded(store, coll, |collection| Ok(collection.drop_graph()?))?;
        return Ok(Some(value));
    }
    if let Request::ReindexGraph { online, .. } = req {
        if !*online {
            let value = mutate_sharded(store, coll, |collection| Ok(collection.reindex_graph()?))?;
            return Ok(Some(value));
        }
    }

    let collection = cached_sharded(store.env().path(), coll)?;

    let value = match req {
        Request::Lookup {
            by,
            values,
            fields,
            projection,
            ..
        } => {
            let started = std::time::Instant::now();
            let by = by
                .clone()
                .unwrap_or(LookupBy::Field("_id".to_string()))
                .into_fields();
            let projection = crate::lookup_projection(fields.as_deref(), projection.as_ref())?;
            let report = collection.lookup_fields_report(&by, values, projection.as_ref());
            crate::lookup_response(coll, &by, report, started.elapsed(), false)?
        }
        Request::ExplainLookup {
            by,
            values,
            fields,
            projection,
            ..
        } => {
            let started = std::time::Instant::now();
            let by = by
                .clone()
                .unwrap_or(LookupBy::Field("_id".to_string()))
                .into_fields();
            let projection = crate::lookup_projection(fields.as_deref(), projection.as_ref())?;
            let report = collection.lookup_fields_report(&by, values, projection.as_ref());
            let mut response = crate::lookup_response(coll, &by, report, started.elapsed(), true)?;
            let plan = collection.lookup_plan(&by, values)?;
            if let Some(object) = response.as_object_mut() {
                for key in [
                    "sharded",
                    "kind",
                    "plan",
                    "shards",
                    "targeted_shards",
                    "shard_key",
                    "stages",
                    "pushdown",
                    "merge",
                    "estimates",
                    "limits",
                ] {
                    if let Some(value) = plan.get(key) {
                        object.insert(key.to_string(), value.clone());
                    }
                }
            }
            response
        }
        Request::FindAndModify {
            filter,
            update,
            sort,
            new,
            upsert,
            remove,
            array_filters,
            projection,
            ..
        } => {
            let outcome = collection.find_and_modify(&nonodb_core::FindAndModifyOptions {
                filter,
                update: update.as_ref(),
                sort,
                new: *new,
                upsert: *upsert,
                remove: *remove,
                array_filters,
                projection: projection.as_ref(),
            })?;
            json!({
                "value": outcome.value,
                "matched": outcome.matched,
                "modified": outcome.modified,
                "upserted_id": outcome.upserted_id,
            })
        }
        Request::History {
            id,
            limit,
            include_docs,
            ..
        } => json!({
            "revisions": collection.history(id, *limit, *include_docs)?
        }),
        Request::GetVersion { id, version, .. } => {
            let entry = collection.get_version(id, *version)?;
            serde_json::to_value(entry).map_err(nonodb_core::Error::from)?
        }
        Request::Find {
            filter,
            projection,
            sort,
            skip,
            limit,
            comment,
            max_time_ms,
            hint,
            ..
        } => Value::Array(collection.find(&FindQuery {
            filter: filter.clone(),
            projection: projection.clone(),
            sort: sort.clone(),
            skip: *skip,
            limit: *limit,
            comment: comment.clone(),
            max_time_ms: *max_time_ms,
            hint: hint.clone(),
        })?),
        Request::FindOne {
            filter,
            projection,
            comment,
            max_time_ms,
            hint,
            ..
        } => collection
            .find(&FindQuery {
                filter: filter.clone(),
                projection: projection.clone(),
                sort: Vec::new(),
                skip: 0,
                limit: Some(1),
                comment: comment.clone(),
                max_time_ms: *max_time_ms,
                hint: hint.clone(),
            })?
            .into_iter()
            .next()
            .unwrap_or(Value::Null),
        Request::Count {
            filter,
            max_time_ms,
            ..
        } => {
            let _ = max_time_ms;
            json!({ "count": collection.count(filter)? })
        }
        Request::Insert { doc, .. } => {
            let requested_id = doc.get("_id").cloned();
            let mut doc = doc.clone();
            stamp_stream_seq(store, coll, &mut doc)?;
            let id = collection.insert_one(doc)?;
            json!({ "inserted_id": requested_id.unwrap_or(Value::String(id)) })
        }
        Request::InsertMany {
            docs, request_id, ..
        } => {
            let mut docs = docs.clone();
            for doc in &mut docs {
                stamp_stream_seq(store, coll, doc)?;
            }
            let ids = collection.insert_many_with_request(&docs, request_id.as_deref())?;
            json!({
                "inserted_ids": ids.into_iter().map(Value::String).collect::<Vec<_>>()
            })
        }
        Request::Update {
            filter,
            update,
            upsert,
            multi,
            ..
        } => {
            if *upsert {
                return Err(ApiError::from(nonodb_core::Error::CrossShard(
                    "upsert needs an exact `_id` and a single shard".into(),
                )));
            }
            let n = collection.update(filter, update, *multi)?;
            json!({ "matched": n, "modified": n, "upserted_id": Value::Null })
        }
        Request::Delete { filter, multi, .. } => {
            json!({ "deleted": collection.delete(filter, *multi)? })
        }
        Request::Aggregate {
            pipeline,
            max_time_ms,
            ..
        } => {
            let _ = max_time_ms;
            json!({ "results": collection.aggregate(pipeline)? })
        }
        Request::ShardingCapability { operation, .. } => {
            if unsupported_for_op(operation).is_some() {
                return Err(unsupported_op_error(operation, collection.catalog()));
            }
            json!({"supported": true, "operation": operation})
        }
        Request::GroupSidecar { spec, start, .. } => {
            let statuses = if *start {
                collection.start_group_sidecar(spec)?
            } else {
                collection
                    .group_sidecar_status(spec)
                    .into_iter()
                    .map(|status| {
                        status.unwrap_or(nonodb_core::columnar::GroupSidecarStatus {
                            state: "missing".into(),
                            done: 0,
                            total: 0,
                            error: None,
                            pid: None,
                        })
                    })
                    .collect()
            };
            json!({ "shards": statuses })
        }
        Request::CreateIndex {
            field,
            fields,
            unique,
            sparse,
            partial_filter_expression,
            include,
            geo,
            ..
        } => {
            let fields = fields
                .clone()
                .or_else(|| field.clone().map(|field| vec![field]))
                .ok_or_else(|| {
                    ApiError::new("invalid_query", "create_index requires `field` or `fields`")
                })?;
            if *unique {
                ensure_global_unique(&fields, true)?;
            }
            let spec = IndexSpec {
                fields: fields.clone(),
                name: String::new(),
                directions: Vec::new(),
                unique: *unique,
                sparse: *sparse,
                partial_filter_expression: partial_filter_expression.clone(),
                include: include.clone(),
                geo: *geo,
            };
            collection.create_index(&spec)?;
            json!({
                "created": fields,
                "warning": unique.then_some(
                    "sharded: a unique index on `_id` is global because `_id` routing is deterministic"
                ),
            })
        }
        Request::CreateIndexes { indexes, .. } => {
            // Validate every specification before mutating any shard, so a
            // rejected unique index cannot leave earlier indexes created.
            let mut parsed = Vec::with_capacity(indexes.len());
            let mut unique = false;
            for index in indexes {
                let fields = index
                    .fields
                    .clone()
                    .or_else(|| index.field.clone().map(|field| vec![field]))
                    .ok_or_else(|| {
                        ApiError::new("invalid_query", "create_index requires `field` or `fields`")
                    })?;
                if index.unique {
                    ensure_global_unique(&fields, true)?;
                }
                unique |= index.unique;
                parsed.push((
                    IndexSpec {
                        fields: fields.clone(),
                        name: index.name.clone(),
                        directions: index.directions.clone(),
                        unique: index.unique,
                        sparse: index.sparse,
                        partial_filter_expression: index.partial_filter_expression.clone(),
                        include: index.include.clone(),
                        geo: index.geo,
                    },
                    fields,
                ));
            }
            let mut created = Vec::with_capacity(parsed.len());
            for (spec, fields) in parsed {
                collection.create_index(&spec)?;
                created.push(Value::Array(
                    fields.into_iter().map(Value::String).collect(),
                ));
            }
            json!({
                "created": created,
                "warning": unique.then_some(
                    "sharded: a unique index on `_id` is global because `_id` routing is deterministic"
                ),
            })
        }
        Request::DropIndex { field, .. } => {
            json!({ "dropped": collection.drop_index(field)? })
        }
        Request::ListIndexes { .. } => {
            let mut list = Vec::new();
            for (name, unique) in collection.list_indexes()? {
                let fields: Vec<&str> = name.split('+').collect();
                list.push(json!({ "field": name, "fields": fields, "unique": unique }));
            }
            json!({ "indexes": list })
        }
        Request::CreateTextIndex { field, .. } => {
            collection.create_text_index(field)?;
            json!({"created": field})
        }
        Request::DropTextIndex { field, .. } => {
            json!({"dropped": collection.drop_text_index(field)?})
        }
        Request::ListTextIndexes { .. } => json!({"text_indexes": collection.list_text_indexes()?}),
        Request::CreateFuzzyIndex { field, .. } => {
            collection.create_fuzzy_index(field)?;
            json!({"created": field})
        }
        Request::DropFuzzyIndex { field, .. } => {
            json!({"dropped": collection.drop_fuzzy_index(field)?})
        }
        Request::ListFuzzyIndexes { .. } => {
            json!({"fuzzy_indexes": collection.list_fuzzy_indexes()?})
        }
        Request::CreateVectorIndex {
            field,
            dims,
            metric,
            ..
        } => {
            collection.create_vector_index(field, *dims, metric.unwrap_or_default())?;
            json!({"created": field})
        }
        Request::DropVectorIndex { field, .. } => {
            json!({"dropped": collection.drop_vector_index(field)?})
        }
        Request::ListVectorIndexes { .. } => {
            let list: Vec<Value> = collection
                .list_vector_indexes()?
                .into_iter()
                .map(|d| {
                    json!({"field": d.field, "dims": d.dims, "metric": d.metric.as_str(),
                       "format": d.format, "ann": d.ann})
                })
                .collect();
            json!({"vector_indexes": list})
        }
        Request::VectorSearch {
            field,
            vector,
            filter,
            skip,
            limit,
            ..
        } => {
            json!({"results": collection.vector_search(field, vector, filter, *skip, *limit)?})
        }
        Request::Search {
            field,
            query,
            filter,
            skip,
            limit,
            ..
        } => {
            json!({"results": collection.search(field, query, filter, *skip, *limit)?})
        }
        Request::Fuzzy {
            field,
            query,
            max_distance,
            filter,
            limit,
            ..
        } => {
            let distance = max_distance.unwrap_or(2);
            json!({"results": collection.fuzzy_search(field, query, distance, filter, *limit)?})
        }
        Request::HybridSearch { options, .. } => collection.hybrid_search(options.clone())?,
        Request::SearchAll { request } => serde_json::to_value(collection.search_all(request)?)
            .map_err(nonodb_core::Error::from)?,
        Request::Reindex { .. } => collection.reindex()?,
        Request::Explain {
            pipeline,
            filter,
            sort,
            skip,
            limit,
            comment,
            max_time_ms,
            hint,
            ..
        } => {
            if let Some(pipeline) = pipeline {
                let mut out = collection.explain_aggregate(pipeline)?;
                if let Some(object) = out.as_object_mut() {
                    object.insert("sharding_metadata".into(), collection.observation()?);
                }
                return Ok(Some(out));
            }
            let catalog = collection.catalog();
            if let Some(id) = filter.get("_id").and_then(Value::as_str) {
                let shard = collection.route_shard(id);
                let query = FindQuery {
                    filter: filter.clone(),
                    sort: sort.clone(),
                    skip: *skip,
                    limit: *limit,
                    projection: None,
                    comment: comment.clone(),
                    max_time_ms: *max_time_ms,
                    hint: hint.clone(),
                };
                let mut out = collection.collection(shard)?.explain(&query)?;
                if let Some(object) = out.as_object_mut() {
                    object.insert("sharded".into(), Value::Bool(true));
                    object.insert("shards".into(), Value::from(catalog.shard_count()));
                    object.insert(
                        "shard_key".into(),
                        serde_json::to_value(catalog.key).unwrap_or(Value::Null),
                    );
                    object.insert("plan".into(), Value::String("shard-lookup".into()));
                    object.insert("shard".into(), Value::from(shard));
                    object.insert("filter".into(), filter.clone());
                    object.insert(
                        "sort".into(),
                        serde_json::to_value(sort).unwrap_or(Value::Null),
                    );
                    object.insert("skip".into(), Value::from(*skip));
                    object.insert(
                        "limit".into(),
                        limit.map(Value::from).unwrap_or(Value::Null),
                    );
                    object.insert("targeted_shards".into(), json!([shard]));
                    object.insert("stages".into(), json!(["$match"]));
                    object.insert("pushdown".into(), json!([{"$match": filter}]));
                    object.insert("merge".into(), json!("single-shard"));
                    object.insert(
                        "estimates".into(),
                        json!({"documents": 1, "basis": "requested_ids"}),
                    );
                    object.insert(
                        "limits".into(),
                        json!({
                            "max_docs": nonodb_core::aggregate::max_docs(),
                            "max_find_docs": nonodb_core::collection::max_find_docs(),
                        }),
                    );
                    object.insert("sharding_metadata".into(), collection.observation()?);
                }
                out
            } else {
                let stages = if sort.is_empty() {
                    json!(["$match"])
                } else {
                    json!(["$match", "$sort"])
                };
                json!({
                    "sharded": true,
                    "kind": "find",
                    "shards": catalog.shard_count(),
                    "shard_key": catalog.key,
                    "plan": "scatter-gather",
                    "filter": filter,
                    "sort": sort,
                    "skip": skip,
                    "limit": limit,
                    "targeted_shards": [],
                    "stages": stages,
                    "pushdown": [{"$match": filter}],
                    "merge": if sort.is_empty() { "scatter-gather" } else { "global-sort-merge" },
                    "estimates": {
                        "documents": collection.stats().map(|value| value.rows).unwrap_or(0),
                        "basis": "collection_rows_upper_bound",
                    },
                    "limits": {
                        "max_docs": nonodb_core::aggregate::max_docs(),
                        "max_find_docs": nonodb_core::collection::max_find_docs(),
                    },
                    "sharding_metadata": collection.observation()?,
                })
            }
        }
        Request::GraphRebuildStatus { .. } => collection.graph_rebuild_status()?,
        Request::CancelGraphRebuild { .. } => {
            json!({"cancelled": collection.cancel_graph_rebuild()?})
        }
        Request::GetGraph { .. } => json!({ "graph": collection.get_graph()? }),
        Request::Traverse { options, .. } => collection.graph_traverse(options.clone())?,
        Request::ShortestPath { options, .. } => collection.graph_shortest_path(options.clone())?,
        Request::Cypher { options, .. } => collection.graph_cypher(options.clone())?,
        Request::AllShortestPaths { options, .. } => {
            collection.graph_all_shortest_paths(options.clone())?
        }
        Request::GraphMatch { options, .. } => collection.graph_match(options.clone())?,
        Request::GraphAlgorithm { options, .. } => collection.graph_algorithm(options.clone())?,
        Request::Neighbors { options, .. } => collection.graph_neighbors(options.clone())?,
        _ => return Ok(None),
    };
    Ok(Some(value))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(op: &str) -> UnsupportedSpec {
        unsupported_for_op(op).unwrap_or_else(|| panic!("{op} must be in the P0 matrix"))
    }

    #[test]
    fn create_sharded_publishes_catalog_and_is_visible_to_store() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path()).unwrap();
        let plan = ValidatedShardedCreate {
            shards: 3,
            shard_key: ShardKey::Hash,
            map_size: 16 * 1024 * 1024,
            profile: CollectionProfile::Columnar,
        };
        let out = create_sharded(&store, "docs", &plan, Default::default()).unwrap();
        assert_eq!(out["sharded"], true);
        assert_eq!(out["shard_count"], 3);
        let catalog = store.sharded_catalog("docs").unwrap().unwrap();
        assert_eq!(catalog.shard_count(), 3);
        assert_eq!(catalog.key, ShardKey::Hash);
        assert!(store.collections().unwrap().contains(&"docs".to_string()));

        let duplicate = create_sharded(&store, "docs", &plan, Default::default()).unwrap_err();
        assert_eq!(duplicate.code, "collection_exists");

        let drop: Request = serde_json::from_value(json!({
            "op": "drop_collection",
            "coll": "docs"
        }))
        .unwrap();
        let out = try_execute(&store, &drop).unwrap().unwrap();
        assert_eq!(out["dropped"], true);
        assert!(store.sharded_catalog("docs").unwrap().is_none());
        assert!(!dir.path().join("docs").exists());
    }

    #[test]
    fn point_surface_executes_against_sharded_collection() {
        let dir = tempfile::tempdir().unwrap();
        let sharded = ShardedCollection::create(
            dir.path(),
            "docs",
            nonodb_core::shard::ShardOptions {
                shards: 4,
                map_size: 16 * 1024 * 1024,
                ..Default::default()
            },
        )
        .unwrap();
        let store = Store::open(dir.path()).unwrap();
        store.register_sharded("docs", sharded.catalog()).unwrap();
        drop(sharded);

        let set_history: Request = serde_json::from_value(json!({
            "op": "set_collection_history",
            "coll": "docs",
            "max_versions": 5
        }))
        .unwrap();
        let out = try_execute(&store, &set_history).unwrap().unwrap();
        assert_eq!(out["max_versions"], 5);
        let get_history: Request = serde_json::from_value(json!({
            "op": "get_collection_history",
            "coll": "docs"
        }))
        .unwrap();
        let out = try_execute(&store, &get_history).unwrap().unwrap();
        assert_eq!(out["max_versions"], 5);

        let insert: Request = serde_json::from_value(json!({
            "op": "insert",
            "coll": "docs",
            "doc": {"_id": "doc-1", "n": 1}
        }))
        .unwrap();
        let out = try_execute(&store, &insert).unwrap().unwrap();
        assert_eq!(out["inserted_id"], "doc-1");

        let find: Request = serde_json::from_value(json!({
            "op": "find",
            "coll": "docs",
            "filter": {"_id": "doc-1"}
        }))
        .unwrap();
        let out = try_execute(&store, &find).unwrap().unwrap();
        assert_eq!(out.as_array().unwrap().len(), 1);

        let explain_find: Request = serde_json::from_value(json!({
            "op": "explain",
            "coll": "docs",
            "filter": {"n": {"$gte": 0}},
            "sort": [["n", 1]]
        }))
        .unwrap();
        let out = try_execute(&store, &explain_find).unwrap().unwrap();
        assert_eq!(out["sharded"], true);
        assert_eq!(out["plan"], "scatter-gather");
        assert!(out["targeted_shards"].as_array().unwrap().is_empty());
        assert_eq!(out["stages"], json!(["$match", "$sort"]));
        assert_eq!(out["merge"], "global-sort-merge");
        assert_eq!(out["estimates"]["basis"], "collection_rows_upper_bound");
        assert!(out["limits"]["max_docs"].as_u64().unwrap() > 0);
        let metadata = &out["sharding_metadata"];
        assert_eq!(metadata["routing"]["shard_count"], 4);
        assert_eq!(metadata["shards"].as_array().unwrap().len(), 4);
        assert_eq!(metadata["requests"]["shards"].as_array().unwrap().len(), 4);

        let lookup: Request = serde_json::from_value(json!({
            "op": "lookup",
            "coll": "docs",
            "values": ["doc-1", "missing"]
        }))
        .unwrap();
        let out = try_execute(&store, &lookup).unwrap().unwrap();
        assert_eq!(out["found"], 1);
        assert_eq!(out["results"].as_array().unwrap().len(), 2);
        assert_eq!(out["results"][0]["_id"], "doc-1");
        assert!(out["results"][1].is_null());

        let explain: Request = serde_json::from_value(json!({
            "op": "explain_lookup",
            "coll": "docs",
            "values": ["doc-1", "missing"]
        }))
        .unwrap();
        let out = try_execute(&store, &explain).unwrap().unwrap();
        assert_eq!(out["selected_index"], "_id_");
        assert_eq!(out["found"], 1);
        assert_eq!(out["missing"], 1);
        assert_eq!(out["sharded"], true);
        assert_eq!(out["plan"], "targeted");
        assert_eq!(out["shards"], 4);
        assert_eq!(out["targeted_shards"].as_array().unwrap().len(), 1);
        assert!(out["limits"]["max_lookup_values"].as_u64().unwrap() > 0);

        let scatter: Request = serde_json::from_value(json!({
            "op": "explain_lookup",
            "coll": "docs",
            "by": "_id",
            "values": [1]
        }))
        .unwrap();
        let out = try_execute(&store, &scatter).unwrap().unwrap();
        assert_eq!(out["plan"], "scatter");
        assert_eq!(out["targeted_shards"].as_array().unwrap().len(), 0);
        assert_eq!(out["merge"], "scatter-gather");

        let fam: Request = serde_json::from_value(json!({
            "op": "find_and_modify",
            "coll": "docs",
            "filter": {"_id": "doc-1"},
            "update": {"$set": {"n": 5}},
            "new": true
        }))
        .unwrap();
        let out = try_execute(&store, &fam).unwrap().unwrap();
        assert_eq!(out["value"]["n"], 5);
        assert_eq!(out["modified"], 1);

        let history_req: Request = serde_json::from_value(json!({
            "op": "history",
            "coll": "docs",
            "id": "doc-1"
        }))
        .unwrap();
        let out = try_execute(&store, &history_req).unwrap().unwrap();
        let revisions = out["revisions"].as_array().unwrap();
        assert_eq!(revisions.len(), 2);
        assert_eq!(revisions[0]["op"], "update");
        assert_eq!(revisions[1]["op"], "insert");

        let version_req: Request = serde_json::from_value(json!({
            "op": "get_version",
            "coll": "docs",
            "id": "doc-1",
            "version": revisions[1]["rev"].as_u64().unwrap()
        }))
        .unwrap();
        let out = try_execute(&store, &version_req).unwrap().unwrap();
        assert_eq!(out["rev"], revisions[1]["rev"]);

        let count: Request = serde_json::from_value(json!({
            "op": "count",
            "coll": "docs",
            "filter": {}
        }))
        .unwrap();
        let out = try_execute(&store, &count).unwrap().unwrap();
        assert_eq!(out["count"], 1);

        let write_batch: Request = serde_json::from_value(json!({
            "op": "write_batch",
            "ops": []
        }))
        .unwrap();
        let err = preflight_request(&store, &write_batch).unwrap_err();
        assert_eq!(err.code, "unsupported_operation");
        assert_eq!(
            err.details.as_ref().and_then(|value| value.get("reason")),
            Some(&Value::String("cross_shard_atomicity_not_wired".into()))
        );

        let update: Request = serde_json::from_value(json!({
            "op": "update",
            "coll": "docs",
            "filter": {"_id": "doc-1"},
            "update": {"$set": {"n": 2}}
        }))
        .unwrap();
        let out = try_execute(&store, &update).unwrap().unwrap();
        assert_eq!(out["modified"], 1);

        let cross: Request = serde_json::from_value(json!({
            "op": "delete",
            "coll": "docs",
            "filter": {"n": 2}
        }))
        .unwrap();
        let err = try_execute(&store, &cross).unwrap_err();
        assert_eq!(err.code, "unsupported_operation");
        assert!(err.message.starts_with("sharded: delete not supported"));

        let delete: Request = serde_json::from_value(json!({
            "op": "delete",
            "coll": "docs",
            "filter": {"_id": "doc-1"}
        }))
        .unwrap();
        let out = try_execute(&store, &delete).unwrap().unwrap();
        assert_eq!(out["deleted"], 1);
    }

    #[test]
    fn metadata_ops_publish_once_and_converge_every_shard() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path()).unwrap();
        let plan = ValidatedShardedCreate {
            shards: 10,
            shard_key: ShardKey::Hash,
            map_size: 64 * 1024 * 1024,
            profile: CollectionProfile::Columnar,
        };
        create_sharded(&store, "docs", &plan, Default::default()).unwrap();

        let set_ttl: Request = serde_json::from_value(json!({
            "op": "set_collection_ttl",
            "coll": "docs",
            "ttl_seconds": 1,
            "purge_history": false
        }))
        .unwrap();
        let before = store.sharded_catalog("docs").unwrap().unwrap().version;
        let out = try_execute(&store, &set_ttl).unwrap().unwrap();
        assert_eq!(out["ttl_seconds"], 1);
        assert_eq!(out["catalog_version"], before + 1);
        let catalog = store.sharded_catalog("docs").unwrap().unwrap();
        assert_eq!(catalog.version, before + 1);
        assert_eq!(catalog.ttl_seconds, Some(1));
        let collection = cached_sharded(dir.path(), "docs").unwrap();
        for shard in collection.shard_metadata_all().unwrap() {
            assert_eq!(shard.ttl_seconds, Some(1), "shard {}", shard.id);
            assert_eq!(shard.ttl_after, None, "shard {}", shard.id);
        }
        drop(collection);

        for index in 0..100 {
            let insert: Request = serde_json::from_value(json!({
                "op": "insert",
                "coll": "docs",
                "doc": {"_id": format!("ttl-{index:03}"), "n": index}
            }))
            .unwrap();
            try_execute(&store, &insert).unwrap().unwrap();
        }
        let count: Request = serde_json::from_value(json!({
            "op": "count", "coll": "docs", "filter": {}
        }))
        .unwrap();
        assert_eq!(try_execute(&store, &count).unwrap().unwrap()["count"], 100);
        std::thread::sleep(std::time::Duration::from_millis(1400));
        assert_eq!(try_execute(&store, &count).unwrap().unwrap()["count"], 0);
        let collection = cached_sharded(dir.path(), "docs").unwrap();
        assert_eq!(collection.count(&json!({})).unwrap(), 0);
        drop(collection);

        let set_after: Request = serde_json::from_value(json!({
            "op": "set_collection_ttl_after",
            "coll": "docs",
            "field": "expires_at",
            "ttl_seconds": 60,
            "purge_history": true
        }))
        .unwrap();
        let before = store.sharded_catalog("docs").unwrap().unwrap().version;
        let out = try_execute(&store, &set_after).unwrap().unwrap();
        assert_eq!(out["ttl_field"], "expires_at");
        assert_eq!(out["catalog_version"], before + 1);
        let get_ttl: Request = serde_json::from_value(json!({
            "op": "get_collection_ttl", "coll": "docs"
        }))
        .unwrap();
        let out = try_execute(&store, &get_ttl).unwrap().unwrap();
        assert_eq!(out["ttl_seconds"], 60);
        assert_eq!(out["ttl_field"], "expires_at");
        assert_eq!(out["purge_history"], true);
        let collection = cached_sharded(dir.path(), "docs").unwrap();
        for shard in collection.shard_metadata_all().unwrap() {
            assert_eq!(
                shard.ttl_after,
                Some(("expires_at".into(), 60)),
                "shard {}",
                shard.id
            );
            assert!(shard.ttl_purge_history, "shard {}", shard.id);
        }
        drop(collection);

        let backfill: Request = serde_json::from_value(json!({
            "op": "backfill_collection_ttl",
            "coll": "docs",
            "field": "expires_at",
            "ttl_seconds": 60,
            "limit": 50,
            "dry_run": false
        }))
        .unwrap();
        let out = try_execute(&store, &backfill).unwrap().unwrap();
        assert!(out["result"].is_object());

        let before = store.sharded_catalog("docs").unwrap().unwrap().version;
        let settings = nonodb_core::columnar::Settings {
            storage: nonodb_core::columnar::Storage::Legacy,
            ..Default::default()
        };
        let set_columnar: Request = serde_json::from_value(json!({
            "op": "set_collection_columnar",
            "coll": "docs",
            "settings": settings
        }))
        .unwrap();
        let out = try_execute(&store, &set_columnar).unwrap().unwrap();
        assert_eq!(out["write_profile"], "columnar");
        assert_eq!(out["catalog_version"], before + 1);
        let collection = cached_sharded(dir.path(), "docs").unwrap();
        for shard in collection.shard_metadata_all().unwrap() {
            assert_eq!(shard.columnar, Some(settings.clone()), "shard {}", shard.id);
        }
        drop(collection);

        let set_history: Request = serde_json::from_value(json!({
            "op": "set_collection_history", "coll": "docs", "max_versions": 7
        }))
        .unwrap();
        try_execute(&store, &set_history).unwrap().unwrap();
        let set_ts: Request = serde_json::from_value(json!({
            "op": "set_collection_timeseries",
            "coll": "docs",
            "settings": {"timeField": "ts", "granularity": "seconds"}
        }))
        .unwrap();
        let out = try_execute(&store, &set_ts).unwrap().unwrap();
        assert_eq!(out["timeseries"]["time_field"], "ts");

        invalidate_sharded(dir.path(), "docs");
        let reopened = ShardedCollection::open(dir.path(), "docs").unwrap();
        assert_eq!(reopened.catalog().history_max_versions, Some(7));
        assert_eq!(reopened.catalog().ttl_field.as_deref(), Some("expires_at"));
        assert_eq!(reopened.catalog().effective_write_profile(), "columnar");
        assert_eq!(
            reopened.catalog().timeseries.as_ref().unwrap().time_field,
            "ts"
        );
    }

    #[test]
    fn sharded_aggregate_and_indexes_are_user_facing() {
        std::env::set_var("NONODB_AGGREGATE_ALLOW_SCAN", "1");
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path()).unwrap();
        let plan = ValidatedShardedCreate {
            shards: 3,
            shard_key: ShardKey::Hash,
            map_size: 32 * 1024 * 1024,
            profile: CollectionProfile::Columnar,
        };
        create_sharded(&store, "docs", &plan, Default::default()).unwrap();
        for index in 0..30 {
            let insert: Request = serde_json::from_value(json!({
                "op": "insert",
                "coll": "docs",
                "doc": {
                    "_id": format!("d{index:03}"),
                    "status": if index % 2 == 0 { "paid" } else { "other" },
                    "amount": index,
                }
            }))
            .unwrap();
            try_execute(&store, &insert).unwrap().unwrap();
        }

        let aggregate: Request = serde_json::from_value(json!({
            "op": "aggregate",
            "coll": "docs",
            "pipeline": [
                {"$group": {"_id": "$status", "n": {"$sum": 1}, "total": {"$sum": "$amount"}}},
                {"$sort": {"_id": 1}}
            ]
        }))
        .unwrap();
        let out = try_execute(&store, &aggregate).unwrap().unwrap();
        assert_eq!(out["results"].as_array().unwrap().len(), 2);
        assert_eq!(out["results"][0]["_id"], "other");

        let sidecar: Request = serde_json::from_value(json!({
            "op": "group_sidecar",
            "coll": "docs",
            "spec": {"_id": "$status", "n": {"$sum": 1}, "total": {"$sum": "$amount"}}
        }))
        .unwrap();
        let out = try_execute(&store, &sidecar).unwrap().unwrap();
        assert_eq!(out["shards"].as_array().unwrap().len(), 3);

        let create: Request = serde_json::from_value(json!({
            "op": "create_index",
            "coll": "docs",
            "fields": ["status", "amount"]
        }))
        .unwrap();
        let out = try_execute(&store, &create).unwrap().unwrap();
        assert_eq!(out["created"], json!(["status", "amount"]));

        let list: Request = serde_json::from_value(json!({
            "op": "list_indexes",
            "coll": "docs"
        }))
        .unwrap();
        let out = try_execute(&store, &list).unwrap().unwrap();
        assert!(out["indexes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|index| { index["fields"] == json!(["status", "amount"]) }));

        let drop: Request = serde_json::from_value(json!({
            "op": "drop_index",
            "coll": "docs",
            "field": "status+amount"
        }))
        .unwrap();
        let out = try_execute(&store, &drop).unwrap().unwrap();
        assert_eq!(out["dropped"], true);
    }

    #[test]
    fn p0_unsupported_matrix_has_one_assertion_per_group() {
        // Keep this list aligned with the contract table. Adding a new group
        // without a test is a deliberate review failure.
        let cases = [("watch", "events")];
        for (op, group) in cases {
            let found = spec(op);
            assert_eq!(found.group, group, "op {op}");
            assert!(!found.reason.is_empty(), "op {op}");
            let err = ApiError::new("unsupported_operation", "x");
            assert_eq!(err.code, "unsupported_operation");
        }
        assert!(unsupported_for_op("write_batch").is_none());
        assert!(unsupported_for_op("batch").is_none());
        assert!(unsupported_for_op("explain").is_none());
        assert!(unsupported_for_op("create_stream").is_none());
        assert!(unsupported_for_op("lookup").is_none());
        assert!(unsupported_for_op("explain_lookup").is_none());
        assert!(unsupported_for_op("find_and_modify").is_none());
        assert!(unsupported_for_op("history").is_none());
        assert!(unsupported_for_op("get_version").is_none());
        assert!(unsupported_for_op("set_collection_history").is_none());
        assert!(unsupported_for_op("get_collection_history").is_none());
        assert!(unsupported_for_op("list_collections").is_none());
        assert!(unsupported_for_op("sync").is_none());
        for op in [
            "sql",
            "explain_sql",
            "get_graph",
            "traverse",
            "shortest_path",
            "cypher",
            "all_shortest_paths",
            "graph_match",
            "graph_algorithm",
            "neighbors",
            "set_graph",
            "drop_graph",
            "reindex_graph",
            "create_text_index",
            "drop_text_index",
            "list_text_indexes",
            "create_fuzzy_index",
            "drop_fuzzy_index",
            "list_fuzzy_indexes",
            "create_vector_index",
            "drop_vector_index",
            "list_vector_indexes",
            "vector_search",
            "search",
            "search_all",
            "fuzzy",
            "hybrid_search",
            "reindex",
            "start_graph_job",
            "graph_job_status",
            "graph_job_result",
            "cancel_graph_job",
            "export_graph_job",
        ] {
            assert!(unsupported_for_op(op).is_none(), "{op} must be wired");
        }
        assert!(unsupported_for_op("insert").is_none());
        assert!(unsupported_for_op("find").is_none());
        assert!(unsupported_for_op("count").is_none());
        assert!(unsupported_for_op("cursor_find").is_none());
        assert!(unsupported_for_op("get_more").is_none());
        assert!(unsupported_for_op("close_cursor").is_none());
        assert!(unsupported_for_op("aggregate").is_none());
        assert!(unsupported_for_op("create_index").is_none());
        assert!(unsupported_for_op("create_indexes").is_none());
        assert!(unsupported_for_op("drop_index").is_none());
        assert!(unsupported_for_op("list_indexes").is_none());
        for op in [
            "index_status",
            "create_collection",
            "set_collection_ttl",
            "set_collection_ttl_after",
            "get_collection_ttl",
            "backfill_collection_ttl",
            "retain_timeseries",
            "get_collection_columnar",
            "set_collection_columnar",
            "get_collection_timeseries",
            "set_collection_timeseries",
            "get_collection_metrics",
        ] {
            assert!(unsupported_for_op(op).is_none(), "{op} must be wired");
        }
    }

    #[test]
    fn sharded_create_defaults_to_columnar_hash() {
        let options = ShardedOptions::default();
        let plan = options.validate(None).unwrap();
        assert_eq!(plan.shards, DEFAULT_SHARD_COUNT as usize);
        assert_eq!(plan.shard_key, ShardKey::Hash);
        assert_eq!(plan.profile, CollectionProfile::Columnar);
    }

    #[test]
    fn sharded_create_rejects_non_columnar_profiles() {
        for profile in [
            CollectionProfile::Standard,
            CollectionProfile::Vault,
            CollectionProfile::TimeSeries,
        ] {
            let err = ShardedOptions::default()
                .validate(Some(profile))
                .unwrap_err();
            assert_eq!(err.code, "unsupported_operation");
            assert!(err
                .message
                .starts_with("sharded: create_collection not supported"));
            assert_eq!(
                err.details.as_ref().and_then(|value| value.get("sharded")),
                Some(&Value::Bool(true))
            );
        }
    }

    #[test]
    fn sharded_create_validates_shard_count_and_map_size() {
        let zero = ShardedOptions {
            shards: Some(0),
            ..ShardedOptions::default()
        };
        assert_eq!(zero.validate(None).unwrap_err().code, "invalid_query");

        let too_many = ShardedOptions {
            shards: Some((shard_max_count() + 1) as u32),
            ..ShardedOptions::default()
        };
        assert_eq!(too_many.validate(None).unwrap_err().code, "shard_limit");

        let unaligned = ShardedOptions {
            map_size: Some(u64::try_from(nonodb_core::PAGE_SIZE + 1).unwrap()),
            ..ShardedOptions::default()
        };
        assert_eq!(unaligned.validate(None).unwrap_err().code, "invalid_query");
    }

    #[test]
    fn non_sharded_group_sidecar_status_and_start_are_routed() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path()).unwrap();
        let settings = nonodb_core::columnar::Settings {
            storage: nonodb_core::columnar::Storage::Segment,
            ..Default::default()
        };
        let coll = store.create_columnar_collection("docs", &settings).unwrap();
        for index in 0..50 {
            coll.insert_one(json!({"_id": format!("d{index}"), "g": index % 2}))
                .unwrap();
        }
        store.seal_columnar("docs").unwrap();
        let spec = json!({"_id": "$g", "n": {"$sum": 1}});
        let status: Request = serde_json::from_value(json!({
            "op": "group_sidecar",
            "coll": "docs",
            "spec": spec,
        }))
        .unwrap();
        let out = try_execute(&store, &status).unwrap().unwrap();
        assert_eq!(out["shards"].as_array().unwrap().len(), 1);
        assert_eq!(out["shards"][0]["state"], "missing");

        let start: Request = serde_json::from_value(json!({
            "op": "group_sidecar",
            "coll": "docs",
            "spec": spec,
            "start": true,
        }))
        .unwrap();
        let out = try_execute(&store, &start).unwrap().unwrap();
        assert!(matches!(
            out["shards"][0]["state"].as_str(),
            Some("building" | "ready")
        ));
        for _ in 0..200 {
            if store
                .group_sidecar_status("docs", &spec)
                .is_some_and(|status| status.state == "ready")
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert_eq!(
            store.group_sidecar_status("docs", &spec).unwrap().state,
            "ready"
        );
    }

    #[test]
    fn sharded_unique_index_outside_id_is_rejected_on_every_surface() {
        // The same helper backs `create_index`, `create_indexes`, and the
        // MongoDB wire path, so all three decisions are identical.
        let error = ensure_global_unique(&["email".to_string()], true).unwrap_err();
        assert_eq!(error.code, "unsupported_operation");
        assert_eq!(error.message, LOCAL_UNIQUE_MESSAGE);
        assert!(ensure_global_unique(&["_id".to_string()], true).is_ok());
        assert!(ensure_global_unique(&["email".to_string()], false).is_ok());
        assert!(ensure_global_unique(&["_id".to_string(), "n".to_string()], true).is_err());

        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path()).unwrap();
        let plan = ValidatedShardedCreate {
            shards: 3,
            shard_key: ShardKey::Hash,
            map_size: 16 * 1024 * 1024,
            profile: CollectionProfile::Columnar,
        };
        create_sharded(&store, "docs", &plan, Default::default()).unwrap();

        let create: Request = serde_json::from_value(json!({
            "op": "create_index", "coll": "docs", "field": "email", "unique": true
        }))
        .unwrap();
        let error = try_execute(&store, &create).unwrap_err();
        assert_eq!(error.code, "unsupported_operation");
        assert!(error.message.contains("local per shard"));

        let create_many: Request = serde_json::from_value(json!({
            "op": "create_indexes", "coll": "docs",
            "indexes": [
                {"field": "n"},
                {"field": "email", "unique": true}
            ]
        }))
        .unwrap();
        let error = try_execute(&store, &create_many).unwrap_err();
        assert_eq!(error.code, "unsupported_operation");
        let list: Request = serde_json::from_value(json!({
            "op": "list_indexes", "coll": "docs"
        }))
        .unwrap();
        let out = try_execute(&store, &list).unwrap().unwrap();
        assert_eq!(
            out["indexes"],
            json!([]),
            "validation must run before any shard mutation"
        );

        let create_id: Request = serde_json::from_value(json!({
            "op": "create_index", "coll": "docs", "field": "_id", "unique": true
        }))
        .unwrap();
        let out = try_execute(&store, &create_id).unwrap().unwrap();
        assert_eq!(out["created"], json!(["_id"]));
    }

    #[test]
    fn sharded_create_rejects_unknown_shard_key() {
        let options = ShardedOptions {
            shard_key: Some("field:tenant".into()),
            ..ShardedOptions::default()
        };
        let err = options.validate(None).unwrap_err();
        assert_eq!(err.code, "invalid_query");
        assert_eq!(
            err.details.as_ref().and_then(|value| value.get("field")),
            Some(&Value::String("sharded.shard_key".into()))
        );
    }
    #[test]
    fn index_status_handler_reads_catalog_and_migrates_legacy_metadata() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path()).unwrap();
        let plan = ValidatedShardedCreate {
            shards: 3,
            shard_key: ShardKey::Hash,
            map_size: 64 * 1024 * 1024,
            profile: CollectionProfile::Columnar,
        };
        create_sharded(&store, "docs", &plan, Default::default()).unwrap();
        let create: Request = serde_json::from_value(json!({
            "op": "create_index", "coll": "docs", "field": "n"
        }))
        .unwrap();
        try_execute(&store, &create).unwrap().unwrap();
        let status: Request = serde_json::from_value(json!({
            "op": "index_status", "coll": "docs"
        }))
        .unwrap();
        let out = try_execute(&store, &status).unwrap().unwrap();
        assert_eq!(out["shards"].as_array().unwrap().len(), 3);
        assert!(out["shards"]
            .as_array()
            .unwrap()
            .iter()
            .all(|shard| shard["indexes"]
                .as_array()
                .is_some_and(|rows| rows.len() == 1)));

        // Poison the catalog. A handler that falls back to
        // `list_indexes_by_shard()` returns the real `n` index and fails this.
        let path = dir.path().join("docs").join("catalog.json");
        let mut catalog: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        catalog.as_object_mut().unwrap().insert(
            "indexes".into(),
            serde_json::json!([
                [["catalog-sentinel", false]],
                [["catalog-sentinel", false]],
                [["catalog-sentinel", false]],
            ]),
        );
        std::fs::write(&path, serde_json::to_vec_pretty(&catalog).unwrap()).unwrap();
        invalidate_sharded(dir.path(), "docs");
        let out = try_execute(&store, &status).unwrap().unwrap();
        assert!(out["shards"]
            .as_array()
            .unwrap()
            .iter()
            .all(|shard| shard["indexes"]
                .as_array()
                .is_some_and(|rows| { rows.len() == 1 && rows[0][0] == "catalog-sentinel" })));

        // A legacy catalog has no `indexes` field. The handler must migrate it
        // once instead of reporting an empty index list.
        let mut catalog: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        catalog.as_object_mut().unwrap().remove("indexes");
        std::fs::write(&path, serde_json::to_vec_pretty(&catalog).unwrap()).unwrap();
        invalidate_sharded(dir.path(), "docs");
        let out = try_execute(&store, &status).unwrap().unwrap();
        assert!(out["shards"]
            .as_array()
            .unwrap()
            .iter()
            .all(|shard| shard["indexes"]
                .as_array()
                .is_some_and(|rows| rows.len() == 1)));
        // The migrated catalog now answers without reopening the shards.
        invalidate_sharded(dir.path(), "docs");
        let out = try_execute(&store, &status).unwrap().unwrap();
        assert!(out["shards"]
            .as_array()
            .unwrap()
            .iter()
            .all(|shard| shard["indexes"]
                .as_array()
                .is_some_and(|rows| rows.len() == 1)));
    }
}

#[cfg(test)]
mod sharded_cursor_tests {
    use super::*;
    use crate::cursor;
    use serde_json::json;

    fn setup() -> (tempfile::TempDir, Store) {
        let dir = tempfile::tempdir().unwrap();
        let sharded = ShardedCollection::create(
            dir.path(),
            "docs",
            nonodb_core::shard::ShardOptions {
                shards: 3,
                map_size: 16 * 1024 * 1024,
                ..Default::default()
            },
        )
        .unwrap();
        for index in 0..25 {
            sharded
                .insert_one(json!({"_id": format!("c{index:03}"), "v": index}))
                .unwrap();
        }
        let store = Store::open(dir.path()).unwrap();
        store.register_sharded("docs", sharded.catalog()).unwrap();
        drop(sharded);
        (dir, store)
    }

    fn find_state() -> cursor::State {
        cursor::State::new(
            "alice".into(),
            "default".into(),
            cursor::Kind::Find {
                coll: "docs".into(),
                filter: json!({}),
                projection: None,
                ascending: true,
                sort: Vec::new(),
                skip: 0,
                comment: None,
                max_time_ms: None,
                hint: None,
            },
            None,
            Some(7),
        )
    }

    #[test]
    fn join_foreign_collection_is_usable_before_and_after_other_reads() {
        let dir = tempfile::tempdir().unwrap();
        let docs = ShardedCollection::create(
            dir.path(),
            "docs",
            nonodb_core::shard::ShardOptions {
                shards: 3,
                map_size: 16 * 1024 * 1024,
                ..Default::default()
            },
        )
        .unwrap();
        let read_first = ShardedCollection::create(
            dir.path(),
            "foreign_read_first",
            nonodb_core::shard::ShardOptions {
                shards: 2,
                map_size: 16 * 1024 * 1024,
                ..Default::default()
            },
        )
        .unwrap();
        let join_first = ShardedCollection::create(
            dir.path(),
            "foreign_join_first",
            nonodb_core::shard::ShardOptions {
                shards: 2,
                map_size: 16 * 1024 * 1024,
                ..Default::default()
            },
        )
        .unwrap();
        docs.insert_one(json!({"_id": "h1", "fk": 1})).unwrap();
        for name in ["foreign_read_first", "foreign_join_first"] {
            for index in 0..2 {
                let target = if name == "foreign_read_first" {
                    &read_first
                } else {
                    &join_first
                };
                target
                    .insert_one(json!({"_id": format!("{name}-{index}"), "fk": 1}))
                    .unwrap();
            }
        }
        let store = Store::open(dir.path()).unwrap();
        store.register_sharded("docs", docs.catalog()).unwrap();
        store
            .register_sharded("foreign_read_first", read_first.catalog())
            .unwrap();
        store
            .register_sharded("foreign_join_first", join_first.catalog())
            .unwrap();
        drop((docs, read_first, join_first));

        let count = |name: &str| -> Request {
            serde_json::from_value(json!({"op": "count", "coll": name, "filter": {}})).unwrap()
        };
        let lookup = |name: &str| -> Request {
            serde_json::from_value(json!({
                "op": "aggregate", "coll": "docs",
                "pipeline": [
                    {"$match": {"_id": "h1"}},
                    {"$lookup": {"from": name, "localField": "fk", "foreignField": "fk", "as": "joined"}}
                ]
            }))
            .unwrap()
        };
        // Reader first, then join, then reader again.
        assert_eq!(
            try_execute(&store, &count("foreign_read_first"))
                .unwrap()
                .unwrap()["count"],
            2
        );
        let out = try_execute(&store, &lookup("foreign_read_first"))
            .unwrap()
            .unwrap();
        assert_eq!(out["results"][0]["joined"].as_array().unwrap().len(), 2);
        assert_eq!(
            try_execute(&store, &count("foreign_read_first"))
                .unwrap()
                .unwrap()["count"],
            2
        );
        // Join first (foreign not yet in the daemon cache), then a normal read.
        let out = try_execute(&store, &lookup("foreign_join_first"))
            .unwrap()
            .unwrap();
        assert_eq!(out["results"][0]["joined"].as_array().unwrap().len(), 2);
        assert_eq!(
            try_execute(&store, &count("foreign_join_first"))
                .unwrap()
                .unwrap()["count"],
            2
        );
    }

    #[test]
    fn sharded_cursor_shard_failure_returns_error_without_partial_rows() {
        let dir = tempfile::tempdir().unwrap();
        let sharded = ShardedCollection::create(
            dir.path(),
            "docs",
            nonodb_core::shard::ShardOptions {
                shards: 3,
                map_size: 16 * 1024 * 1024,
                ..Default::default()
            },
        )
        .unwrap();
        for index in 0..30 {
            sharded
                .insert_one(json!({"_id": format!("p{index:03}"), "v": index}))
                .unwrap();
        }
        let store = Store::open(dir.path()).unwrap();
        store.register_sharded("docs", sharded.catalog()).unwrap();
        drop(sharded);
        // Corrupt one shard after close. Opening/reading the logical cursor
        // must fail as a typed error; it must not return rows from the two
        // healthy shards as a silent partial page.
        std::fs::rename(
            dir.path().join("docs/shard-0001/data.mdb"),
            dir.path().join("docs/shard-0001/data.mdb.missing"),
        )
        .unwrap();
        let mut state = find_state();
        state.catalog_revision = store.sharded_catalog("docs").unwrap().unwrap().version;
        let result = crate::sharded_cursor_page(&store, "docs", &mut state, 10);
        assert!(
            result.is_err(),
            "corrupt shard unexpectedly produced rows: {result:?}"
        );
    }

    #[test]
    fn sharded_cursor_find_pages_without_dup_or_gap_and_resume_token() {
        let (_dir, store) = setup();
        let mut state = find_state();
        state.catalog_revision = store.sharded_catalog("docs").unwrap().unwrap().version;
        let mut seen = Vec::new();
        loop {
            let (docs, more) = crate::sharded_cursor_page(&store, "docs", &mut state, 7).unwrap();
            seen.extend(
                docs.iter()
                    .map(|doc| doc["_id"].as_str().unwrap().to_string()),
            );
            let token = state.resume_token(9);
            assert!(state.validate_resume_token(9, &token).is_ok());
            if !more {
                break;
            }
            // Simulate a reconnect: a clone carrying only the token's cursor
            // position must continue at the same place, not repeat a page.
            let resumed = state.clone();
            state = resumed;
        }
        assert_eq!(seen.len(), 25);
        assert_eq!(seen.first().unwrap(), "c000");
        assert_eq!(seen.last().unwrap(), "c024");
        let unique: std::collections::BTreeSet<_> = seen.iter().collect();
        assert_eq!(unique.len(), seen.len());
    }

    #[test]
    fn sharded_cursor_aggregate_pages_document_stages_and_close_is_idempotent() {
        let (_dir, store) = setup();
        let mut state = cursor::State::new(
            "alice".into(),
            "default".into(),
            cursor::Kind::Aggregate {
                coll: "docs".into(),
                filter: json!({"v": {"$gte": 20}}),
                stages: vec![json!({"$project": {"_id": 1, "double": {"$add": ["$v", "$v"]}}})],
                comment: None,
                max_time_ms: None,
            },
            None,
            Some(3),
        );
        state.catalog_revision = store.sharded_catalog("docs").unwrap().unwrap().version;
        let mut rows = Vec::new();
        loop {
            let (docs, more) = crate::sharded_cursor_page(&store, "docs", &mut state, 3).unwrap();
            rows.extend(docs);
            if !more {
                break;
            }
        }
        assert_eq!(rows.len(), 5);
        assert_eq!(rows[0]["double"], 40);
        let registry = cursor::Registry::new();
        let id = registry.open(state).unwrap();
        assert!(registry.close(id, "alice"));
        assert!(registry.close(id, "alice"));
        assert!(registry.begin(id, "alice").is_err());
    }
    #[test]
    fn sharded_observability_counts_are_per_logical_collection_and_shard() {
        let dir = tempfile::tempdir().unwrap();
        let sharded = ShardedCollection::create(
            dir.path(),
            "docs",
            nonodb_core::shard::ShardOptions {
                shards: 3,
                map_size: 16 * 1024 * 1024,
                ..Default::default()
            },
        )
        .unwrap();
        let mut ids: Vec<Option<String>> = vec![None; 3];
        for index in 0..10_000 {
            let id = format!("t46-observability-{index:04}");
            let shard = sharded.route_shard(&id);
            ids[shard].get_or_insert(id);
            if ids.iter().all(Option::is_some) {
                break;
            }
        }
        let ids: Vec<String> = ids.into_iter().flatten().collect();
        let store = Store::open(dir.path()).unwrap();
        store.register_sharded("docs", sharded.catalog()).unwrap();
        drop(sharded);

        // One document per shard through the daemon's cached handle, so the
        // counters observed below belong to the same handle the plan uses.
        // Single inserts avoid the global `insert_many` failpoint that other
        // tests toggle while this test runs in parallel.
        for id in &ids {
            let insert: Request = serde_json::from_value(json!({
                "op": "insert",
                "coll": "docs",
                "doc": {"_id": id},
            }))
            .unwrap();
            let out = try_execute(&store, &insert).unwrap().unwrap();
            assert_eq!(out["inserted_id"], id.as_str());
        }

        let explain: Request = serde_json::from_value(json!({
            "op": "explain",
            "coll": "docs",
            "filter": {"n": {"$gte": 0}}
        }))
        .unwrap();
        let out = try_execute(&store, &explain).unwrap().unwrap();
        assert_eq!(out["sharded"], true);
        let metadata = &out["sharding_metadata"];
        assert_eq!(metadata["routing"]["shard_count"], 3);
        assert_eq!(metadata["routing"]["shard_key"], "hash");
        assert_eq!(metadata["routing"]["catalog_version"], 1);
        let shards = metadata["shards"].as_array().unwrap();
        assert_eq!(shards.len(), 3);
        assert_eq!(
            shards
                .iter()
                .map(|row| row["rows"].as_u64().unwrap())
                .sum::<u64>(),
            3
        );
        let requests = metadata["requests"]["shards"].as_array().unwrap();
        assert_eq!(requests.len(), 3);
        assert_eq!(
            requests
                .iter()
                .map(|row| row["requests_total"].as_u64().unwrap())
                .sum::<u64>(),
            3
        );

        let metrics = collection_metrics(&store, "default", "docs").unwrap();
        assert_eq!(metrics["sharded"], true);
        assert_eq!(metrics["routing"]["shard_count"], 3);
        assert_eq!(metrics["shard_details"].as_array().unwrap().len(), 3);
        assert_eq!(metrics["storage"]["rows"], 3);
        assert!(metrics["guards"]["pressure"].is_number());
        assert!(metrics["index_builds"].is_array());
        assert!(metrics["reindex"].is_null());

        // A typed per-shard failure must leave the observability surface
        // intact and increment that shard's error counter.
        let duplicate: Request = serde_json::from_value(json!({
            "op": "insert",
            "coll": "docs",
            "doc": {"_id": ids[0]},
        }))
        .unwrap();
        let error = try_execute(&store, &duplicate).unwrap_err();
        assert_eq!(error.code, "duplicate_key");
        let metrics = collection_metrics(&store, "default", "docs").unwrap();
        assert_eq!(metrics["shard_details"].as_array().unwrap().len(), 3);
        let requests = metrics["requests"]["shards"].as_array().unwrap();
        assert_eq!(
            requests
                .iter()
                .map(|row| row["errors_total"].as_u64().unwrap())
                .sum::<u64>(),
            1
        );
    }

    #[test]
    fn sharded_insert_many_partial_commit_is_a_typed_error_not_success() {
        let dir = tempfile::tempdir().unwrap();
        let sharded = ShardedCollection::create(
            dir.path(),
            "docs",
            nonodb_core::shard::ShardOptions {
                shards: 3,
                map_size: 16 * 1024 * 1024,
                ..Default::default()
            },
        )
        .unwrap();
        // One explicit id per shard so the request really spans shards.
        let mut ids: Vec<Option<String>> = vec![None; 3];
        for index in 0..10_000 {
            let id = format!("t43-daemon-{index:04}");
            let shard = sharded.route_shard(&id);
            ids[shard].get_or_insert(id);
            if ids.iter().all(Option::is_some) {
                break;
            }
        }
        let ids: Vec<String> = ids.into_iter().flatten().collect();
        let store = Store::open(dir.path()).unwrap();
        store.register_sharded("docs", sharded.catalog()).unwrap();
        let failed_shard = sharded.route_shard(&ids[1]);
        drop(sharded);

        let request: Request = serde_json::from_value(json!({
            "op": "insert_many",
            "coll": "docs",
            "request_id": "daemon-partial-1",
            "docs": ids.iter().map(|id| json!({"_id": id})).collect::<Vec<_>>(),
        }))
        .unwrap();
        std::env::set_var("NONODB_SHARD_WRITE_FAIL_SHARD", failed_shard.to_string());
        std::env::set_var("NONODB_SHARD_WRITE_FAIL_PHASE", "before_commit");
        let error = try_execute(&store, &request).unwrap_err();
        std::env::remove_var("NONODB_SHARD_WRITE_FAIL_SHARD");
        std::env::remove_var("NONODB_SHARD_WRITE_FAIL_PHASE");

        assert_eq!(error.code, "partial_commit");
        let details = error.details.as_ref().expect("partial commit details");
        assert_eq!(details["retry_safe"], json!(true));
        assert_eq!(
            details["failed_shards"][0]["shard"],
            json!(failed_shard as u32)
        );
        assert_eq!(details["committed_shards"].as_array().unwrap().len(), 2);

        // The same request id completes the missing shard without duplicates.
        let value = try_execute(&store, &request).unwrap().unwrap();
        assert_eq!(value["inserted_ids"].as_array().unwrap().len(), 3);
        let collection = cached_sharded(store.env().path(), "docs").unwrap();
        assert_eq!(collection.count(&json!({})).unwrap(), 3);
    }
}
