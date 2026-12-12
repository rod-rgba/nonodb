//! Phase 1 logical sharding for columnar collections.
//!
//! A logical collection owns independent LMDB environments. Point operations
//! route by `_id`; writes that would touch multiple shards are rejected. This
//! module deliberately exposes sharding in the type so callers can see when a
//! query becomes scatter-gather.

use std::collections::{BTreeMap, HashSet, VecDeque};
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use fs2::FileExt;

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

use crate::columnar::Settings as ColumnarSettings;
use crate::cypher::CypherOptions;
use crate::error::{Error, Result, ShardFailure};
use crate::graph::{
    AllShortestPathsOptions, GraphAlgorithmOptions, GraphDef, GraphMatchOptions, HybridOptions,
    NeighborsOptions, ShortestPathOptions, TraverseOptions,
};
use crate::replication::{ReplicationChange, ReplicationOp};
use crate::search::{SearchIndexDef, SearchKind};
use crate::search_all::SearchAllRequest;
use crate::vector::{VectorDef, VectorMetric};
use crate::{
    FindAndModifyOptions, FindAndModifyOutcome, FindQuery, HistoryEntry, IndexSpec, LookupStats,
    Store, MAX_LOOKUP_RESPONSE_BYTES, MAX_LOOKUP_VALUES,
};

const CATALOG_FILE: &str = "catalog.json";
const CATALOG_LOCK: &str = "CATALOG.lock";
const SHARD_COLLECTION: &str = "docs";
/// Catalog schema written by this build. Schema 1 is the legacy format
/// (absolute shard paths, no lifecycle state, no routing epoch).
pub const CATALOG_SCHEMA: u32 = 2;
/// Catalog schema of `catalog.json` files written before catalog v2.
pub const LEGACY_CATALOG_SCHEMA: u32 = 1;
/// Logical profile of a sharded collection. Sharding is a separate axis from
/// the storage profile (see `docs/sharding-backend-contract.md` §9 D1).
pub const SHARDED_PROFILE: &str = "columnar";
const SHARD_DIR_PREFIX: &str = "shard-";
/// Resume marker for a restarted sharded reindex.
const REINDEX_PROGRESS_FILE: &str = "reindex-progress.json";
const REINDEX_PROGRESS_SCHEMA: u32 = 1;
/// Per-shard idempotency ledger. Records live in the same LMDB transaction as
/// the documents they describe, so a committed shard write always has a
/// committed replay record and a rolled-back write always leaves no record.
const SHARD_OPS_DB: &str = "shard_ops";
const SHARD_OP_SCHEMA: u32 = 1;
const DEFAULT_SHARD_OP_TTL_SECS: u64 = 86_400;

#[derive(Debug, Serialize, Deserialize)]
struct ShardOpRecord {
    schema: u32,
    fingerprint: u64,
    ids: Vec<String>,
    created_ms: u64,
}

/// Per-shard reindex checkpoint, persisted after each completed shard.
///
/// `catalog_version` is the catalog identity the pass started on. Index
/// definitions live in the catalog, so a marker written for a different
/// version describes a different index set and must not be resumed silently.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct ShardReindexProgress {
    schema: u32,
    shards: usize,
    completed: Vec<usize>,
    per_shard: Vec<Value>,
    reindexed: usize,
    /// Absent on markers written before catalog identity was recorded.
    #[serde(default)]
    catalog_version: Option<u64>,
}

/// Test-only failpoint: stop a sharded reindex after N completed shards.
fn reindex_stop_after() -> Option<usize> {
    #[cfg(debug_assertions)]
    {
        if let Ok(value) = std::env::var("NONODB_SHARD_REINDEX_STOP_AFTER") {
            if let Ok(count) = value.parse::<usize>() {
                return Some(count);
            }
        }
        None
    }
    #[cfg(not(debug_assertions))]
    {
        None
    }
}

/// Test-only failpoint: make exactly one shard's reindex return a real error.
fn reindex_fail_shard() -> Option<usize> {
    #[cfg(debug_assertions)]
    {
        if let Ok(value) = std::env::var("NONODB_SHARD_REINDEX_FAIL_SHARD") {
            if let Ok(shard) = value.parse::<usize>() {
                return Some(shard);
            }
        }
        None
    }
    #[cfg(not(debug_assertions))]
    {
        None
    }
}

/// Test-only failpoint: make one shard of one index fan-out operation fail.
///
/// `NONODB_SHARD_INDEX_FAIL_SHARD` selects the shard. The optional
/// `NONODB_SHARD_INDEX_FAIL_OP` narrows the failure to one operation name so a
/// test can drop an index while ordinary reads keep working.
fn index_failpoint(operation: &str) -> Option<usize> {
    #[cfg(debug_assertions)]
    {
        let shard = std::env::var("NONODB_SHARD_INDEX_FAIL_SHARD")
            .ok()?
            .parse::<usize>()
            .ok()?;
        if let Ok(filter) = std::env::var("NONODB_SHARD_INDEX_FAIL_OP") {
            if filter != operation {
                return None;
            }
        }
        Some(shard)
    }
    #[cfg(not(debug_assertions))]
    {
        let _ = operation;
        None
    }
}

/// Test-only failpoint: make one shard of one maintenance fan-out fail.
///
/// `NONODB_SHARD_MAINTENANCE_FAIL` uses the form `<operation>:<shard>`, for
/// example `ttl_sweep:1` or `compact:0`. It is only honoured in debug builds.
fn shard_maintenance_failpoint(operation: &str, shard: usize) -> Option<Error> {
    #[cfg(debug_assertions)]
    {
        let selected = std::env::var("NONODB_SHARD_MAINTENANCE_FAIL").ok()?;
        let (wanted, index) = selected.split_once(':')?;
        if wanted != operation || index.parse::<usize>().ok()? != shard {
            return None;
        }
        Some(Error::Query(format!(
            "injected {operation} failure on shard {shard} (test failpoint)"
        )))
    }
    #[cfg(not(debug_assertions))]
    {
        let _ = (operation, shard);
        None
    }
}

fn shard_partial_failure(operation: &str, failures: &[String]) -> Error {
    Error::ShardedUnsupported {
        operation: operation.to_string(),
        reason: format!("partial failure on {}", failures.join("; ")),
    }
}

fn index_injected_failure(operation: &str, shard: usize) -> Option<Error> {
    (index_failpoint(operation) == Some(shard)).then(|| {
        Error::Query(format!(
            "injected {operation} failure on shard {shard} (test failpoint)"
        ))
    })
}

/// Test-only failpoint for the two partial-commit phases of a shard batch.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ShardWriteFailure {
    BeforeCommit,
    AfterCommit,
}

fn shard_write_failpoint(shard: usize) -> Option<ShardWriteFailure> {
    #[cfg(debug_assertions)]
    {
        let selected = std::env::var("NONODB_SHARD_WRITE_FAIL_SHARD")
            .ok()?
            .parse::<usize>()
            .ok()?;
        if selected != shard {
            return None;
        }
        match std::env::var("NONODB_SHARD_WRITE_FAIL_PHASE")
            .ok()
            .as_deref()
        {
            Some("after_commit") => Some(ShardWriteFailure::AfterCommit),
            _ => Some(ShardWriteFailure::BeforeCommit),
        }
    }
    #[cfg(not(debug_assertions))]
    {
        let _ = shard;
        None
    }
}

fn shard_op_ttl_ms() -> u64 {
    std::env::var("NONODB_SHARD_OP_TTL_SECS")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(DEFAULT_SHARD_OP_TTL_SECS)
        .saturating_mul(1_000)
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

fn validate_request_id(request_id: &str) -> Result<()> {
    if request_id.is_empty() {
        return Err(Error::Query("`request_id` must not be empty".into()));
    }
    if request_id.len() > 128 {
        return Err(Error::Query(
            "`request_id` must be at most 128 bytes".into(),
        ));
    }
    if !request_id
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b':'))
    {
        return Err(Error::Query(
            "`request_id` may only contain ASCII letters, digits, `-`, `_`, `.`, and `:`".into(),
        ));
    }
    Ok(())
}

fn shard_op_key(collection: &str, catalog_version: u64, request_id: &str, shard: usize) -> Vec<u8> {
    format!(
        "{SHARD_OP_SCHEMA}\0{collection}\0{catalog_version}\0{request_id}\0{shard}\0insert_many"
    )
    .into_bytes()
}

fn shard_batch_fingerprint(rows: &[Value]) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for row in rows {
        let Ok(bytes) = serde_json::to_vec(row) else {
            continue;
        };
        for byte in bytes {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
        hash ^= 0xff;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn deterministic_insert_id(request_id: &str, index: usize) -> String {
    let mut hash = stable_hash(request_id);
    hash ^= index as u64;
    hash = hash.wrapping_mul(0x100000001b3);
    format!("{hash:016x}-{index:08x}")
}

fn read_shard_op(
    db: &crate::heed::Database<crate::heed::types::Bytes, crate::heed::types::Bytes>,
    wtxn: &crate::heed::RwTxn<'_>,
    key: &[u8],
) -> Result<Option<ShardOpRecord>> {
    let Some(raw) = db.get(wtxn, key)? else {
        return Ok(None);
    };
    let record: ShardOpRecord = serde_json::from_slice(raw)?;
    if record.schema != SHARD_OP_SCHEMA {
        return Ok(None);
    }
    if now_ms().saturating_sub(record.created_ms) > shard_op_ttl_ms() {
        return Ok(None);
    }
    Ok(Some(record))
}

fn has_search_index(
    collection: &crate::Collection<'_>,
    kind: SearchKind,
    name: &str,
) -> Result<bool> {
    Ok(match kind {
        SearchKind::Text => collection
            .list_text_indexes()?
            .iter()
            .any(|item| item == name),
        SearchKind::Fuzzy => collection
            .list_fuzzy_indexes()?
            .iter()
            .any(|item| item == name),
    })
}

/// How a document `_id` maps to a physical shard.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ShardKey {
    #[default]
    Hash,
    /// Test/import helper: IDs carry a trailing `-sNN` shard suffix.
    Suffix,
}

impl ShardKey {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Hash => "hash",
            Self::Suffix => "suffix",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "hash" => Some(Self::Hash),
            "suffix" => Some(Self::Suffix),
            _ => None,
        }
    }
}

/// Lifecycle state of the whole logical collection (catalog level).
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CatalogState {
    /// A new catalog version is being materialized in a staging directory.
    Building,
    #[default]
    Active,
    /// Marked for deletion; data is draining and reads are no longer routed.
    Dropping,
    /// Catalog unreadable or the shard layout cannot be repaired.
    Failed,
}

impl CatalogState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Building => "building",
            Self::Active => "active",
            Self::Dropping => "dropping",
            Self::Failed => "failed",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "building" => Some(Self::Building),
            "active" => Some(Self::Active),
            "dropping" => Some(Self::Dropping),
            "failed" => Some(Self::Failed),
            _ => None,
        }
    }
}

/// Per-shard lifecycle state.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ShardState {
    Building,
    #[default]
    Active,
    Draining,
    Failed,
}

impl ShardState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Building => "building",
            Self::Active => "active",
            Self::Draining => "draining",
            Self::Failed => "failed",
        }
    }
}

/// Public health state reported by `list_collections`.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ShardHealthState {
    #[default]
    Ok,
    Degraded,
    Building,
    Dropping,
    Failed,
}

impl ShardHealthState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Degraded => "degraded",
            Self::Building => "building",
            Self::Dropping => "dropping",
            Self::Failed => "failed",
        }
    }
}

/// A physical shard recorded in the catalog.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ShardEntry {
    pub id: usize,
    /// Catalog schema 2: path relative to the database root. Schema 1
    /// catalogs may still contain absolute paths, which are honoured as-is.
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub rows: u64,
    #[serde(default)]
    pub state: ShardState,
}

/// Metadata-only health snapshot. Computed without opening a single shard
/// environment: only the catalog and the shard directories are inspected.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct ShardHealth {
    pub state: ShardHealthState,
    pub shards_total: usize,
    /// Number of shards reported as open. The core catalog layer never opens
    /// shards, so it reports the number of shard environments present on disk.
    /// The daemon's shard pool overrides this with the real open count.
    pub shards_open: usize,
    pub shards_missing: usize,
    pub shards_failed: usize,
    pub active_catalog_version: u64,
    pub repair_required: bool,
}

impl ShardHealth {
    pub fn is_ok(&self) -> bool {
        self.state == ShardHealthState::Ok
    }

    pub fn to_value(&self) -> Value {
        json!({
            "state": self.state.as_str(),
            "shards_total": self.shards_total,
            "shards_open": self.shards_open,
            "shards_missing": self.shards_missing,
            "shards_failed": self.shards_failed,
            "active_catalog_version": self.active_catalog_version,
            "repair_required": self.repair_required,
        })
    }
}

/// Result of comparing a catalog with the shard directories on disk.
///
/// `missing_shards` and `failed_shards` are recorded shards that cannot be
/// used. `extra_shards` are `shard-*` directories below the collection root
/// that no catalog entry references; they are never silently deleted because
/// they may hold the only copy of an interrupted publish.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ShardLayoutReport {
    pub name: String,
    pub catalog_version: u64,
    pub shards_recorded: usize,
    pub shards_present: usize,
    pub missing_shards: Vec<usize>,
    pub failed_shards: Vec<usize>,
    pub extra_shards: Vec<String>,
}

impl ShardLayoutReport {
    pub fn is_clean(&self) -> bool {
        self.missing_shards.is_empty()
            && self.failed_shards.is_empty()
            && self.extra_shards.is_empty()
    }

    pub fn to_value(&self) -> Value {
        json!({
            "name": self.name,
            "catalog_version": self.catalog_version,
            "shards_recorded": self.shards_recorded,
            "shards_present": self.shards_present,
            "missing_shards": self.missing_shards,
            "failed_shards": self.failed_shards,
            "extra_shards": self.extra_shards,
            "clean": self.is_clean(),
        })
    }
}

/// Outcome of an offline catalog/disk repair pass.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ShardRepairReport {
    pub name: String,
    pub catalog_version_before: u64,
    pub catalog_version_after: u64,
    pub shards_recorded: usize,
    pub shards_present: usize,
    pub removed_temp_files: usize,
    pub cleared_repair_required: bool,
    pub activated_building: bool,
    pub repaired: bool,
}

impl ShardRepairReport {
    pub fn to_value(&self) -> Value {
        json!({
            "name": self.name,
            "catalog_version_before": self.catalog_version_before,
            "catalog_version_after": self.catalog_version_after,
            "shards_recorded": self.shards_recorded,
            "shards_present": self.shards_present,
            "removed_temp_files": self.removed_temp_files,
            "cleared_repair_required": self.cleared_repair_required,
            "activated_building": self.activated_building,
            "repaired": self.repaired,
        })
    }
}

/// Options for creating a logical sharded collection.
#[derive(Debug, Clone)]
pub struct ShardOptions {
    pub shards: usize,
    pub map_size: usize,
    pub settings: ColumnarSettings,
    pub key: ShardKey,
}

impl Default for ShardOptions {
    fn default() -> Self {
        Self {
            shards: 10,
            map_size: std::env::var("NONODB_MAP_SIZE")
                .ok()
                .and_then(|value| value.parse().ok())
                .unwrap_or(32usize * 1024 * 1024 * 1024),
            settings: ColumnarSettings::default(),
            key: ShardKey::Hash,
        }
    }
}

fn default_catalog_schema() -> u32 {
    // Missing `schema` means the file predates catalog v2.
    LEGACY_CATALOG_SCHEMA
}

fn default_catalog_version() -> u64 {
    1
}

fn default_routing_epoch() -> u64 {
    1
}

fn default_map_size() -> usize {
    ShardOptions::default().map_size
}

/// One immutable routing step added by a completed reshard.
///
/// Routing is evaluated from the newest step to the oldest: a document belongs
/// to `shard` when its hash is congruent to `shard` modulo `shard_count`.
/// Appending a step therefore moves documents **only onto the new shard**;
/// every other document keeps its previous physical shard. Legacy catalogs
/// have no steps and keep the historical `hash % shard_count` routing.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RoutingStep {
    pub shard_count: usize,
    pub shard: usize,
}

/// Durable phase of an interrupted add-shard/rollback operation.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ReshardPhase {
    /// Copy documents that route to the new shard. Source copies stay intact.
    Copying,
    /// Delete the source copies after every moved document was verified.
    Deleting,
    /// Copy documents from the added shard back to the previous topology.
    RollingBack,
}

impl ReshardPhase {
    pub fn label(self) -> &'static str {
        match self {
            Self::Copying => "copying",
            Self::Deleting => "deleting",
            Self::RollingBack => "rolling_back",
        }
    }
}

/// Journal for one in-flight reshard. It lives in `catalog.json`, so every
/// progress step is durable and a restart can resume from the recorded phase.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ShardMigration {
    pub operation: String,
    pub previous_shards: usize,
    pub previous_routing_epoch: u64,
    pub added: ShardEntry,
    pub phase: ReshardPhase,
    #[serde(default)]
    pub copy_done: Vec<usize>,
    #[serde(default)]
    pub delete_done: Vec<usize>,
    #[serde(default)]
    pub moved_documents: u64,
    #[serde(default)]
    pub started_ms: u64,
}

impl ShardMigration {
    pub fn phase_label(&self) -> &'static str {
        self.phase.label()
    }
}

/// The last completed add-shard operation, retained so it can be rolled back.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ReshardRecord {
    pub added_shard: ShardEntry,
    pub previous_shards: usize,
    pub previous_routing_epoch: u64,
    pub completed_version: u64,
}

/// Versioned on-disk catalog of a logical sharded collection.
///
/// Schema 2 adds lifecycle state, a routing epoch, relative shard paths and
/// per-shard row counts. Every new field is `serde(default)`, so legacy
/// schema-1 `catalog.json` files keep loading unchanged.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShardCatalog {
    /// Catalog schema version; `1` for legacy files without the field.
    #[serde(default = "default_catalog_schema")]
    pub schema: u32,
    /// Monotonic catalog version, bumped on every published metadata change.
    #[serde(default = "default_catalog_version")]
    pub version: u64,
    pub name: String,
    #[serde(default = "default_shard_collection")]
    pub collection: String,
    /// Logical profile. Sharded collections keep `columnar` (contract §9 D1).
    #[serde(default = "default_profile")]
    pub profile: String,
    #[serde(default)]
    pub settings: ColumnarSettings,
    #[serde(default = "default_map_size")]
    pub map_size: usize,
    #[serde(default)]
    pub key: ShardKey,
    /// Immutable routing epoch. The shard count may only change together with
    /// a new epoch, so old routing decisions remain interpretable.
    #[serde(default = "default_routing_epoch")]
    pub routing_epoch: u64,
    /// Immutable routing steps appended by completed add-shard operations.
    /// Empty means the legacy modulo routing of the initial shard count.
    #[serde(default)]
    pub routing_steps: Vec<RoutingStep>,
    /// In-flight reshard journal. While present the collection is in
    /// `building` and data operations fail with `catalog_busy` instead of
    /// reading a half-moved document set.
    #[serde(default)]
    pub migration: Option<ShardMigration>,
    /// Last completed add-shard, retained as the rollback target.
    #[serde(default)]
    pub last_reshard: Option<ReshardRecord>,
    #[serde(default)]
    pub state: CatalogState,
    /// Logical TTL retention; shards must converge to it (contract §2.2 TTL).
    #[serde(default)]
    pub ttl_seconds: Option<u64>,
    /// Date-field TTL mode. `None` means insertion-based TTL (or no TTL).
    #[serde(default)]
    pub ttl_field: Option<String>,
    #[serde(default)]
    pub ttl_purge_history: bool,
    /// Adaptive write profile selected for the whole collection
    /// (`standard`, `columnar`, or `segment`). Empty on legacy catalogs.
    #[serde(default)]
    pub write_profile: String,
    /// Time-series settings when the logical collection is time-series.
    #[serde(default)]
    pub timeseries: Option<crate::timeseries::Settings>,
    #[serde(default)]
    pub history_max_versions: Option<usize>,
    /// Per-shard `(index name, unique)` metadata. `None` means a catalog
    /// written before index metadata was recorded; new collections and index
    /// changes fill it. `index_status` reads this instead of opening shards.
    #[serde(default)]
    pub indexes: Option<Vec<Vec<(String, bool)>>>,
    /// Set by startup reconciliation when the catalog and the on-disk shard
    /// directories disagree and an operator must intervene.
    #[serde(default)]
    pub repair_required: bool,
    /// Role epoch written by a manual promotion of a replica.  A promoted
    /// replica refuses writers that still present an older epoch.
    #[serde(default)]
    pub replication_epoch: u64,
    #[serde(default)]
    pub shards: Vec<ShardEntry>,
    /// Last reconciled health snapshot written by the daemon. Offline tools
    /// may leave it at the default; [`ShardCatalog::health`] recomputes it
    /// from the filesystem when a root is available.
    #[serde(default)]
    pub health: ShardHealth,
}

fn default_shard_collection() -> String {
    SHARD_COLLECTION.to_string()
}

fn default_profile() -> String {
    SHARDED_PROFILE.to_string()
}

/// Everything `list_collections` needs about a sharded collection, derived
/// from the catalog and the filesystem only. No shard environment is opened.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CatalogInfo {
    pub name: String,
    pub profile: String,
    pub sharded: bool,
    pub catalog_version: u64,
    pub schema: u32,
    pub routing_epoch: u64,
    pub state: CatalogState,
    pub shard_key: ShardKey,
    pub shard_count: usize,
    pub map_size: usize,
    pub settings: ColumnarSettings,
    pub ttl_seconds: Option<u64>,
    pub ttl_field: Option<String>,
    pub ttl_purge_history: bool,
    pub write_profile: String,
    pub timeseries: Option<crate::timeseries::Settings>,
    /// `true` when every recorded shard path is relative to the database root.
    pub relative_paths: bool,
    pub repair_required: bool,
    pub shards: Vec<ShardEntry>,
    pub health: ShardHealth,
}

impl CatalogInfo {
    /// Builds the `collection_info` entry of `list_collections`.
    pub fn collection_info(&self) -> Value {
        json!({
            "name": self.name,
            "profile": self.profile,
            "columnar": self.settings,
            "sharded": true,
            "shard_count": self.shard_count,
            "shard_key": self.shard_key.as_str(),
            "catalog_version": self.catalog_version,
            "routing_epoch": self.routing_epoch,
            "ttl_seconds": self.ttl_seconds,
            "ttl_field": self.ttl_field,
            "ttl_purge_history": self.ttl_purge_history,
            "write_profile": self.write_profile,
            "timeseries": self.timeseries,
            "health": self.health,
        })
    }
}

fn write_profile_for_settings(settings: &ColumnarSettings) -> &'static str {
    if settings.storage == crate::columnar::Storage::Legacy {
        "columnar"
    } else {
        "segment"
    }
}

impl ShardCatalog {
    /// Number of recorded shards (not the number of open environments).
    pub fn shard_count(&self) -> usize {
        self.shards.len()
    }

    /// Reconciles derived health fields when a catalogue was registered by an
    /// offline tool that only wrote the shard list.
    pub fn normalized_health(&self) -> ShardHealth {
        let mut health = self.health.clone();
        if health.shards_total == 0 {
            health.shards_total = self.shards.len();
        }
        if health.active_catalog_version == 0 {
            health.active_catalog_version = self.version;
        }
        if health.shards_open == 0 && health.shards_missing == 0 && health.shards_failed == 0 {
            health.shards_open = self.shards.len();
        }
        health
    }

    /// Additive `list_collections.collection_info[]` fields.
    pub fn info_fields(&self) -> serde_json::Map<String, Value> {
        let mut info = serde_json::Map::new();
        info.insert("sharded".into(), Value::Bool(true));
        info.insert("shard_count".into(), json!(self.shard_count()));
        info.insert("shard_key".into(), json!(self.key));
        info.insert("catalog_version".into(), json!(self.version));
        info.insert("routing_epoch".into(), json!(self.routing_epoch));
        info.insert("state".into(), json!(self.state.as_str()));
        info.insert("health".into(), self.normalized_health().to_value());
        info.insert("ttl_seconds".into(), json!(self.ttl_seconds));
        info.insert("ttl_field".into(), json!(self.ttl_field));
        info.insert("ttl_purge_history".into(), json!(self.ttl_purge_history));
        info.insert(
            "write_profile".into(),
            json!(self.effective_write_profile()),
        );
        info.insert("timeseries".into(), json!(self.timeseries));
        info
    }

    /// The adaptive write profile stored in this catalog. Legacy catalogs
    /// derive it from the columnar storage mode.
    pub fn effective_write_profile(&self) -> &str {
        if !self.write_profile.is_empty() {
            return &self.write_profile;
        }
        write_profile_for_settings(&self.settings)
    }

    pub fn is_active(&self) -> bool {
        self.state == CatalogState::Active
    }

    /// Bumps and returns the new catalog version.
    pub fn next_version(&mut self) -> u64 {
        self.version = self.version.saturating_add(1).max(1);
        self.version
    }

    /// Shard count used by the oldest (pre-reshard) modulo routing.
    pub fn base_shard_count(&self) -> usize {
        self.routing_steps
            .first()
            .map(|step| step.shard_count.saturating_sub(1))
            .unwrap_or(self.shards.len())
            .max(1)
    }

    /// Hash routing for this catalog. `steps` may include a prospective step
    /// during migration; pass an empty slice to ignore them.
    pub fn route_hash_with(&self, id: &str, steps: &[RoutingStep]) -> usize {
        let hash = stable_hash(id);
        for step in steps.iter().rev() {
            if step.shard_count == 0 || step.shard >= step.shard_count {
                continue;
            }
            if hash % step.shard_count as u64 == step.shard as u64 {
                return step.shard;
            }
        }
        (hash % self.base_shard_count() as u64) as usize
    }

    /// Current hash routing.
    pub fn route_hash(&self, id: &str) -> usize {
        self.route_hash_with(id, &self.routing_steps)
    }

    /// Returns `catalog_busy` while a reshard journal is present.
    pub fn ensure_writable_topology(&self) -> Result<()> {
        if let Some(migration) = &self.migration {
            return Err(Error::CatalogBusy {
                name: self.name.clone(),
                catalog_version: self.version,
                state: migration.phase_label().to_string(),
            });
        }
        if self.state != CatalogState::Active {
            return Err(Error::CatalogBusy {
                name: self.name.clone(),
                catalog_version: self.version,
                state: self.state.as_str().to_string(),
            });
        }
        Ok(())
    }

    /// Absolute shard directory, resolving relative paths against the
    /// database root (the directory that owns `catalog.json`).
    pub fn shard_path(&self, root: &Path, shard: &ShardEntry) -> PathBuf {
        let path = Path::new(&shard.path);
        if path.is_absolute() {
            path.to_path_buf()
        } else {
            root.join(path)
        }
    }

    pub fn relative_paths(&self) -> bool {
        self.shards
            .iter()
            .all(|shard| !Path::new(&shard.path).is_absolute())
    }

    /// Converts absolute shard paths that live below `root` to relative paths.
    /// Older `attach_existing` calls could persist absolute paths, which made a
    /// copied database keep writing to the original shard directories.
    pub fn normalize_paths(&mut self, root: &Path) -> bool {
        let canonical_root = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
        let mut changed = false;
        for shard in &mut self.shards {
            let path = Path::new(&shard.path);
            if !path.is_absolute() {
                continue;
            }
            let canonical = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
            let Ok(relative) = canonical.strip_prefix(&canonical_root) else {
                continue;
            };
            shard.path = relative.to_string_lossy().into_owned();
            changed = true;
        }
        changed
    }

    /// Cheap presence probe: the shard directory must contain `data.mdb`.
    pub fn shard_present(&self, root: &Path, shard: &ShardEntry) -> bool {
        self.shard_path(root, shard).join("data.mdb").exists()
    }

    /// Metadata-only health snapshot (no shard environment is opened).
    pub fn health(&self, root: &Path) -> ShardHealth {
        let mut present = 0usize;
        let mut missing = 0usize;
        let mut failed = 0usize;
        for shard in &self.shards {
            if shard.state == ShardState::Failed {
                failed += 1;
                continue;
            }
            if self.shard_present(root, shard) {
                present += 1;
            } else {
                missing += 1;
            }
        }
        let repair_required = self.repair_required || missing > 0 || failed > 0;
        let state = match self.state {
            CatalogState::Building => ShardHealthState::Building,
            CatalogState::Dropping => ShardHealthState::Dropping,
            CatalogState::Failed => ShardHealthState::Failed,
            CatalogState::Active if missing > 0 || failed > 0 || self.repair_required => {
                ShardHealthState::Degraded
            }
            CatalogState::Active => ShardHealthState::Ok,
        };
        ShardHealth {
            state,
            shards_total: self.shards.len(),
            shards_open: present,
            shards_missing: missing,
            shards_failed: failed,
            active_catalog_version: self.version,
            repair_required,
        }
    }

    /// Fails when a recorded shard is missing or marked failed. Intended for
    /// startup reconciliation and `attach_existing`; it never opens the shard.
    pub fn validate(&self, root: &Path) -> Result<()> {
        let missing: Vec<String> = self
            .shards
            .iter()
            .filter(|shard| shard.state != ShardState::Failed)
            .filter(|shard| !self.shard_present(root, shard))
            .map(|shard| shard.id.to_string())
            .collect();
        if !missing.is_empty() {
            let noun = if missing.len() == 1 {
                "shard"
            } else {
                "shards"
            };
            return Err(Error::Query(format!(
                "sharded collection `{}` is missing {noun} {} (catalog version {})",
                self.name,
                missing.join(", "),
                self.version
            )));
        }
        let failed: Vec<String> = self
            .shards
            .iter()
            .filter(|shard| shard.state == ShardState::Failed)
            .map(|shard| shard.id.to_string())
            .collect();
        if !failed.is_empty() {
            let noun = if failed.len() == 1 { "shard" } else { "shards" };
            return Err(Error::Query(format!(
                "sharded collection `{}` has failed {noun} {} (catalog version {})",
                self.name,
                failed.join(", "),
                self.version
            )));
        }
        if let Some(last) = self.routing_steps.last() {
            if last.shard_count != self.shards.len() || last.shard + 1 != self.shards.len() {
                return Err(Error::Query(format!(
                    "sharded collection `{}` has an inconsistent routing topology: {} shards but last routing step targets {} of {} (catalog version {})",
                    self.name,
                    self.shards.len(),
                    last.shard,
                    last.shard_count,
                    self.version
                )));
            }
        }
        Ok(())
    }

    /// Compares the recorded shard set with the `shard-*` directories on disk.
    /// Metadata only: no shard environment is opened and nothing is deleted.
    pub fn layout(&self, root: &Path) -> ShardLayoutReport {
        let collection_root = root.join(&self.name);
        let mut missing = Vec::new();
        let mut failed = Vec::new();
        let mut present = 0usize;
        let mut referenced = BTreeMap::<PathBuf, usize>::new();
        for shard in &self.shards {
            let path = self.shard_path(root, shard);
            let key = std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
            referenced.insert(key, shard.id);
            if shard.state == ShardState::Failed {
                failed.push(shard.id);
            } else if self.shard_present(root, shard) {
                present += 1;
            } else {
                missing.push(shard.id);
            }
        }
        let mut extra = Vec::new();
        if let Ok(entries) = std::fs::read_dir(&collection_root) {
            for entry in entries.flatten() {
                let name = entry.file_name();
                let name = name.to_string_lossy();
                if !name.starts_with(SHARD_DIR_PREFIX) {
                    continue;
                }
                if !entry.file_type().is_ok_and(|ty| ty.is_dir()) {
                    continue;
                }
                let path = entry.path();
                let key = std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
                if !referenced.contains_key(&key) {
                    extra.push(name.into_owned());
                }
            }
        }
        extra.sort();
        ShardLayoutReport {
            name: self.name.clone(),
            catalog_version: self.version,
            shards_recorded: self.shards.len(),
            shards_present: present,
            missing_shards: missing,
            failed_shards: failed,
            extra_shards: extra,
        }
    }

    /// Metadata-only description; never opens a shard environment.
    pub fn info(&self, root: &Path) -> CatalogInfo {
        CatalogInfo {
            name: self.name.clone(),
            profile: self.profile.clone(),
            sharded: true,
            catalog_version: self.version,
            schema: self.schema,
            routing_epoch: self.routing_epoch,
            state: self.state,
            shard_key: self.key,
            shard_count: self.shard_count(),
            map_size: self.map_size,
            settings: self.settings.clone(),
            ttl_seconds: self.ttl_seconds,
            ttl_field: self.ttl_field.clone(),
            ttl_purge_history: self.ttl_purge_history,
            write_profile: self.effective_write_profile().to_string(),
            timeseries: self.timeseries.clone(),
            relative_paths: self.relative_paths(),
            repair_required: self.repair_required,
            shards: self.shards.clone(),
            health: self.health(root),
        }
    }

    /// Relative path for a shard directory below the database root.
    pub fn relative_shard_path(root: &Path, path: &Path) -> String {
        let canonical_root = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
        let canonical_path = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        canonical_path
            .strip_prefix(&canonical_root)
            .unwrap_or(&canonical_path)
            .to_string_lossy()
            .into_owned()
    }
}

/// Exclusive advisory lock preventing two processes from writing one logical
/// catalog/shard set at the same time.
pub struct CatalogLock {
    file: File,
}

impl CatalogLock {
    fn acquire(root: &Path) -> Result<Self> {
        std::fs::create_dir_all(root)?;
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(root.join(CATALOG_LOCK))?;
        file.try_lock_exclusive().map_err(|error| {
            Error::Query(format!(
                "catalog `{}` is locked by another writer: {error}",
                root.display()
            ))
        })?;
        Ok(Self { file })
    }
}

impl Drop for CatalogLock {
    fn drop(&mut self) {
        let _ = self.file.unlock();
    }
}

/// Count of calls to the pre-T1c per-shard index listing.
///
/// This is deliberately available in normal builds so tests in the daemon can
/// prove its user-facing `index_status` handler never takes that path.
pub static INDEX_STATUS_FALLBACK_CALLS: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);

/// Documents buffered by the measured full-input sharded aggregation fallback.
/// Tests reset and read this to prove that streaming stages never materialize
/// the whole logical collection.
pub static SHARDED_AGG_MATERIALIZED_DOCS: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);

/// Number of pipelines that could not use a bounded streaming plan and fell
/// back to `aggregate_global`.
pub static SHARDED_AGG_GLOBAL_FALLBACKS: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);

/// Documents pulled through a bounded sharded streaming cursor.
pub static SHARDED_AGG_STREAMED_DOCS: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);

/// A logical collection backed by independent columnar shards.
pub struct ShardedCollection {
    /// Directory that owns the logical collection (the database root). Shard
    /// paths in the catalog are relative to it.
    database_root: PathBuf,
    root: PathBuf,
    catalog: ShardCatalog,
    /// Long-lived collection handles. They borrow the `Store` values in
    /// `stores`, whose Vec allocation never changes after construction, so
    /// moving the `ShardedCollection` does not invalidate them.
    collections: Vec<crate::Collection<'static>>,
    stores: Vec<Store>,
    /// Optional per-shard replication capture.  When present, every document
    /// write appends its change to the same shard LMDB transaction.
    replication: Option<ShardReplicationConfig>,
    /// Per-shard request counters shared by every handle opened for this
    /// logical collection inside this process.
    metrics: Arc<ShardMetrics>,
    _lock: Option<CatalogLock>,
}

/// Daemon-provided writer identity for per-shard replication capture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShardReplicationConfig {
    pub origin: String,
    pub epoch: u64,
}

impl std::fmt::Debug for ShardedCollection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ShardedCollection")
            .field("root", &self.root)
            .field("name", &self.catalog.name)
            .field("version", &self.catalog.version)
            .field("shards", &self.stores.len())
            .finish()
    }
}

/// Result of opening a logical collection through the recovery path.
#[derive(Debug, Clone, Serialize)]
pub struct RecoveryReport {
    pub name: String,
    pub catalog_version: u64,
    pub shards: usize,
    pub state: CatalogState,
    pub repaired: bool,
    pub health: ShardHealth,
}

/// Shard-local metadata, used to prove that every shard converged to the
/// catalog after a metadata change.
#[derive(Debug, Clone, Serialize)]
pub struct ShardMetadata {
    pub id: usize,
    /// Adaptive write profile selected for the logical collection. Shards do
    /// not carry an independent profile; this value is read from the catalog.
    pub write_profile: String,
    pub ttl_seconds: Option<u64>,
    pub ttl_after: Option<(String, u64)>,
    pub ttl_purge_history: bool,
    pub history_max_versions: usize,
    pub columnar: Option<ColumnarSettings>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ShardedStats {
    pub shards: usize,
    pub rows: u64,
    pub buckets: u64,
    pub data_bytes: u64,
    pub id_bytes: u64,
    pub open_bytes: u64,
    pub sealed_bytes: u64,
}

/// One shard's contribution to a TTL sweep.
#[derive(Debug, Clone, Serialize)]
pub struct TtlSweepShard {
    pub id: usize,
    pub due: usize,
    pub expired: usize,
}

/// Result of one per-shard TTL sweep pass.
#[derive(Debug, Clone, Default, Serialize)]
pub struct TtlSweepReport {
    pub due: usize,
    pub expired: usize,
    pub shards: Vec<TtlSweepShard>,
}

/// Process-local, per-shard request counters for one logical collection.
///
/// Counters are keyed by the physical shard id, never by a process-global
/// operation name, so two logical collections cannot collide in a dashboard.
/// The map is intentionally small (one entry per shard plus an overflow guard)
/// and is reset when the daemon restarts, matching the rest of `/metrics`.
#[derive(Debug, Default)]
pub struct ShardMetrics {
    slow_threshold_ms: u64,
    counters: Mutex<BTreeMap<usize, ShardMetricCounters>>,
}

#[derive(Debug, Clone, Default)]
struct ShardMetricCounters {
    requests: u64,
    errors: u64,
    slow: u64,
    duration_ns: u64,
    last_ns: u64,
}

impl ShardMetrics {
    pub fn new(slow_threshold_ms: u64) -> Self {
        Self {
            slow_threshold_ms,
            counters: Mutex::new(BTreeMap::new()),
        }
    }

    fn record(&self, shard: usize, elapsed: std::time::Duration, ok: bool) {
        let mut counters = self
            .counters
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let entry = counters.entry(shard).or_default();
        let ns = elapsed.as_nanos().min(u64::MAX as u128) as u64;
        entry.requests = entry.requests.saturating_add(1);
        entry.duration_ns = entry.duration_ns.saturating_add(ns);
        entry.last_ns = ns;
        if !ok {
            entry.errors = entry.errors.saturating_add(1);
        }
        if ns >= self.slow_threshold_ms.saturating_mul(1_000_000) {
            entry.slow = entry.slow.saturating_add(1);
        }
    }

    /// Stable per-shard view for `/metrics` and `explain`.
    pub fn snapshot(&self, shards: usize) -> Value {
        let counters = self
            .counters
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let series: Vec<Value> = (0..shards)
            .map(|shard| {
                let entry = counters.get(&shard).cloned().unwrap_or_default();
                json!({
                    "shard": shard,
                    "requests_total": entry.requests,
                    "errors_total": entry.errors,
                    "slow_queries_total": entry.slow,
                    "duration_ns_total": entry.duration_ns,
                    "last_duration_ns": entry.last_ns,
                })
            })
            .collect();
        json!({
            "slow_threshold_ms": self.slow_threshold_ms,
            "shards": series,
        })
    }
}

/// One physical shard's storage and index metadata.
///
/// This is a metadata-only view: it reads cached columnar statistics and the
/// catalog's recorded index lists, never document data.
#[derive(Debug, Clone, Serialize)]
pub struct ShardObservation {
    pub shard: usize,
    pub rows: u64,
    pub buckets: u64,
    pub data_bytes: u64,
    pub id_bytes: u64,
    pub open_bytes: u64,
    pub sealed_bytes: u64,
    pub indexes: Vec<String>,
}

fn shard_slow_threshold_ms() -> u64 {
    std::env::var("NONODB_SHARD_SLOW_MS")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(100)
}

fn persistent_collections(stores: &[Store], name: &str) -> Result<Vec<crate::Collection<'static>>> {
    stores
        .iter()
        .map(|store| {
            let collection = store.collection(name)?;
            // SAFETY: the collection borrows `store`, which lives in the
            // owning `ShardedCollection`'s `stores` Vec. Its allocation is
            // fixed after construction and `collections` is dropped first.
            Ok(unsafe {
                std::mem::transmute::<crate::Collection<'_>, crate::Collection<'static>>(collection)
            })
        })
        .collect()
}

/// Collection-aware host used by global sharded aggregation stages.
struct ShardedAggregateHost<'a> {
    collection: &'a ShardedCollection,
}

impl ShardedAggregateHost<'_> {
    fn foreign(&self, name: &str) -> Result<Option<ShardedCollection>> {
        if name == self.collection.catalog.name {
            return Ok(None);
        }
        let exists = self
            .collection
            .database_root
            .join(name)
            .join(CATALOG_FILE)
            .exists();
        if !exists {
            return Ok(None);
        }
        ShardedCollection::open_shared(&self.collection.database_root, name).map(Some)
    }

    fn foreign_docs(&self, name: &str, query: &crate::collection::FindQuery) -> Result<Vec<Value>> {
        let owned;
        let collection = match self.foreign(name)? {
            Some(collection) => {
                owned = collection;
                &owned
            }
            None if name == self.collection.catalog.name => self.collection,
            None => return Ok(Vec::new()),
        };
        let mut rows = Vec::new();
        for shard in 0..collection.shard_count() {
            rows.extend(collection.collection(shard)?.find(query)?);
            crate::memory::check_estimate(
                "sharded_lookup_foreign",
                (rows.len() as u64).saturating_mul(4096),
            )?;
        }
        rows.sort_by(|left, right| compare_id_values(left.get("_id"), right.get("_id")));
        if let Some(limit) = query.limit {
            rows.truncate(limit);
        }
        Ok(rows)
    }
}

impl crate::aggregate::AggregateHost for ShardedAggregateHost<'_> {
    fn lookup(
        &self,
        docs: Vec<Value>,
        spec: &Value,
        _vars: &BTreeMap<String, Value>,
    ) -> Result<Vec<Value>> {
        let spec = spec
            .as_object()
            .ok_or_else(|| crate::Error::Query("$lookup requires an object".into()))?;
        if spec.contains_key("pipeline") || spec.contains_key("let") {
            return Err(crate::Error::Query(
                "$lookup pipeline/let is not supported on sharded collections".into(),
            ));
        }
        let from = spec
            .get("from")
            .and_then(Value::as_str)
            .ok_or_else(|| crate::Error::Query("$lookup requires `from`".into()))?;
        let local = spec
            .get("localField")
            .and_then(Value::as_str)
            .ok_or_else(|| crate::Error::Query("$lookup requires `localField`".into()))?;
        let foreign_field = spec
            .get("foreignField")
            .and_then(Value::as_str)
            .ok_or_else(|| crate::Error::Query("$lookup requires `foreignField`".into()))?;
        let as_field = spec
            .get("as")
            .and_then(Value::as_str)
            .ok_or_else(|| crate::Error::Query("$lookup requires `as`".into()))?;
        let max_docs = crate::aggregate::max_docs();
        let mut local_keys: Vec<Vec<String>> = Vec::with_capacity(docs.len());
        let mut all_keys = std::collections::BTreeMap::<String, Value>::new();
        for doc in &docs {
            let mut values = Vec::new();
            for value in crate::query::path::get_values(doc, local) {
                match value {
                    Value::Array(items) => values.extend(items.iter().cloned()),
                    value => values.push(value.clone()),
                }
            }
            if values.is_empty() {
                values.push(Value::Null);
            }
            let mut keys = Vec::new();
            for value in values {
                let key = serde_json::to_string(&value)?;
                all_keys.entry(key.clone()).or_insert(value);
                keys.push(key);
            }
            local_keys.push(keys);
        }
        let foreign_filter = if all_keys.len() == 1 && all_keys.contains_key("null") {
            Value::Object(Map::from_iter([(foreign_field.to_string(), Value::Null)]))
        } else {
            Value::Object(Map::from_iter([(
                foreign_field.to_string(),
                Value::Object(Map::from_iter([(
                    "$in".to_string(),
                    Value::Array(all_keys.values().cloned().collect()),
                )])),
            )]))
        };
        let foreign_docs = self.foreign_docs(
            from,
            &crate::collection::FindQuery {
                filter: foreign_filter,
                sort: vec![("_id".to_string(), 1)],
                limit: None,
                ..Default::default()
            },
        )?;
        let mut by_key: std::collections::BTreeMap<String, Vec<Value>> =
            std::collections::BTreeMap::new();
        for doc in foreign_docs {
            let mut values = Vec::new();
            for value in crate::query::path::get_values(&doc, foreign_field) {
                match value {
                    Value::Array(items) => values.extend(items.iter().cloned()),
                    value => values.push(value.clone()),
                }
            }
            if values.is_empty() {
                values.push(Value::Null);
            }
            for value in values {
                let key = serde_json::to_string(&value)?;
                by_key.entry(key).or_default().push(doc.clone());
            }
        }
        let mut out = Vec::with_capacity(docs.len());
        for (mut doc, keys) in docs.into_iter().zip(local_keys) {
            let mut seen = std::collections::BTreeMap::<String, Value>::new();
            for key in keys {
                if let Some(matches) = by_key.get(&key) {
                    for candidate in matches {
                        let id = crate::collection::graph_identity(candidate);
                        seen.entry(id).or_insert_with(|| candidate.clone());
                    }
                }
            }
            if seen.len() > max_docs {
                return Err(crate::Error::Query(format!(
                    "$lookup result exceeds {max_docs} documents"
                )));
            }
            let matched: Vec<Value> = seen.into_values().collect();
            crate::query::path::set(&mut doc, as_field, Value::Array(matched))?;
            out.push(doc);
        }
        Ok(out)
    }

    fn union_with(&self, spec: &Value, _vars: &BTreeMap<String, Value>) -> Result<Vec<Value>> {
        let (from, pipeline) = match spec {
            Value::String(from) => (from.as_str(), None),
            Value::Object(object) => (
                object
                    .get("coll")
                    .and_then(Value::as_str)
                    .ok_or_else(|| crate::Error::Query("$unionWith requires `coll`".into()))?,
                object.get("pipeline").and_then(Value::as_array),
            ),
            _ => {
                return Err(crate::Error::Query(
                    "$unionWith requires a collection name or object".into(),
                ))
            }
        };
        let max_docs = crate::aggregate::max_docs();
        let docs = match self.foreign(from)? {
            Some(collection) => match pipeline {
                Some(pipeline) => collection.aggregate(pipeline)?,
                None => self.foreign_docs(from, &crate::collection::FindQuery::default())?,
            },
            None if from == self.collection.catalog.name => match pipeline {
                Some(pipeline) => self.collection.aggregate(pipeline)?,
                None => self.foreign_docs(from, &crate::collection::FindQuery::default())?,
            },
            None => Vec::new(),
        };
        if docs.len() > max_docs {
            return Err(crate::Error::Query(format!(
                "$unionWith collection `{from}` exceeds {max_docs} documents"
            )));
        }
        Ok(docs)
    }

    fn graph_lookup(
        &self,
        docs: Vec<Value>,
        spec: &Value,
        vars: &BTreeMap<String, Value>,
    ) -> Result<Vec<Value>> {
        let spec = spec
            .as_object()
            .ok_or_else(|| crate::Error::Query("$graphLookup requires an object".into()))?;
        let from = spec
            .get("from")
            .and_then(Value::as_str)
            .ok_or_else(|| crate::Error::Query("$graphLookup requires `from`".into()))?;
        let start_with = spec
            .get("startWith")
            .ok_or_else(|| crate::Error::Query("$graphLookup requires `startWith`".into()))?;
        let connect_from = spec
            .get("connectFromField")
            .and_then(Value::as_str)
            .ok_or_else(|| {
                crate::Error::Query("$graphLookup requires `connectFromField`".into())
            })?;
        let connect_to = spec
            .get("connectToField")
            .and_then(Value::as_str)
            .ok_or_else(|| crate::Error::Query("$graphLookup requires `connectToField`".into()))?;
        let as_field = spec
            .get("as")
            .and_then(Value::as_str)
            .ok_or_else(|| crate::Error::Query("$graphLookup requires `as`".into()))?;
        let max_depth = spec
            .get("maxDepth")
            .map(|value| {
                value
                    .as_u64()
                    .and_then(|value| usize::try_from(value).ok())
                    .ok_or_else(|| {
                        crate::Error::Query(
                            "$graphLookup `maxDepth` must be a non-negative integer".into(),
                        )
                    })
            })
            .transpose()?;
        let depth_field = spec
            .get("depthField")
            .map(|value| {
                value
                    .as_str()
                    .filter(|value| !value.is_empty())
                    .map(str::to_string)
                    .ok_or_else(|| {
                        crate::Error::Query(
                            "$graphLookup `depthField` must be a non-empty string".into(),
                        )
                    })
            })
            .transpose()?;
        let restrict = spec
            .get("restrictSearchWithMatch")
            .map(|value| {
                value.as_object().cloned().ok_or_else(|| {
                    crate::Error::Query(
                        "$graphLookup `restrictSearchWithMatch` must be an object".into(),
                    )
                })
            })
            .transpose()?;
        let max_docs = crate::aggregate::max_docs();
        let mut out = Vec::with_capacity(docs.len());
        for mut doc in docs {
            let start = crate::aggregate::eval_expr_vars(&doc, start_with, vars)?;
            let mut values = Vec::new();
            let mut value_keys = std::collections::HashSet::new();
            crate::collection::graph_push_value(&start, &mut values, &mut value_keys);
            let mut results = Vec::new();
            let mut seen = std::collections::HashSet::new();
            let mut depth = 0usize;
            loop {
                if values.is_empty() {
                    break;
                }
                let base = Value::Object(Map::from_iter([(
                    connect_to.to_string(),
                    Value::Object(Map::from_iter([("$in".to_string(), Value::Array(values))])),
                )]));
                let filter = match &restrict {
                    Some(restrict) => Value::Object(Map::from_iter([(
                        "$and".to_string(),
                        Value::Array(vec![base, Value::Object(restrict.clone())]),
                    )])),
                    None => base,
                };
                let matched = self.foreign_docs(
                    from,
                    &crate::collection::FindQuery {
                        filter,
                        sort: vec![("_id".to_string(), 1)],
                        limit: None,
                        ..Default::default()
                    },
                )?;
                let mut next_values = Vec::new();
                let mut next_keys = std::collections::HashSet::new();
                for mut candidate in matched {
                    let key = crate::collection::graph_identity(&candidate);
                    if !seen.insert(key) {
                        continue;
                    }
                    let next = crate::collection::graph_collect_field(&candidate, connect_from);
                    if let Some(depth_field) = &depth_field {
                        crate::query::path::set(
                            &mut candidate,
                            depth_field,
                            Value::from(depth as u64),
                        )?;
                    }
                    results.push(candidate);
                    if results.len() > max_docs {
                        return Err(crate::Error::Query(format!(
                            "$graphLookup result exceeds {max_docs} documents"
                        )));
                    }
                    for value in next {
                        crate::collection::graph_push_value(
                            &value,
                            &mut next_values,
                            &mut next_keys,
                        );
                    }
                }
                if max_depth.is_some_and(|max_depth| depth >= max_depth) {
                    break;
                }
                values = next_values;
                depth = depth.saturating_add(1);
            }
            crate::query::path::set(&mut doc, as_field, Value::Array(results))?;
            out.push(doc);
        }
        Ok(out)
    }
}

fn merge_retain_report(
    total: &mut crate::timeseries::RetainReport,
    part: crate::timeseries::RetainReport,
) {
    total.dropped_buckets = total.dropped_buckets.saturating_add(part.dropped_buckets);
    total.tombstoned_buckets = total
        .tombstoned_buckets
        .saturating_add(part.tombstoned_buckets);
    total.dropped_rows = total.dropped_rows.saturating_add(part.dropped_rows);
    total.remaining_rows = total.remaining_rows.saturating_add(part.remaining_rows);
    total.reaped.extend(part.reaped);
}

impl ShardedCollection {
    /// Sets the per-shard replication capture identity.
    pub fn set_replication_context(&mut self, origin: impl Into<String>, epoch: u64) {
        self.replication = Some(ShardReplicationConfig {
            origin: origin.into(),
            epoch,
        });
    }

    pub fn replication_context(&self) -> Option<&ShardReplicationConfig> {
        self.replication.as_ref()
    }

    /// Consumes the collection and explicitly closes every shard environment.
    /// This is required before another process/options opens the same shard
    /// directories in the same process (heed keeps a process-wide env cache).
    pub fn close(mut self) {
        let collections = std::mem::take(&mut self.collections);
        drop(collections);
        let stores = std::mem::take(&mut self.stores);
        for store in stores {
            let env = store.env().clone();
            drop(store);
            env.prepare_for_closing().wait();
        }
    }

    fn append_changes(
        &self,
        store: &Store,
        wtxn: &mut crate::heed::RwTxn<'_>,
        changes: Vec<ReplicationChange>,
    ) -> Result<()> {
        let Some(config) = &self.replication else {
            return Ok(());
        };
        if changes.is_empty() {
            return Ok(());
        }
        let ops = (0..changes.len())
            .map(|change| ReplicationOp::Document { change })
            .collect();
        store.append_replication_txn_ops_with_epoch_in(
            wtxn,
            &config.origin,
            config.epoch,
            changes,
            ops,
        )?;
        Ok(())
    }

    fn document_after(
        &self,
        collection: &crate::Collection<'_>,
        wtxn: &crate::heed::RwTxn<'_>,
        id: &str,
    ) -> Result<Option<Value>> {
        collection.find_one_in(wtxn, &json!({"_id": id}), None)
    }

    /// Creates a new logical collection and its empty shards.
    pub fn create(root: impl AsRef<Path>, name: &str, options: ShardOptions) -> Result<Self> {
        if options.shards == 0 {
            return Err(Error::Query(
                "sharded collection needs at least one shard".into(),
            ));
        }
        let database_root = root.as_ref().to_path_buf();
        let root = database_root.join(name);
        if root.join(CATALOG_FILE).exists() {
            return Err(Error::Query(format!(
                "sharded collection `{name}` already exists"
            )));
        }
        std::fs::create_dir_all(&root)?;
        let lock = CatalogLock::acquire(&root)?;
        let mut shards = Vec::with_capacity(options.shards);
        let mut stores = Vec::with_capacity(options.shards);
        for id in 0..options.shards {
            let path = root.join(format!("{SHARD_DIR_PREFIX}{id:04}"));
            std::fs::create_dir_all(&path)?;
            let store = Store::open_with_map_size(&path, options.map_size)?;
            store.create_columnar_collection(SHARD_COLLECTION, &options.settings)?;
            store.ensure_columnar_count(SHARD_COLLECTION)?;
            shards.push(ShardEntry {
                id,
                path: ShardCatalog::relative_shard_path(&database_root, &path),
                rows: 0,
                state: ShardState::Active,
            });
            stores.push(store);
        }
        let write_profile = write_profile_for_settings(&options.settings).to_string();
        let catalog = ShardCatalog {
            schema: CATALOG_SCHEMA,
            version: 1,
            name: name.to_string(),
            collection: SHARD_COLLECTION.to_string(),
            profile: SHARDED_PROFILE.to_string(),
            settings: options.settings,
            map_size: options.map_size,
            key: options.key,
            routing_epoch: 1,
            routing_steps: Vec::new(),
            migration: None,
            last_reshard: None,
            state: CatalogState::Active,
            ttl_seconds: None,
            ttl_field: None,
            ttl_purge_history: false,
            write_profile: write_profile.clone(),
            timeseries: None,
            history_max_versions: None,
            indexes: Some(vec![Vec::new(); options.shards]),
            repair_required: false,
            replication_epoch: 0,
            shards,
            health: ShardHealth::default(),
        };
        write_catalog(&root, &catalog)?;
        let collections = persistent_collections(&stores, &catalog.collection)?;
        Ok(Self {
            database_root,
            root,
            catalog,
            collections,
            stores,
            replication: None,
            metrics: Arc::new(ShardMetrics::new(shard_slow_threshold_ms())),
            _lock: Some(lock),
        })
    }

    /// Attaches already-imported columnar shard directories to a new catalog.
    /// This is used by the Phase 0 benchmark, where each shard was imported
    /// independently and already contains its complete 10M slice.
    pub fn attach_existing(
        root: impl AsRef<Path>,
        name: &str,
        shard_paths: &[PathBuf],
        options: ShardOptions,
    ) -> Result<Self> {
        if shard_paths.is_empty() {
            return Err(Error::Query("attach requires at least one shard".into()));
        }
        let database_root = root.as_ref().to_path_buf();
        let root = database_root.join(name);
        if root.join(CATALOG_FILE).exists() {
            return Err(Error::Query(format!(
                "sharded collection `{name}` already exists"
            )));
        }
        std::fs::create_dir_all(&root)?;
        let lock = CatalogLock::acquire(&root)?;
        let mut shards = Vec::with_capacity(shard_paths.len());
        let mut stores = Vec::with_capacity(shard_paths.len());
        for (id, path) in shard_paths.iter().enumerate() {
            let store = Store::open_with_map_size(path, options.map_size)?;
            if store.columnar_settings(SHARD_COLLECTION)?.is_none() {
                return Err(Error::Query(format!(
                    "shard {} at {} is not columnar",
                    id,
                    path.display()
                )));
            }
            store.ensure_columnar_count(SHARD_COLLECTION)?;
            shards.push(ShardEntry {
                id,
                path: ShardCatalog::relative_shard_path(&database_root, path),
                rows: 0,
                state: ShardState::Active,
            });
            stores.push(store);
        }
        let write_profile = write_profile_for_settings(&options.settings).to_string();
        let catalog = ShardCatalog {
            schema: CATALOG_SCHEMA,
            version: 1,
            name: name.to_string(),
            collection: SHARD_COLLECTION.to_string(),
            profile: SHARDED_PROFILE.to_string(),
            settings: options.settings,
            map_size: options.map_size,
            key: options.key,
            routing_epoch: 1,
            routing_steps: Vec::new(),
            migration: None,
            last_reshard: None,
            state: CatalogState::Active,
            ttl_seconds: None,
            ttl_field: None,
            ttl_purge_history: false,
            write_profile: write_profile.clone(),
            timeseries: None,
            history_max_versions: None,
            indexes: Some(vec![Vec::new(); options.shards]),
            repair_required: false,
            replication_epoch: 0,
            shards,
            health: ShardHealth::default(),
        };
        write_catalog(&root, &catalog)?;
        let collections = persistent_collections(&stores, &catalog.collection)?;
        Ok(Self {
            database_root,
            root,
            catalog,
            collections,
            stores,
            replication: None,
            metrics: Arc::new(ShardMetrics::new(shard_slow_threshold_ms())),
            _lock: Some(lock),
        })
    }

    /// Creates a collection and enables per-shard replication capture.
    pub fn create_with_replication(
        root: impl AsRef<Path>,
        name: &str,
        options: ShardOptions,
        origin: impl Into<String>,
        epoch: u64,
    ) -> Result<Self> {
        let mut collection = Self::create(root, name, options)?;
        collection.set_replication_context(origin, epoch);
        Ok(collection)
    }

    /// Opens a collection and enables per-shard replication capture.
    pub fn open_with_replication(
        root: impl AsRef<Path>,
        name: &str,
        origin: impl Into<String>,
        epoch: u64,
    ) -> Result<Self> {
        let mut collection = Self::open(root, name)?;
        collection.set_replication_context(origin, epoch);
        Ok(collection)
    }

    /// Opens an existing logical collection.
    pub fn open(root: impl AsRef<Path>, name: &str) -> Result<Self> {
        let database_root = root.as_ref().to_path_buf();
        let root = database_root.join(name);
        let lock = CatalogLock::acquire(&root)?;
        let mut catalog = read_catalog(&root)?;
        if catalog.migration.is_some() {
            return Err(Error::CatalogBusy {
                name: catalog.name.clone(),
                catalog_version: catalog.version,
                state: catalog
                    .migration
                    .as_ref()
                    .map(|migration| migration.phase_label().to_string())
                    .unwrap_or_else(|| "migration".into()),
            });
        }
        if catalog.normalize_paths(&database_root) {
            catalog.next_version();
            publish_catalog(&root, &mut catalog)?;
        }
        if catalog.state == CatalogState::Building {
            // A completed staging publish left the marker behind: validate the
            // layout, flip to active and durably bump the version.
            catalog.validate(&database_root)?;
            catalog.state = CatalogState::Active;
            publish_catalog(&root, &mut catalog)?;
        }
        catalog.validate(&database_root)?;
        let mut stores = Vec::with_capacity(catalog.shards.len());
        for shard in &catalog.shards {
            let path = catalog.shard_path(&database_root, shard);
            let store = Store::open_with_map_size(&path, catalog.map_size)?;
            if store.columnar_settings(&catalog.collection)?.is_none() {
                return Err(Error::Query(format!(
                    "shard {} is not a columnar collection",
                    shard.id
                )));
            }
            store.ensure_columnar_count(&catalog.collection)?;
            stores.push(store);
        }
        Self::apply_metadata(&stores, &catalog)?;
        let collections = persistent_collections(&stores, &catalog.collection)?;
        let mut collection = Self {
            database_root,
            root,
            catalog,
            collections,
            stores,
            replication: None,
            metrics: Arc::new(ShardMetrics::new(shard_slow_threshold_ms())),
            _lock: Some(lock),
        };
        // Legacy catalogs predate the per-shard index field. Migrate once,
        // while writable, so later index_status calls stay catalog-only.
        if collection.catalog.indexes.is_none() {
            let indexes = collection.list_indexes_by_shard()?;
            let mut catalog = read_catalog(&collection.root)?;
            catalog.indexes = Some(indexes);
            publish_catalog(&collection.root, &mut catalog)?;
            collection.catalog = catalog;
        }
        Ok(collection)
    }

    /// Opens a logical collection for a query-side reader without taking the
    /// catalog lock, using the same writable LMDB environment flags as the
    /// daemon. LMDB keys its in-process environment cache by path and options;
    /// a READ_ONLY/NO_LOCK open would conflict with the daemon's writer open.
    pub fn open_shared(root: impl AsRef<Path>, name: &str) -> Result<Self> {
        let database_root = root.as_ref().to_path_buf();
        let root = database_root.join(name);
        let catalog = read_catalog(&root)?;
        catalog.ensure_writable_topology()?;
        catalog.validate(&database_root)?;
        let mut stores = Vec::with_capacity(catalog.shards.len());
        for shard in &catalog.shards {
            let path = catalog.shard_path(&database_root, shard);
            let store = Store::open_with_map_size(&path, catalog.map_size)?;
            if store.columnar_settings(&catalog.collection)?.is_none() {
                return Err(Error::Query(format!(
                    "shard {} is not a columnar collection",
                    shard.id
                )));
            }
            stores.push(store);
        }
        let collections = persistent_collections(&stores, &catalog.collection)?;
        Ok(Self {
            database_root,
            root,
            catalog,
            collections,
            stores,
            replication: None,
            metrics: Arc::new(ShardMetrics::new(shard_slow_threshold_ms())),
            _lock: None,
        })
    }

    /// Opens an existing logical collection without taking the catalog lock or
    /// performing any write-side repair/count reconciliation. Read queries only.
    pub fn open_read_only(root: impl AsRef<Path>, name: &str) -> Result<Self> {
        let database_root = root.as_ref().to_path_buf();
        let root = database_root.join(name);
        let catalog = read_catalog(&root)?;
        catalog.ensure_writable_topology()?;
        catalog.validate(&database_root)?;
        let mut stores = Vec::with_capacity(catalog.shards.len());
        for shard in &catalog.shards {
            let path = catalog.shard_path(&database_root, shard);
            let store = Store::open_read_only_no_lock(&path)?;
            if store.columnar_settings(&catalog.collection)?.is_none() {
                return Err(Error::Query(format!(
                    "shard {} is not a columnar collection",
                    shard.id
                )));
            }
            stores.push(store);
        }
        let collections = persistent_collections(&stores, &catalog.collection)?;
        Ok(Self {
            database_root,
            root,
            catalog,
            collections,
            stores,
            replication: None,
            metrics: Arc::new(ShardMetrics::new(shard_slow_threshold_ms())),
            _lock: None,
        })
    }

    /// Opens a collection and repairs recoverable catalog state.
    ///
    /// A catalog left in `building` by a completed staging publish is validated,
    /// switched to `active` and durably version-bumped. Stale atomic-write
    /// temporary files are removed. Missing or failed shards still fail closed:
    /// recovery never fabricates data.
    pub fn recover(root: impl AsRef<Path>, name: &str) -> Result<RecoveryReport> {
        let database_root = root.as_ref().to_path_buf();
        let collection_root = database_root.join(name);
        let before = read_catalog(&collection_root).ok();
        let resumed_reshard = before
            .as_ref()
            .is_some_and(|catalog| catalog.migration.is_some());
        if resumed_reshard {
            resume_reshard(&database_root, name)?;
        }
        let collection = Self::open(&database_root, name)?;
        let repaired = resumed_reshard
            || before
                .as_ref()
                .is_some_and(|catalog| catalog.state == CatalogState::Building);
        let temporal = collection_root.join(format!("{CATALOG_FILE}.tmp"));
        if temporal.exists() {
            let _ = std::fs::remove_file(&temporal);
        }
        Ok(RecoveryReport {
            name: collection.name().to_string(),
            catalog_version: collection.catalog_version(),
            shards: collection.shard_count(),
            state: collection.catalog.state,
            repaired,
            health: collection.health(),
        })
    }

    pub fn name(&self) -> &str {
        &self.catalog.name
    }

    /// The versioned catalog backing this logical collection.
    pub fn catalog(&self) -> &ShardCatalog {
        &self.catalog
    }

    /// Metadata-only description, safe to call without opening every shard.
    pub fn catalog_info(&self) -> CatalogInfo {
        self.catalog.info(&self.database_root)
    }

    /// Metadata-only health snapshot (no shard environment is opened).
    pub fn health(&self) -> ShardHealth {
        self.catalog.health(&self.database_root)
    }

    /// Fails when the catalog no longer matches the on-disk shard layout.
    pub fn validate(&self) -> Result<()> {
        self.catalog.validate(&self.database_root)
    }

    pub fn database_root(&self) -> &Path {
        &self.database_root
    }

    pub fn shard_count(&self) -> usize {
        self.catalog.shard_count()
    }

    pub fn catalog_version(&self) -> u64 {
        self.catalog.version
    }

    pub fn stats(&self) -> Result<ShardedStats> {
        let mut total = ShardedStats {
            shards: self.stores.len(),
            ..Default::default()
        };
        for store in &self.stores {
            let Some(stats) = store.columnar_stats(&self.catalog.collection)? else {
                continue;
            };
            total.rows = total.rows.saturating_add(stats.rows);
            total.buckets = total.buckets.saturating_add(stats.buckets);
            total.data_bytes = total.data_bytes.saturating_add(stats.data_bytes);
            total.id_bytes = total.id_bytes.saturating_add(stats.id_bytes);
            total.open_bytes = total.open_bytes.saturating_add(stats.open_bytes);
            total.sealed_bytes = total.sealed_bytes.saturating_add(stats.sealed_bytes);
        }
        Ok(total)
    }

    /// Metadata-only per-shard observation used by explain and collection
    /// metrics. It never opens a new environment or scans document data.
    pub fn observe(&self) -> Result<Vec<ShardObservation>> {
        let catalog_indexes = self.catalog.indexes.clone();
        let mut out = Vec::with_capacity(self.stores.len());
        for (shard, store) in self.stores.iter().enumerate() {
            let stats = store.columnar_stats(&self.catalog.collection)?;
            let indexes = catalog_indexes
                .as_ref()
                .and_then(|all| all.get(shard))
                .map(|list| list.iter().map(|(field, _)| field.clone()).collect())
                .unwrap_or_default();
            out.push(ShardObservation {
                shard,
                rows: stats.as_ref().map_or(0, |value| value.rows),
                buckets: stats.as_ref().map_or(0, |value| value.buckets),
                data_bytes: stats.as_ref().map_or(0, |value| value.data_bytes),
                id_bytes: stats.as_ref().map_or(0, |value| value.id_bytes),
                open_bytes: stats.as_ref().map_or(0, |value| value.open_bytes),
                sealed_bytes: stats.as_ref().map_or(0, |value| value.sealed_bytes),
                indexes,
            });
        }
        Ok(out)
    }

    /// Per-shard request/error/slow counters.
    pub fn metrics_snapshot(&self) -> Value {
        self.metrics.snapshot(self.stores.len())
    }

    /// Stable, typed sharding metadata block shared by `explain` and
    /// `collection_metrics`.
    pub fn observation(&self) -> Result<Value> {
        let health = self.health();
        Ok(json!({
            "routing": {
                "sharded": true,
                "collection": self.catalog.name,
                "shard_key": self.catalog.key,
                "shard_count": self.shard_count(),
                "catalog_version": self.catalog.version,
                "routing_epoch": self.catalog.routing_epoch,
                "state": self.catalog.state,
                "write_profile": self.catalog.effective_write_profile(),
                "health": health,
            },
            "shards": self.observe()?,
            "requests": self.metrics_snapshot(),
        }))
    }

    fn observe_shard<T>(&self, shard: usize, run: impl FnOnce() -> Result<T>) -> Result<T> {
        let started = Instant::now();
        let out = run();
        self.metrics.record(shard, started.elapsed(), out.is_ok());
        out
    }

    pub fn resize_map_size(&self, size: usize) -> Result<usize> {
        let mut old = 0usize;
        for store in &self.stores {
            let target = size.max(store.map_size());
            old = old.max(if target == store.map_size() {
                store.map_size()
            } else {
                store.resize_map_size(target)?
            });
        }
        Ok(old)
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Resolves the physical shard for a document `_id`.
    ///
    /// Deterministic for a fixed catalog version and shard count. `Suffix` is
    /// a test/import helper; when the suffix is missing or out of range it
    /// falls back to hash routing (legacy behaviour).
    pub fn route_shard(&self, id: &str) -> usize {
        let shards = self.catalog.shard_count().max(1) as u64;
        match self.catalog.key {
            ShardKey::Hash => self.catalog.route_hash(id),
            ShardKey::Suffix => id
                .rsplit_once("-s")
                .and_then(|(_, suffix)| suffix.parse::<usize>().ok())
                .filter(|shard| (*shard as u64) < shards)
                .unwrap_or_else(|| (stable_hash(id) % shards) as usize),
        }
    }

    pub fn shard_for(&self, id: &str) -> usize {
        self.route_shard(id)
    }

    pub fn collection(&self, shard: usize) -> Result<&crate::Collection<'static>> {
        Ok(&self.collections[shard])
    }

    pub fn insert_one(&self, mut doc: Value) -> Result<String> {
        let id = ensure_doc_id(&mut doc)?;
        let shard = self.shard_for(&id);
        self.observe_shard(shard, || {
            if self.replication.is_none() {
                return self.collection(shard)?.insert_one(doc);
            }
            let store = &self.stores[shard];
            let mut wtxn = store.write_txn()?;
            let collection = store.collection_in(&mut wtxn, &self.catalog.collection)?;
            let inserted = collection.insert_one_txn(&mut wtxn, doc)?;
            let after = self.document_after(&collection, &wtxn, &inserted)?;
            self.append_changes(
                store,
                &mut wtxn,
                vec![crate::shard_replication::document_change(
                    &self.catalog.collection,
                    "insert",
                    &inserted,
                    None,
                    after,
                )],
            )?;
            wtxn.commit()?;
            Ok(inserted)
        })
    }

    pub fn insert_many(&self, docs: &[Value]) -> Result<Vec<String>> {
        self.insert_many_with_request(docs, None)
    }

    /// Idempotent sharded insert. Reusing the same `request_id` with the same
    /// documents returns the recorded ids instead of inserting duplicates,
    /// even when the first response was lost after a shard committed.
    pub fn insert_many_idempotent(&self, docs: &[Value], request_id: &str) -> Result<Vec<String>> {
        self.insert_many_with_request(docs, Some(request_id))
    }

    /// Partitions one logical batch by shard and commits each shard in its own
    /// transaction. A partial commit is returned as a typed `PartialCommit`
    /// error with per-shard status, never as plain success. With a
    /// `request_id`, each shard records its committed ids in the same LMDB
    /// transaction as the documents, so a retry skips committed shards.
    pub fn insert_many_with_request(
        &self,
        docs: &[Value],
        request_id: Option<&str>,
    ) -> Result<Vec<String>> {
        if let Some(request_id) = request_id {
            validate_request_id(request_id)?;
        }
        // Reserve the encoded input size before cloning documents into
        // per-shard batches. This keeps a large batch from becoming an
        // unbounded allocation on a constrained host.
        let estimated = docs.iter().try_fold(64u64 * 1024, |total, doc| {
            let bytes = serde_json::to_vec(doc)?.len() as u64;
            Ok::<u64, Error>(total.saturating_add(bytes).saturating_add(256))
        })?;
        let _budget = crate::memory::global().reserve("sharded_insert_many", estimated)?;

        // Keep the original position next to each document so the returned ids
        // preserve the caller's order even though shards commit concurrently.
        let mut by_shard: BTreeMap<usize, Vec<(usize, Value)>> = BTreeMap::new();
        for (index, doc) in docs.iter().enumerate() {
            let mut doc = doc.clone();
            let id = match doc.get("_id") {
                Some(Value::String(id)) => id.clone(),
                Some(_) => return Err(Error::InvalidId),
                None => {
                    // A request-scoped retry must route an auto-generated id to
                    // the same shard. Without a request id keep today's UUID.
                    let id = match request_id {
                        Some(request_id) => deterministic_insert_id(request_id, index),
                        None => uuid::Uuid::new_v4().to_string(),
                    };
                    doc.as_object_mut()
                        .ok_or_else(|| Error::Query("document must be an object".into()))?
                        .insert("_id".into(), Value::String(id.clone()));
                    id
                }
            };
            by_shard
                .entry(self.shard_for(&id))
                .or_default()
                .push((index, doc));
        }

        let request_id = request_id.map(str::to_string);
        let mut outcomes: BTreeMap<usize, (Vec<usize>, Result<Vec<String>>)> = BTreeMap::new();
        std::thread::scope(|scope| {
            let mut handles = Vec::with_capacity(by_shard.len());
            for (shard, rows) in by_shard {
                let store = &self.stores[shard];
                let collection_name = &self.catalog.collection;
                let replication = self.replication.clone();
                let request_id = request_id.clone();
                let catalog_version = self.catalog.version;
                handles.push((
                    shard,
                    scope.spawn(move || {
                        let indexes: Vec<usize> = rows.iter().map(|(index, _)| *index).collect();
                        let docs: Vec<Value> = rows.into_iter().map(|(_, doc)| doc).collect();
                        let started = Instant::now();
                        let result = Self::insert_shard_batch(
                            store,
                            collection_name,
                            catalog_version,
                            shard,
                            &docs,
                            request_id.as_deref(),
                            replication.as_ref(),
                        );
                        (indexes, result, started.elapsed())
                    }),
                ));
            }
            for (shard, handle) in handles {
                let outcome = match handle.join() {
                    Ok((indexes, result, elapsed)) => {
                        self.metrics.record(shard, elapsed, result.is_ok());
                        (indexes, result)
                    }
                    Err(_) => {
                        self.metrics.record(shard, std::time::Duration::ZERO, false);
                        (
                            Vec::new(),
                            Err(Error::Query("shard writer panicked".into())),
                        )
                    }
                };
                outcomes.insert(shard, outcome);
            }
        });

        let mut ids_by_index: Vec<Option<String>> = vec![None; docs.len()];
        let mut committed_shards = Vec::new();
        let mut failed_shards = Vec::new();
        let mut first_error = None;
        for (shard, (indexes, result)) in outcomes {
            match result {
                Ok(ids) => {
                    committed_shards.push(shard as u32);
                    for (slot, id) in indexes.into_iter().zip(ids) {
                        if let Some(value) = ids_by_index.get_mut(slot) {
                            *value = Some(id);
                        }
                    }
                }
                Err(error) => {
                    let code = error.code().to_string();
                    let message = error.to_string();
                    if first_error.is_none() {
                        first_error = Some(error);
                    }
                    failed_shards.push(ShardFailure::new(shard as u32, code, message));
                }
            }
        }

        if !failed_shards.is_empty() {
            // Zero commits keep the original typed error (e.g. duplicate_key).
            if committed_shards.is_empty() {
                return Err(first_error.unwrap_or_else(|| {
                    Error::Query("shard write failed without a committed shard".into())
                }));
            }
            let retry_safe = request_id.is_some();
            return Err(Error::PartialCommit {
                operation: "insert_many".into(),
                catalog_version: self.catalog.version,
                committed_shards,
                failed_shards,
                retry_safe,
                retry_hint: if retry_safe {
                    "resend with the same request_id; committed shards are skipped".into()
                } else {
                    "retry with a request_id was not supplied; a blind retry can duplicate inserts"
                        .into()
                },
            });
        }

        ids_by_index
            .into_iter()
            .map(|id| id.ok_or_else(|| Error::Query("shard write returned no document id".into())))
            .collect()
    }

    #[allow(clippy::too_many_arguments)]
    fn insert_shard_batch(
        store: &Store,
        collection_name: &str,
        catalog_version: u64,
        shard: usize,
        rows: &[Value],
        request_id: Option<&str>,
        replication: Option<&ShardReplicationConfig>,
    ) -> Result<Vec<String>> {
        let mut wtxn = store.write_txn()?;
        let collection = store.collection_in(&mut wtxn, collection_name)?;
        let fingerprint = shard_batch_fingerprint(rows);
        let marker = if let Some(request_id) = request_id {
            let db = store
                .env()
                .create_database::<crate::heed::types::Bytes, crate::heed::types::Bytes>(
                    &mut wtxn,
                    Some(SHARD_OPS_DB),
                )?;
            let key = shard_op_key(collection_name, catalog_version, request_id, shard);
            if let Some(record) = read_shard_op(&db, &wtxn, &key)? {
                if record.fingerprint != fingerprint {
                    return Err(Error::Query(format!(
                        "request_id `{request_id}` was already used with different documents"
                    )));
                }
                return Ok(record.ids);
            }
            Some((db, key))
        } else {
            None
        };
        let ids = collection.insert_many_txn(&mut wtxn, rows)?;
        if let Some(config) = replication {
            let mut changes = Vec::with_capacity(ids.len());
            for id in &ids {
                let after = collection.find_one_in(&wtxn, &json!({"_id": id}), None)?;
                changes.push(crate::shard_replication::document_change(
                    collection_name,
                    "insert",
                    id,
                    None,
                    after,
                ));
            }
            if !changes.is_empty() {
                let ops = (0..changes.len())
                    .map(|change| ReplicationOp::Document { change })
                    .collect();
                store.append_replication_txn_ops_with_epoch_in(
                    &mut wtxn,
                    &config.origin,
                    config.epoch,
                    changes,
                    ops,
                )?;
            }
        }
        if shard_write_failpoint(shard) == Some(ShardWriteFailure::BeforeCommit) {
            // Dropping the transaction rolls back every row in this shard.
            return Err(Error::Query(format!(
                "injected write failure before commit on shard {shard} (test failpoint)"
            )));
        }
        if let Some((db, key)) = marker {
            let record = ShardOpRecord {
                schema: SHARD_OP_SCHEMA,
                fingerprint,
                ids: ids.clone(),
                created_ms: now_ms(),
            };
            let encoded = serde_json::to_vec(&record)?;
            db.put(&mut wtxn, &key, &encoded)?;
        }
        wtxn.commit()?;
        if shard_write_failpoint(shard) == Some(ShardWriteFailure::AfterCommit) {
            // Data and idempotency marker are durable, but the caller sees a
            // failure. A retry with the same request_id returns the recorded
            // ids without inserting again.
            return Err(Error::Query(format!(
                "injected write failure after commit on shard {shard} (test failpoint)"
            )));
        }
        Ok(ids)
    }

    pub fn find_by_key(&self, id: &str) -> Result<Option<Value>> {
        let shard = self.shard_for(id);
        self.observe_shard(shard, || self.collection(shard)?.find_by_key(id))
    }

    /// Ordered point lookup by `_id` or a unique index.
    ///
    /// `_id` keys route to exactly one shard. Other keys are looked up on every
    /// shard and the first non-null result is kept; local unique indexes cannot
    /// prove global uniqueness, so callers see deterministic first-shard wins
    /// rather than a silently duplicated cross-shard answer.
    /// Routing plan for the point `lookup` / `explain_lookup` surface.
    /// This is intentionally the same condition used by `lookup_fields_report`:
    /// only an `_id` lookup with string keys can be routed to one shard.
    pub fn lookup_plan(&self, by: &[String], values: &[Value]) -> Result<Value> {
        if by.is_empty() || by.iter().any(String::is_empty) {
            return Err(Error::Query("lookup field must not be empty".into()));
        }
        let id_route = by.len() == 1
            && by[0] == "_id"
            && !values.is_empty()
            && values.iter().all(Value::is_string);
        let targeted_shards: Vec<usize> = if id_route {
            values
                .iter()
                .filter_map(Value::as_str)
                .map(|id| self.shard_for(id))
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .collect()
        } else {
            Vec::new()
        };
        let targeted = id_route;
        let rows = self.stats().map(|stats| stats.rows).unwrap_or(0);
        Ok(json!({
            "sharded": true,
            "kind": "lookup",
            "plan": if targeted { "targeted" } else { "scatter" },
            "shards": self.shard_count(),
            "targeted_shards": targeted_shards,
            "shard_key": self.catalog().key,
            "stages": ["$lookup"],
            "pushdown": [{
                "field": by,
                "values": values.len(),
                "shard_key_route": targeted,
            }],
            "merge": if targeted { "single-shard" } else { "scatter-gather" },
            "estimates": {
                "documents": if targeted { values.len() as u64 } else { rows },
                "basis": if targeted { "requested_ids" } else { "collection_rows_upper_bound" },
            },
            "limits": {
                "max_lookup_values": MAX_LOOKUP_VALUES,
                "max_docs": crate::aggregate::max_docs(),
            }
        }))
    }

    pub fn lookup_fields_report(
        &self,
        by: &[String],
        values: &[Value],
        projection: Option<&Value>,
    ) -> Result<(Vec<Option<Value>>, LookupStats)> {
        if by.is_empty() || by.iter().any(String::is_empty) {
            return Err(Error::Query("lookup field must not be empty".into()));
        }
        if values.len() > MAX_LOOKUP_VALUES {
            return Err(Error::Query(format!(
                "lookup accepts at most {MAX_LOOKUP_VALUES} values"
            )));
        }
        let unique_keys = if values.len() == 1 {
            1
        } else {
            unique_lookup_keys(values)
        };
        let mut stats = LookupStats {
            requested_keys: values.len(),
            unique_keys,
            ..LookupStats::default()
        };
        if values.is_empty() {
            return Ok((Vec::new(), stats));
        }
        // Single-key point reads are the hot path. Skip the per-shard bucket
        // allocation entirely: one key routes to exactly one shard.
        if values.len() == 1 && by.len() == 1 && by[0] == "_id" {
            if let Some(id) = values[0].as_str() {
                let shard = self.shard_for(id);
                let (rows, shard_stats) = self.observe_shard(shard, || {
                    self.collection(shard)?
                        .lookup_fields_report(by, values, projection)
                })?;
                stats.selected_index = "_id_".into();
                stats.index_fields = by.to_vec();
                stats.primary = true;
                stats.covering = shard_stats.covering;
                stats.index_include = shard_stats.index_include;
                stats.index_entries_read = shard_stats.index_entries_read;
                stats.documents_read = shard_stats.documents_read;
                stats.bytes_read = shard_stats.bytes_read;
                // The shard report already measured returned document bytes and
                // enforced the same 64 MiB limit; do not serialize twice on the
                // single-key hot path.
                stats.found = rows.iter().filter(|row| row.is_some()).count();
                stats.missing = rows.len().saturating_sub(stats.found);
                stats.result_bytes = shard_stats.result_bytes;
                return Ok((rows, stats));
            }
        }

        let mut out = vec![None; values.len()];
        if by.len() == 1 && by[0] == "_id" && values.iter().all(Value::is_string) {
            stats.selected_index = "_id_".into();
            stats.index_fields = by.to_vec();
            stats.primary = true;
            let mut by_shard: Vec<Vec<(usize, Value)>> =
                (0..self.stores.len()).map(|_| Vec::new()).collect();
            for (position, value) in values.iter().enumerate() {
                let id = value.as_str().expect("checked string");
                by_shard[self.shard_for(id)].push((position, value.clone()));
            }
            let mut counters = LookupStats::default();
            for (shard, jobs) in by_shard.into_iter().enumerate() {
                if jobs.is_empty() {
                    continue;
                }
                let shard_values: Vec<Value> =
                    jobs.iter().map(|(_, value)| value.clone()).collect();
                let (rows, shard_stats) = self.observe_shard(shard, || {
                    self.collection(shard)?
                        .lookup_fields_report(by, &shard_values, projection)
                })?;
                for ((position, _), row) in jobs.into_iter().zip(rows) {
                    out[position] = row;
                }
                accumulate_lookup_stats(&mut counters, &shard_stats);
                stats.covering |= shard_stats.covering;
                stats.index_include = shard_stats.index_include;
            }
            stats.index_entries_read = counters.index_entries_read;
            stats.documents_read = counters.documents_read;
            stats.bytes_read = counters.bytes_read;
        } else {
            let mut counters = LookupStats::default();
            for shard in 0..self.stores.len() {
                let (rows, shard_stats) = self.observe_shard(shard, || {
                    self.collection(shard)?
                        .lookup_fields_report(by, values, projection)
                })?;
                for (position, row) in rows.into_iter().enumerate() {
                    if out[position].is_none() {
                        out[position] = row;
                    }
                }
                if stats.selected_index.is_empty() {
                    stats.selected_index = shard_stats.selected_index.clone();
                    stats.index_fields = shard_stats.index_fields.clone();
                    stats.primary = shard_stats.primary;
                    stats.covering = shard_stats.covering;
                    stats.index_include = shard_stats.index_include.clone();
                }
                accumulate_lookup_stats(&mut counters, &shard_stats);
            }
            stats.index_entries_read = counters.index_entries_read;
            stats.documents_read = counters.documents_read;
            stats.bytes_read = counters.bytes_read;
        }

        let mut result_bytes = 0usize;
        let mut found = 0usize;
        for doc in out.iter().flatten() {
            found = found.saturating_add(1);
            result_bytes = result_bytes.saturating_add(serde_json::to_vec(doc)?.len());
        }
        if result_bytes > MAX_LOOKUP_RESPONSE_BYTES {
            return Err(Error::ResultTooLarge(
                result_bytes,
                MAX_LOOKUP_RESPONSE_BYTES,
            ));
        }
        stats.found = found;
        stats.missing = out.len().saturating_sub(found);
        stats.result_bytes = result_bytes as u64;
        Ok((out, stats))
    }

    pub fn lookup_fields(
        &self,
        by: &[String],
        values: &[Value],
        projection: Option<&Value>,
    ) -> Result<Vec<Option<Value>>> {
        Ok(self.lookup_fields_report(by, values, projection)?.0)
    }

    pub fn lookup(
        &self,
        by: &str,
        values: &[Value],
        projection: Option<&Value>,
    ) -> Result<Vec<Option<Value>>> {
        self.lookup_fields(&[by.to_string()], values, projection)
    }

    /// Atomic find-and-modify inside the shard selected by an exact `_id`.
    ///
    /// An upsert without `_id` generates the id first, so the document is
    /// written to the shard that will route it on the next read. Reads and
    /// writes that are not pinned to one shard are rejected instead of being
    /// silently applied to only one of them.
    pub fn find_and_modify(&self, opts: &FindAndModifyOptions<'_>) -> Result<FindAndModifyOutcome> {
        let default_id = if let Some(id) = filter_id(opts.filter) {
            Some(Value::String(id.clone()))
        } else if opts.upsert {
            if opts.filter.get("_id").is_some() {
                return Err(Error::InvalidId);
            }
            Some(Value::String(uuid::Uuid::new_v4().to_string()))
        } else {
            return Err(Error::ShardedUnsupported {
                operation: "find_and_modify".into(),
                reason: "without exact `_id` could match more than one shard".into(),
            });
        };
        let id = default_id
            .as_ref()
            .and_then(Value::as_str)
            .ok_or(Error::InvalidId)?;
        let shard = self.shard_for(id);
        let store = &self.stores[shard];
        let mut wtxn = store.write_txn()?;
        let collection = store.collection_in(&mut wtxn, &self.catalog.collection)?;
        let before = if self.replication.is_some() {
            self.document_after(&collection, &wtxn, id)?
        } else {
            None
        };
        let outcome =
            collection.find_and_modify_txn_with_id(&mut wtxn, opts, default_id.as_ref())?;
        if self.replication.is_some() {
            let change_id = outcome.upserted_id.as_deref().unwrap_or(id);
            let after = if outcome.value.is_none() && !opts.upsert {
                None
            } else {
                self.document_after(&collection, &wtxn, change_id)?
            };
            let op = if before.is_none() && after.is_some() {
                "insert"
            } else if after.is_none() {
                "delete"
            } else {
                "update"
            };
            self.append_changes(
                store,
                &mut wtxn,
                vec![crate::shard_replication::document_change(
                    &self.catalog.collection,
                    op,
                    change_id,
                    before,
                    after,
                )],
            )?;
        }
        wtxn.commit()?;
        Ok(outcome)
    }

    /// Document revisions merged across every shard, newest first.
    ///
    /// A document routes to one shard, but collecting from all shards keeps the
    /// timeline correct after an offline re-shard or an import that placed the
    /// same `_id` in a different shard.
    pub fn history(
        &self,
        id: &str,
        limit: Option<usize>,
        include_docs: bool,
    ) -> Result<Vec<HistoryEntry>> {
        let mut entries = Vec::new();
        for shard in 0..self.stores.len() {
            entries.extend(self.collection(shard)?.history(id, None, include_docs)?);
        }
        entries.sort_by(|left, right| {
            right
                .rev
                .cmp(&left.rev)
                .then_with(|| right.at.cmp(&left.at))
        });
        entries.dedup_by(|left, right| {
            left.rev == right.rev
                && left.at == right.at
                && left.op == right.op
                && left.deleted == right.deleted
                && left.doc == right.doc
        });
        if let Some(limit) = limit {
            entries.truncate(limit);
        }
        Ok(entries)
    }

    /// One exact revision merged across every shard.
    pub fn get_version(&self, id: &str, rev: u64) -> Result<Option<HistoryEntry>> {
        let mut found = None;
        for shard in 0..self.stores.len() {
            if let Some(entry) = self.collection(shard)?.get_version(id, rev)? {
                found = Some(entry);
                break;
            }
        }
        Ok(found)
    }

    /// Publishes one catalog mutation and then converges every shard to it.
    /// The catalog is written exactly once; if a shard fails, the next open
    /// repairs it from the catalog instead of trusting stale shard metadata.
    fn publish_metadata(&mut self) -> Result<u64> {
        let version = publish_catalog(&self.root, &mut self.catalog)?;
        Self::apply_metadata(&self.stores, &self.catalog)?;
        self.collections = persistent_collections(&self.stores, &self.catalog.collection)?;
        Ok(version)
    }

    /// Converges shard-local metadata to the catalog's authoritative values.
    /// This is idempotent and is also run on every normal open, so a crash
    /// between the catalog publish and a shard update heals on restart.
    fn apply_metadata(stores: &[Store], catalog: &ShardCatalog) -> Result<()> {
        for store in stores {
            let name = &catalog.collection;
            let current_ttl = store.collection_ttl(name)?;
            let current_after = store.collection_ttl_after(name)?;
            let current_purge = store.collection_ttl_purge(name)?;
            let current_field = current_after.as_ref().map(|(field, _)| field.as_str());
            let ttl_matches = current_ttl == catalog.ttl_seconds
                && current_field == catalog.ttl_field.as_deref()
                && current_purge == catalog.ttl_purge_history;
            if !ttl_matches {
                match (&catalog.ttl_field, catalog.ttl_seconds) {
                    (Some(field), Some(seconds)) => store.set_collection_ttl_after(
                        name,
                        field,
                        seconds,
                        Some(catalog.ttl_purge_history),
                    )?,
                    (None, seconds) => store.set_collection_ttl_with_purge(
                        name,
                        seconds,
                        Some(catalog.ttl_purge_history),
                    )?,
                    (Some(_), None) => {
                        return Err(Error::Query(
                            "catalog TTL field is set without ttl_seconds".into(),
                        ))
                    }
                }
            }
            let history = catalog.history_max_versions.unwrap_or(0);
            if store.collection_history(name)? != history {
                store.set_collection_history(name, history)?;
            }
            if store.columnar_settings(name)? != Some(catalog.settings.clone()) {
                store.set_columnar_settings(name, &catalog.settings)?;
            }
        }
        Ok(())
    }

    /// Enables per-shard history and records the same limit in the catalog.
    pub fn set_history(&mut self, max_versions: usize) -> Result<()> {
        self.catalog.history_max_versions = (max_versions > 0).then_some(max_versions);
        self.publish_metadata()?;
        Ok(())
    }

    /// Sets or clears insertion-based collection TTL in the catalog and on
    /// every shard. `purge_history: None` preserves the current flag.
    pub fn set_ttl(
        &mut self,
        ttl_seconds: Option<u64>,
        purge_history: Option<bool>,
    ) -> Result<u64> {
        if ttl_seconds == Some(0) {
            return Err(Error::InvalidTtl(
                "TTL must be a positive number of seconds".into(),
            ));
        }
        self.catalog.ttl_seconds = ttl_seconds;
        self.catalog.ttl_field = None;
        if let Some(purge) = purge_history {
            self.catalog.ttl_purge_history = purge;
        }
        self.publish_metadata()
    }

    /// Selects date-field TTL mode for the whole logical collection.
    pub fn set_ttl_after(
        &mut self,
        field: &str,
        ttl_seconds: u64,
        purge_history: Option<bool>,
    ) -> Result<u64> {
        if field.trim().is_empty() {
            return Err(Error::InvalidTtl("TTL field must not be empty".into()));
        }
        if ttl_seconds == 0 {
            return Err(Error::InvalidTtl(
                "TTL must be a positive number of seconds".into(),
            ));
        }
        self.catalog.ttl_seconds = Some(ttl_seconds);
        self.catalog.ttl_field = Some(field.to_string());
        if let Some(purge) = purge_history {
            self.catalog.ttl_purge_history = purge;
        }
        self.publish_metadata()
    }

    /// Returns `(ttl_seconds, ttl_field, purge_history)` from the catalog.
    pub fn ttl(&self) -> (Option<u64>, Option<String>, bool) {
        (
            self.catalog.ttl_seconds,
            self.catalog.ttl_field.clone(),
            self.catalog.ttl_purge_history,
        )
    }

    /// Reads the shard-local metadata of one physical shard.
    pub fn shard_metadata(&self, id: usize) -> Result<ShardMetadata> {
        let store = self
            .stores
            .get(id)
            .ok_or_else(|| Error::Query(format!("shard {id} is out of range")))?;
        let name = &self.catalog.collection;
        Ok(ShardMetadata {
            id,
            write_profile: self.catalog.effective_write_profile().to_string(),
            ttl_seconds: store.collection_ttl(name)?,
            ttl_after: store.collection_ttl_after(name)?,
            ttl_purge_history: store.collection_ttl_purge(name)?,
            history_max_versions: store.collection_history(name)?,
            columnar: store.columnar_settings(name)?,
        })
    }

    /// Reads every shard's metadata in shard-id order.
    pub fn shard_metadata_all(&self) -> Result<Vec<ShardMetadata>> {
        (0..self.stores.len())
            .map(|id| self.shard_metadata(id))
            .collect()
    }

    /// Replaces columnar settings in the catalog and on every shard.
    pub fn set_columnar_settings(&mut self, settings: &ColumnarSettings) -> Result<u64> {
        settings.validate()?;
        self.catalog.settings = settings.clone();
        // `standard` is an explicit adaptive choice. A settings update must not
        // silently downgrade it to the storage-derived profile.
        if self.catalog.write_profile != "standard" {
            self.catalog.write_profile = write_profile_for_settings(settings).to_string();
        }
        self.publish_metadata()
    }

    /// Selects the adaptive write profile recorded in the catalog.
    ///
    /// The profile is one logical decision for the whole collection; every
    /// shard reports the catalog value through [`Self::shard_metadata`]. The
    /// storage backend of a shard remains columnar, but `standard` records the
    /// adaptive writer's no-extra-format choice explicitly instead of leaving
    /// it implicit in the storage setting.
    pub fn set_write_profile(&mut self, profile: &str) -> Result<u64> {
        if !matches!(profile, "standard" | "columnar" | "segment") {
            return Err(Error::Query(format!(
                "unknown write profile `{profile}` (use standard, columnar, or segment)"
            )));
        }
        self.catalog.write_profile = profile.to_string();
        self.publish_metadata()
    }

    /// Replaces time-series metadata in the catalog. Sharded columnar shards
    /// do not store time-series buckets, so there is no shard-local copy.
    pub fn set_timeseries_settings(
        &mut self,
        settings: &crate::timeseries::Settings,
    ) -> Result<u64> {
        settings.validate()?;
        self.catalog.timeseries = Some(settings.clone());
        self.publish_metadata()
    }

    pub fn timeseries_settings(&self) -> Option<&crate::timeseries::Settings> {
        self.catalog.timeseries.as_ref()
    }

    /// Backfills date-field TTL metadata on every shard. The return value is
    /// the aggregate page plus the per-shard pages in shard-id order.
    #[allow(clippy::too_many_arguments)]
    pub fn backfill_ttl(
        &self,
        field: &str,
        ttl_seconds: u64,
        after: Option<&Value>,
        limit: usize,
        dry_run: bool,
    ) -> Result<(crate::ttl::BackfillPage, Vec<crate::ttl::BackfillPage>)> {
        // Each shard owns one LMDB environment. Backfill the shards in
        // parallel so the collection-level no-op page costs one shard's work
        // rather than the sum of ten shards.
        let pages = std::thread::scope(|scope| {
            let mut handles = Vec::with_capacity(self.stores.len());
            for store in &self.stores {
                let collection_name = &self.catalog.collection;
                handles.push(scope.spawn(move || -> Result<crate::ttl::BackfillPage> {
                    let mut wtxn = store.write_txn()?;
                    let page = store.backfill_collection_ttl_in(
                        &mut wtxn,
                        collection_name,
                        field,
                        ttl_seconds,
                        after,
                        limit,
                        dry_run,
                    )?;
                    wtxn.commit()?;
                    Ok(page)
                }));
            }
            let mut pages = Vec::with_capacity(handles.len());
            let mut first_error = None;
            for handle in handles {
                match handle.join() {
                    Ok(Ok(page)) => pages.push(page),
                    Ok(Err(error)) => {
                        if first_error.is_none() {
                            first_error = Some(error);
                        }
                    }
                    Err(_) => {
                        if first_error.is_none() {
                            first_error = Some(Error::Query("shard backfill panicked".into()));
                        }
                    }
                }
            }
            match first_error {
                Some(error) => Err(error),
                None => Ok(pages),
            }
        })?;
        let mut total = crate::ttl::BackfillPage {
            scanned: 0,
            updated: 0,
            cleared: 0,
            next_after: None,
            done: true,
            entries: Vec::new(),
        };
        for page in &pages {
            total.scanned = total.scanned.saturating_add(page.scanned);
            total.updated = total.updated.saturating_add(page.updated);
            total.cleared = total.cleared.saturating_add(page.cleared);
            total.done &= page.done;
            if total.next_after.is_none() {
                total.next_after = page.next_after.clone();
            }
        }
        Ok((total, pages))
    }

    /// Runs one maintenance action serially on every shard and merges the
    /// per-shard results.
    ///
    /// A shard failure never hides work that already committed: the caller
    /// gets a typed `PartialCommit` naming the committed and failed shards.
    /// When no shard committed, the original typed error is returned so
    /// callers do not lose the root cause (for example a corrupt shard).
    fn fan_out_maintenance<T: Default>(
        &self,
        operation: &str,
        retry_hint: &str,
        mut action: impl FnMut(usize) -> Result<T>,
        mut merge: impl FnMut(&mut T, T),
    ) -> Result<T> {
        let mut total = T::default();
        let mut committed = Vec::new();
        let mut failed = Vec::new();
        let mut first_error = None;
        for shard in 0..self.stores.len() {
            let _scope = crate::progress::shard_scope(shard);
            let outcome = match shard_maintenance_failpoint(operation, shard) {
                Some(error) => Err(error),
                None => action(shard),
            };
            match outcome {
                Ok(value) => {
                    merge(&mut total, value);
                    committed.push(shard as u32);
                }
                Err(error) => {
                    let code = error.code().to_string();
                    let message = error.to_string();
                    if first_error.is_none() {
                        first_error = Some(error);
                    }
                    failed.push(ShardFailure::new(shard as u32, code, message));
                }
            }
        }
        if failed.is_empty() {
            return Ok(total);
        }
        if committed.is_empty() {
            return Err(first_error
                .unwrap_or_else(|| Error::Query(format!("{operation} failed on every shard"))));
        }
        Err(Error::PartialCommit {
            operation: operation.to_string(),
            catalog_version: self.catalog.version,
            committed_shards: committed,
            failed_shards: failed,
            retry_safe: true,
            retry_hint: retry_hint.to_string(),
        })
    }

    /// Runs time-series retention on every shard with one shared cutoff.
    ///
    /// Shards of a logical collection are generic columnar stores, so a
    /// time-series cut is a normal delete by the configured time field. The
    /// same filter and cutoff is sent to every shard; the report aggregates
    /// the shard results in shard-id order. Deletes are idempotent, so a
    /// partial failure can be retried safely.
    pub fn retain_timeseries(&self, before_ms: i64) -> Result<crate::timeseries::RetainReport> {
        self.validate()?;
        let name = &self.catalog.collection;
        let settings = self.catalog.timeseries.as_ref().ok_or_else(|| {
            Error::Query(format!(
                "collection `{name}` is not a time-series collection"
            ))
        })?;
        // Event times use Unix milliseconds. A non-positive cutoff is before
        // the supported epoch, so the pass cannot match any row; avoid a full
        // collection scan for the common "retain everything older than 1970"
        // probe while still reporting the exact remaining count.
        if before_ms <= 0 {
            return self.fan_out_maintenance(
                "retain_timeseries",
                "safe to retry: retention deletes are idempotent",
                |shard| {
                    let rows = self.stores[shard].collection(name)?.count(&json!({}))? as u64;
                    Ok(crate::timeseries::RetainReport {
                        remaining_rows: rows,
                        ..Default::default()
                    })
                },
                merge_retain_report,
            );
        }
        let field = settings.time_field.clone();
        let cutoff = crate::date::canonical(before_ms);
        let date_filter = json!({ field.clone(): { "$lt": cutoff } });
        let numeric_filter = json!({ field: { "$lt": before_ms } });
        self.fan_out_maintenance(
            "retain_timeseries",
            "safe to retry: retention deletes are idempotent",
            |shard| {
                let store = &self.stores[shard];
                let mut wtxn = store.write_txn()?;
                let collection = store.collection_in(&mut wtxn, name)?;
                let date_rows = collection.delete_txn(&mut wtxn, &date_filter, true)? as u64;
                let numeric_rows = collection.delete_txn(&mut wtxn, &numeric_filter, true)? as u64;
                let remaining_rows = collection.count_in(&wtxn, &json!({}))? as u64;
                wtxn.commit()?;
                Ok(crate::timeseries::RetainReport {
                    dropped_rows: date_rows.saturating_add(numeric_rows),
                    remaining_rows,
                    ..Default::default()
                })
            },
            merge_retain_report,
        )
    }

    /// Deletes up to `limit` due TTL documents from each shard.
    ///
    /// Reads use the same per-shard TTL metadata as the standard path, so a
    /// document hidden by a strict read is exactly the document this pass
    /// removes. Each shard commits independently; a failure after another
    /// shard committed returns a typed `PartialCommit`.
    pub fn sweep_ttl(&self, now_ms: u64, limit: usize) -> Result<TtlSweepReport> {
        self.validate()?;
        let name = &self.catalog.collection;
        self.fan_out_maintenance(
            "ttl_sweep",
            "safe to retry: expiry rechecks the expected TTL before deleting",
            |shard| self.sweep_ttl_shard(shard, name, now_ms, limit),
            |total: &mut TtlSweepReport, part| {
                total.due = total.due.saturating_add(part.due);
                total.expired = total.expired.saturating_add(part.expired);
                total.shards.extend(part.shards);
            },
        )
    }

    fn sweep_ttl_shard(
        &self,
        shard: usize,
        name: &str,
        now_ms: u64,
        limit: usize,
    ) -> Result<TtlSweepReport> {
        let store = &self.stores[shard];
        let due = store.ttl_due(now_ms, limit)?;
        let due = due
            .into_iter()
            .filter(|entry| entry.coll == name)
            .collect::<Vec<_>>();
        if due.is_empty() {
            return Ok(TtlSweepReport {
                shards: vec![TtlSweepShard {
                    id: shard,
                    due: 0,
                    expired: 0,
                }],
                ..Default::default()
            });
        }
        let mut wtxn = store.write_txn()?;
        let mut expired = 0usize;
        for entry in &due {
            if store.collection_profile_in_rw(&wtxn, name)?.is_none() {
                // Orphaned TTL metadata from a dropped collection: remove it
                // instead of leaving a permanent due backlog.
                store.ttl_remove_in(&mut wtxn, name, &entry.id)?;
                continue;
            }
            let collection = store.collection_in(&mut wtxn, name)?;
            let Some(before) =
                collection.expire_txn_with_doc(&mut wtxn, &entry.id, entry.expire_at)?
            else {
                // A concurrent update refreshed the TTL, or the document is
                // already gone. Either way this entry is no longer due.
                continue;
            };
            self.append_changes(
                store,
                &mut wtxn,
                vec![crate::shard_replication::document_change(
                    name,
                    "delete",
                    &entry.id,
                    Some(before),
                    None,
                )],
            )?;
            expired += 1;
        }
        wtxn.commit()?;
        Ok(TtlSweepReport {
            due: due.len(),
            expired,
            shards: vec![TtlSweepShard {
                id: shard,
                due: due.len(),
                expired,
            }],
        })
    }

    /// Seals open buckets on every shard.
    ///
    /// Refuses when the catalog and disk disagree so sealing a degraded
    /// collection cannot make the missing shard look intentionally sealed.
    /// Sealing is idempotent; a shard failure after another shard committed is
    /// returned as a typed `PartialCommit`.
    pub fn seal(&self) -> Result<usize> {
        self.validate()?;
        let name = &self.catalog.collection;
        self.fan_out_maintenance(
            "seal",
            "safe to retry: sealing an already sealed shard is a no-op",
            |shard| self.stores[shard].seal_columnar(name),
            |total: &mut usize, count| *total = total.saturating_add(count),
        )
    }

    /// Compacts every shard serially. The global memory budget in each
    /// compact prevents a multi-shard OOM.
    ///
    /// Compaction is refused when a recorded shard has disappeared: compacting
    /// the survivors and bumping no catalog version would hide the gap.
    /// Compaction is idempotent and leaves the catalog version unchanged; a
    /// failure after another shard committed is a typed `PartialCommit`.
    pub fn compact(&self) -> Result<usize> {
        self.validate()?;
        let name = &self.catalog.collection;
        self.fan_out_maintenance(
            "compact",
            "safe to retry: compaction is idempotent and leaves the catalog version unchanged",
            |shard| self.stores[shard].compact_columnar(name),
            |total: &mut usize, count| *total = total.saturating_add(count),
        )
    }

    pub fn count(&self, filter: &Value) -> Result<usize> {
        let mut total = 0usize;
        for shard in 0..self.stores.len() {
            total = total.saturating_add(self.collection(shard)?.count(filter)?);
        }
        Ok(total)
    }

    /// Per-shard document counts in shard-id order.
    pub fn count_by_shard(&self, filter: &Value) -> Result<Vec<usize>> {
        (0..self.stores.len())
            .map(|shard| self.observe_shard(shard, || self.collection(shard)?.count(filter)))
            .collect()
    }

    /// Records the current per-shard index metadata in the catalog.
    ///
    /// This is one small catalog publish; it does not touch document data.
    fn record_indexes(&self) -> Result<u64> {
        let mut catalog = read_catalog(&self.root)?;
        catalog.indexes = Some(self.list_indexes_by_shard()?);
        publish_catalog(&self.root, &mut catalog)
    }

    /// Creates the same secondary index on every shard.
    ///
    /// The shard definitions are the source of truth. A partially present
    /// index is rejected instead of being silently mixed with a missing one.
    /// If a later shard fails, indexes created by this call are dropped from
    /// the shards that already succeeded on a best-effort basis; an index that
    /// existed before the call is never rolled back.
    ///
    /// A shard-local unique index is not a global one, so `unique` is rejected
    /// for every field except `_id` (whose routing makes it globally unique).
    pub fn create_index(&self, spec: &IndexSpec) -> Result<()> {
        if spec.fields.is_empty() {
            return Err(Error::Query("index requires at least one field".into()));
        }
        if spec.unique && spec.fields.as_slice() != ["_id".to_string()] {
            return Err(Error::ShardedUnsupported {
                operation: "create_index".into(),
                reason: format!(
                    "global_unique: a unique index on `{}` would only be enforced per shard; only `_id` is globally unique",
                    spec.fields.join("+")
                ),
            });
        }
        let name = if spec.name.is_empty() {
            spec.fields.join("+")
        } else {
            spec.name.clone()
        };
        let mut present = Vec::with_capacity(self.stores.len());
        let mut unique_mismatch = Vec::new();
        for shard in 0..self.stores.len() {
            let indexes = self.collection(shard)?.list_indexes()?;
            match indexes.iter().find(|(existing, _)| existing == &name) {
                Some((_, unique)) => {
                    if *unique != spec.unique {
                        unique_mismatch.push(shard);
                    }
                    present.push(true);
                }
                None => present.push(false),
            }
        }
        if !unique_mismatch.is_empty() {
            return Err(Error::Query(format!(
                "index `{name}` exists with a different `unique` setting on shard(s) {unique_mismatch:?}; drop it before recreating it"
            )));
        }
        if present.iter().any(|exists| *exists) && !present.iter().all(|exists| *exists) {
            return Err(Error::Query(format!(
                "index `{name}` exists on only some shards; drop it before recreating it"
            )));
        }
        let mut created = Vec::new();
        for (shard, exists) in present.iter().enumerate() {
            if *exists {
                continue;
            }
            let _scope = crate::progress::shard_scope(shard);
            let outcome = match index_injected_failure("create_index", shard) {
                Some(error) => Err(error),
                None => self
                    .collection(shard)?
                    .create_indexes(std::slice::from_ref(spec)),
            };
            match outcome {
                Ok(()) => created.push(shard),
                Err(error) => {
                    let mut rollback_failures = Vec::new();
                    for &rollback in &created {
                        let _scope = crate::progress::shard_scope(rollback);
                        if let Err(rollback_error) = self.collection(rollback)?.drop_index(&name) {
                            rollback_failures.push(format!("shard {rollback}: {rollback_error}"));
                        }
                    }
                    let mut reason = format!("partial failure on shard {shard}: {error}");
                    if !created.is_empty() {
                        if rollback_failures.is_empty() {
                            reason.push_str(&format!(
                                "; rolled back copies created by this call on shard(s) {created:?}"
                            ));
                        } else {
                            reason.push_str(&format!(
                                "; rollback failed on {}",
                                rollback_failures.join("; ")
                            ));
                        }
                    }
                    return Err(Error::ShardedUnsupported {
                        operation: "create_index".into(),
                        reason,
                    });
                }
            }
        }
        self.record_indexes()?;
        Ok(())
    }

    /// Drops an index from every shard. Returns whether it existed anywhere.
    ///
    /// A failed shard never turns into a plain success: the remaining shards
    /// are still processed (a drop cannot be rolled back) and the error names
    /// the failed shards so the operator can rerun the drop.
    pub fn drop_index(&self, name: &str) -> Result<bool> {
        let mut dropped = false;
        let mut failures = Vec::new();
        for shard in 0..self.stores.len() {
            let _scope = crate::progress::shard_scope(shard);
            if let Some(error) = index_injected_failure("drop_index", shard) {
                failures.push(format!("shard {shard}: {error}"));
                continue;
            }
            match self.collection(shard)?.drop_index(name) {
                Ok(existed) => dropped |= existed,
                Err(error) => failures.push(format!("shard {shard}: {error}")),
            }
        }
        if dropped {
            self.record_indexes()?;
        }
        if !failures.is_empty() {
            return Err(Error::ShardedUnsupported {
                operation: "drop_index".into(),
                reason: format!(
                    "partial failure on {}; rerun drop_index to finish",
                    failures.join("; ")
                ),
            });
        }
        Ok(dropped)
    }

    /// Lists indexes on each physical shard in shard-id order. Unlike
    /// [`Self::list_indexes`], this does not intersect the shard lists, so an
    /// index build that is present on only some shards is visible.
    pub fn list_indexes_by_shard(&self) -> Result<Vec<Vec<(String, bool)>>> {
        INDEX_STATUS_FALLBACK_CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        (0..self.stores.len())
            .map(|shard| self.collection(shard)?.list_indexes())
            .collect()
    }

    /// Per-shard index metadata from the catalog, in shard-id order.
    ///
    /// This is the constant-time `index_status` source. Catalogs written
    /// before the field existed have no recorded list; such a catalog reports
    /// an empty list until the next create/drop index publishes it.
    pub fn index_status(&self) -> Vec<Vec<(String, bool)>> {
        let indexes = read_catalog(&self.root)
            .ok()
            .and_then(|catalog| catalog.indexes)
            .or_else(|| self.catalog.indexes.clone());
        indexes.unwrap_or_else(|| vec![Vec::new(); self.shard_count()])
    }

    /// Per-shard search index inventory, including indexes that exist on only
    /// some shards. This is the observability surface for partial fan-out.
    ///
    /// `missing` and `in_sync` are computed against the union of the index
    /// names across shards, so a failed create/drop is visible instead of being
    /// hidden by the shard that happens to answer first.
    pub fn search_index_status(&self) -> Result<Vec<Value>> {
        let mut inventory = Vec::with_capacity(self.collections.len());
        for collection in &self.collections {
            let vector = collection
                .list_vector_indexes()?
                .into_iter()
                .map(|def| {
                    json!({"field": def.field, "dims": def.dims, "metric": def.metric.as_str()})
                })
                .collect::<Vec<_>>();
            inventory.push(json!({
                "text": collection.list_text_indexes()?,
                "fuzzy": collection.list_fuzzy_indexes()?,
                "vector": vector,
            }));
        }
        let union_names = |key: &str| -> Vec<String> {
            let mut names: Vec<String> = Vec::new();
            for shard in &inventory {
                if key == "vector" {
                    for row in shard[key].as_array().into_iter().flatten() {
                        let name = row["field"].as_str().unwrap_or_default().to_string();
                        if !names.contains(&name) {
                            names.push(name);
                        }
                    }
                } else {
                    for row in shard[key].as_array().into_iter().flatten() {
                        let name = row.as_str().unwrap_or_default().to_string();
                        if !names.contains(&name) {
                            names.push(name);
                        }
                    }
                }
            }
            names.sort();
            names
        };
        let vector_name = |row: &Value| row["field"].as_str().unwrap_or_default().to_string();
        let text_union = union_names("text");
        let fuzzy_union = union_names("fuzzy");
        let vector_union = union_names("vector");
        let mut out = Vec::with_capacity(self.collections.len());
        for (shard, indexes) in inventory.into_iter().enumerate() {
            let text_present: Vec<String> = indexes["text"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|row| row.as_str().unwrap_or_default().to_string())
                .collect();
            let fuzzy_present: Vec<String> = indexes["fuzzy"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|row| row.as_str().unwrap_or_default().to_string())
                .collect();
            let vector_present: Vec<String> = indexes["vector"]
                .as_array()
                .into_iter()
                .flatten()
                .map(vector_name)
                .collect();
            let text_missing: Vec<&String> = text_union
                .iter()
                .filter(|name| !text_present.contains(name))
                .collect();
            let fuzzy_missing: Vec<&String> = fuzzy_union
                .iter()
                .filter(|name| !fuzzy_present.contains(name))
                .collect();
            let vector_missing: Vec<&String> = vector_union
                .iter()
                .filter(|name| !vector_present.contains(name))
                .collect();
            out.push(json!({
                "shard": shard,
                "text": indexes["text"],
                "fuzzy": indexes["fuzzy"],
                "vector": indexes["vector"],
                "missing": {
                    "text": text_missing,
                    "fuzzy": fuzzy_missing,
                    "vector": vector_missing,
                },
                "in_sync": text_missing.is_empty()
                    && fuzzy_missing.is_empty()
                    && vector_missing.is_empty(),
            }));
        }
        Ok(out)
    }

    /// Lists indexes present on every shard, as `(name, unique)`.
    pub fn list_indexes(&self) -> Result<Vec<(String, bool)>> {
        let mut common: Option<Vec<(String, bool)>> = None;
        for shard in 0..self.stores.len() {
            let indexes = self.collection(shard)?.list_indexes()?;
            common = Some(match common {
                None => indexes,
                Some(mut existing) => {
                    existing.retain(|(name, unique)| {
                        indexes
                            .iter()
                            .any(|(other, other_unique)| other == name && other_unique == unique)
                    });
                    existing
                }
            });
        }
        Ok(common.unwrap_or_default())
    }

    pub fn find(&self, query: &FindQuery) -> Result<Vec<Value>> {
        if let Some(id) = direct_id(&query.filter) {
            let shard = self.shard_for(&id);
            return self.observe_shard(shard, || self.collection(shard)?.find(query));
        }
        // `skip` is global. Each shard must return a prefix of its own local
        // ordering, never apply the global skip itself. Otherwise the offset
        // would be applied twice: once by every shard and once after the merge.
        let per_shard_limit = query.limit.map(|limit| query.skip.saturating_add(limit));
        if !query.sort.is_empty() {
            let mut local = query.clone();
            local.skip = 0;
            local.limit = per_shard_limit;
            // Each shard has its own LMDB environment and read transaction.
            // Fan out in parallel; the coordinator only merges the bounded
            // per-shard pages.
            let parts = std::thread::scope(|scope| {
                let mut handles = Vec::with_capacity(self.collections.len());
                for collection in &self.collections {
                    let query = &local;
                    handles.push(scope.spawn(move || -> Result<Vec<Value>> {
                        crate::memory::check("sharded_find_sort")?;
                        collection.find(query)
                    }));
                }
                handles
                    .into_iter()
                    .map(|handle| {
                        handle.join().unwrap_or_else(|_| {
                            Err(Error::Query("sharded find worker panicked".into()))
                        })
                    })
                    .collect::<Vec<_>>()
            });
            let mut shard_rows = Vec::with_capacity(parts.len());
            for part in parts {
                let mut rows = part?;
                if rows.len() > 1 {
                    rows.sort_by(|left, right| {
                        crate::collection::compare_docs(left, right, &query.sort)
                    });
                }
                crate::memory::check_estimate(
                    "sharded_find_sort",
                    (rows.len() as u64).saturating_mul(256),
                )?;
                shard_rows.push(rows);
            }
            return merge_sorted_shards(shard_rows, &query.sort, query.skip, query.limit);
        }
        let mut rows = Vec::new();
        for shard in 0..self.stores.len() {
            crate::memory::check("sharded_find")?;
            let mut local = query.clone();
            local.skip = 0;
            local.limit = per_shard_limit;
            let part = self.observe_shard(shard, || self.collection(shard)?.find(&local))?;
            rows.extend(part);
            crate::memory::check_estimate(
                "sharded_find",
                (rows.len() as u64).saturating_mul(4096),
            )?;
            if let Some(limit) = per_shard_limit {
                if rows.len() >= limit {
                    break;
                }
            }
        }
        let skip = query.skip.min(rows.len());
        rows.drain(..skip);
        if let Some(limit) = query.limit {
            rows.truncate(limit);
        }
        Ok(rows)
    }

    /// Streams a scatter-gather result. Sorted/hinted queries fall back to the
    /// bounded `find` path because global ordering requires buffering.
    pub fn find_stream<F>(&self, query: &FindQuery, mut emit: F) -> Result<()>
    where
        F: FnMut(Value) -> Result<()>,
    {
        if let Some(id) = direct_id(&query.filter) {
            return self
                .collection(self.shard_for(&id))?
                .find_stream(query, emit);
        }
        if !query.sort.is_empty() || query.hint.is_some() {
            for doc in self.find(query)? {
                emit(doc)?;
            }
            return Ok(());
        }
        let global_limit = query.limit.unwrap_or(usize::MAX);
        // Streaming does not materialize the result, so the per-shard
        // materialization budget must not truncate an unbounded stream.
        let per_shard_limit = query.skip.saturating_add(global_limit);
        let mut skipped = 0usize;
        let mut emitted = 0usize;
        for shard in 0..self.stores.len() {
            crate::memory::check("sharded_find")?;
            if emitted >= global_limit {
                break;
            }
            let mut local = query.clone();
            local.skip = 0;
            local.limit = Some(per_shard_limit);
            let mut stop = false;
            self.collection(shard)?.find_stream(&local, |doc| {
                if stop {
                    return Ok(());
                }
                if skipped < query.skip {
                    skipped += 1;
                    return Ok(());
                }
                if emitted >= global_limit {
                    stop = true;
                    return Ok(());
                }
                emit(doc)?;
                emitted += 1;
                Ok(())
            })?;
        }
        Ok(())
    }

    /// Aggregates a logical collection.
    ///
    /// Only mergeable plans are supported: `$match`, an optional single
    /// `$group`, then global `$sort`/`$skip`/`$limit`. Without `$group` the
    /// pipeline is translated to the normal bounded `find` path. Group results
    /// are merged per shard; a non-mergeable stage fails with a typed error
    /// instead of being silently evaluated on one shard only.
    /// Starts or observes all shard-local group sidecars for `spec`.
    pub fn start_group_sidecar(
        &self,
        spec: &Value,
    ) -> Result<Vec<crate::columnar::GroupSidecarStatus>> {
        self.collections
            .iter()
            .map(|collection| {
                crate::columnar::start_group_sidecar(collection.env(), collection.name(), spec)
            })
            .collect()
    }

    /// Builds an unfiltered group sidecar for `group` on every shard.
    pub fn build_group_sidecar(&self, group: &Value) -> Result<usize> {
        let mut total = 0usize;
        for collection in &self.collections {
            total += crate::columnar::build_group_projection_with_progress(
                collection.env(),
                collection.name(),
                group,
                |_, _| {},
            )?;
        }
        Ok(total)
    }

    /// Builds a filtered group sidecar for `group` and `filter` on every
    /// shard. The build is synchronous; callers should report the elapsed
    /// build time separately from query read time.
    pub fn build_filtered_group_sidecar(&self, group: &Value, filter: &Value) -> Result<usize> {
        let mut total = 0usize;
        for collection in &self.collections {
            total += crate::columnar::build_filtered_group_projection_with_progress(
                collection.env(),
                collection.name(),
                group,
                filter,
                |_, _| {},
            )?;
        }
        Ok(total)
    }

    /// Progress for every shard-local group sidecar for `spec`.
    pub fn group_sidecar_status(
        &self,
        spec: &Value,
    ) -> Vec<Option<crate::columnar::GroupSidecarStatus>> {
        self.collections
            .iter()
            .map(|collection| {
                crate::columnar::group_sidecar_status(collection.env(), collection.name(), spec)
            })
            .collect()
    }

    /// Stable sharded plan for an aggregation pipeline. Execution uses the
    /// same routing predicate (leading `_id` match) and the same stage limits.
    pub fn explain_aggregate(&self, pipeline: &[Value]) -> Result<Value> {
        let ids = pipeline
            .first()
            .and_then(|stage| stage.get("$match"))
            .and_then(filter_ids);
        let targeted_shards: Vec<usize> = match &ids {
            Some(ids) => ids
                .iter()
                .map(|id| self.shard_for(id))
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .collect(),
            None => Vec::new(),
        };
        let stages: Vec<String> = pipeline
            .iter()
            .filter_map(|stage| stage.as_object()?.keys().next().cloned())
            .collect();
        let pushdown = pipeline
            .iter()
            .take_while(|stage| {
                stage.as_object().is_some_and(|object| {
                    object.keys().next().is_some_and(|name| {
                        matches!(
                            name.as_str(),
                            "$match" | "$project" | "$addFields" | "$set" | "$unset"
                        )
                    })
                })
            })
            .count();
        let merge = if crate::aggregate::write_stage_spec(pipeline)?.is_some() {
            "write-coordinator"
        } else if stages
            .iter()
            .any(|stage| stage == "$lookup" || stage == "$unionWith" || stage == "$graphLookup")
        {
            "coordinator-join"
        } else if stages.iter().any(|stage| stage == "$group") {
            "shard-partial-merge"
        } else if stages.iter().any(|stage| stage == "$sort") {
            "global-sort-merge"
        } else if ids.is_some() {
            "single-shard"
        } else {
            "scatter-gather"
        };
        let rows = self.stats().map(|stats| stats.rows).unwrap_or(0);
        let estimated_documents = ids.as_ref().map_or(rows, |ids| ids.len() as u64);
        let estimate_basis = if ids.is_some() {
            "requested_ids"
        } else {
            "collection_rows_upper_bound"
        };
        let join = pipeline.iter().find_map(|stage| {
            if let Some(spec) = stage.get("$lookup") {
                let object = spec.as_object();
                return Some(json!({
                    "type": "lookup",
                    "mode": if object.is_some_and(|object| object.contains_key("pipeline") || object.contains_key("let")) {
                        "declined-pipeline"
                    } else {
                        "equality"
                    },
                    "from": object.and_then(|object| object.get("from")).cloned(),
                    "local_field": object.and_then(|object| object.get("localField")).cloned(),
                    "foreign_field": object.and_then(|object| object.get("foreignField")).cloned(),
                    "as": object.and_then(|object| object.get("as")).cloned(),
                    "build_side": "foreign",
                    "max_documents": crate::aggregate::max_docs(),
                }));
            }
            if let Some(spec) = stage.get("$unionWith") {
                let (from, has_pipeline) = match spec {
                    Value::String(from) => (Some(from.clone()), false),
                    Value::Object(object) => (
                        object.get("coll").and_then(Value::as_str).map(str::to_string),
                        object.contains_key("pipeline"),
                    ),
                    _ => (None, false),
                };
                return Some(json!({
                    "type": "union_with",
                    "mode": if has_pipeline { "collection-pipeline" } else { "append" },
                    "from": from,
                    "dedup": false,
                    "max_documents": crate::aggregate::max_docs(),
                }));
            }
            if let Some(spec) = stage.get("$graphLookup") {
                return Some(json!({
                    "type": "graph_lookup",
                    "mode": "bfs",
                    "from": spec.get("from").cloned(),
                    "connect_from_field": spec.get("connectFromField").cloned(),
                    "connect_to_field": spec.get("connectToField").cloned(),
                    "max_depth": spec.get("maxDepth").cloned(),
                    "depth_field": spec.get("depthField").cloned(),
                    "max_documents": crate::aggregate::max_docs(),
                }));
            }
            None
        });
        Ok(json!({
            "sharded": true,
            "kind": "aggregate",
            "plan": if ids.is_some() { "targeted" } else { "scatter" },
            "shards": self.shard_count(),
            "targeted_shards": targeted_shards,
            "shard_key": self.catalog().key,
            "stages": stages,
            "pushdown": pipeline[..pushdown].to_vec(),
            "merge": merge,
            "join": join,
            "estimates": {
                "documents": estimated_documents,
                "basis": estimate_basis,
            },
            "limits": {
                "max_docs": crate::aggregate::max_docs(),
                "max_find_docs": crate::collection::max_find_docs(),
            }
        }))
    }

    pub fn aggregate(&self, pipeline: &[Value]) -> Result<Vec<Value>> {
        if let Some(stage) = pipeline.first().and_then(Value::as_object) {
            if let Some(spec) = stage.get("$search") {
                return self.aggregate_search_stage(spec, &pipeline[1..]);
            }
            if let Some(spec) = stage.get("$vectorSearch") {
                return self.aggregate_vector_search_stage(spec, &pipeline[1..]);
            }
            if let Some(spec) = stage.get("$searchMeta") {
                return self.aggregate_search_meta_stage(spec, &pipeline[1..]);
            }
        }
        if let Some(spec) = crate::aggregate::write_stage_spec(pipeline)? {
            return self.aggregate_write(pipeline, spec);
        }
        // A leading `$match` on `_id` (single value or `$in`) is a routing
        // predicate: every matching document lives on one shard. Run the
        // whole pipeline on just those shards instead of probing all shards.
        // This also avoids the columnar group-sidecar guard for a point
        // lookup, because no scan is involved.
        if let Some(ids) = pipeline
            .first()
            .and_then(|stage| stage.get("$match"))
            .and_then(filter_ids)
        {
            return self.aggregate_routed(&ids, pipeline);
        }
        // `$count` is mergeable by summing shard counts and needs no group
        // sidecar. Keep it exact for the common `[$match?, $count]` shape.
        if let Some(field) = pipeline
            .last()
            .and_then(|stage| stage.get("$count"))
            .and_then(Value::as_str)
            .filter(|_| pipeline.len() <= 2)
        {
            let filter = pipeline
                .first()
                .and_then(|stage| stage.get("$match"))
                .cloned()
                .unwrap_or_else(|| json!({}));
            if pipeline.len() == 1
                || pipeline
                    .first()
                    .is_some_and(|stage| stage.get("$match").is_some())
            {
                let count = self.count(&filter)?;
                if count == 0 {
                    return Ok(Vec::new());
                }
                return Ok(vec![json!({field: count})]);
            }
        }
        if pipeline_requires_stream_plan(pipeline) {
            // The six blocking stages in T40 (`$bucket`, `$bucketAuto`,
            // `$facet`, `$sample`, `$setWindowFields`, `$unwind`) have bounded
            // streaming plans. Stages that still need global reordering or an
            // external collection (`$densify`, `$fill`, `$timeBucketGapfill`,
            // `$marketSession`, `$lookup`, `$unionWith`, `$graphLookup`) return
            // `None` from the streaming driver and take this measured bounded
            // fallback instead of a silent full scan.
            return match self.aggregate_stream(pipeline)? {
                Some(rows) => Ok(rows),
                None => self.aggregate_global(pipeline),
            };
        }
        let mut filter = json!({});
        let mut projection = None;
        let mut group = None;
        let mut sort = Vec::new();
        let mut skip = 0usize;
        let mut limit = None;
        let mut index = 0usize;
        while index < pipeline.len() {
            let stage = pipeline[index]
                .as_object()
                .ok_or_else(|| Error::Query("aggregation stage must be an object".into()))?;
            if stage.len() != 1 {
                return Err(Error::Query(
                    "aggregation stage must contain exactly one operator".into(),
                ));
            }
            let (name, value) = stage.iter().next().expect("one stage");
            match name.as_str() {
                "$match" => filter = value.clone(),
                "$project" if group.is_none() => projection = Some(value.clone()),
                "$group" if group.is_none() => group = Some(value.clone()),
                "$sort" => {
                    let object = value
                        .as_object()
                        .ok_or_else(|| Error::Query("$sort must be an object".into()))?;
                    sort = object
                        .iter()
                        .map(|(field, direction)| {
                            let direction = direction.as_i64().unwrap_or(1);
                            (field.clone(), direction as i32)
                        })
                        .collect();
                }
                "$skip" => {
                    skip = value.as_u64().unwrap_or(0) as usize;
                }
                "$limit" => {
                    limit = Some(value.as_u64().unwrap_or(0) as usize);
                }
                other => {
                    return Err(Error::ShardedUnsupported {
                        operation: other.to_string(),
                        reason: "stage is not mergeable across shards".into(),
                    })
                }
            }
            index += 1;
        }

        if group.is_some()
            && std::env::var("NONODB_AGGREGATE_ALLOW_SCAN").ok().as_deref() != Some("1")
        {
            let group_at = pipeline
                .iter()
                .position(|stage| stage.get("$group").is_some())
                .unwrap_or(pipeline.len());
            for stage in &pipeline[..group_at] {
                if stage.get("$match").is_none() {
                    return Err(Error::GroupSidecarNotMaterialized(format!(
                        "prefix stage `{}` cannot be served by the materialized sidecar; move it after `$group`, remove it, or set NONODB_AGGREGATE_ALLOW_SCAN=1 for an explicit general scan",
                        stage
                            .as_object()
                            .and_then(|object| object.keys().next())
                            .map(String::as_str)
                            .unwrap_or("?")
                    )));
                }
            }
        }
        if let Some(group) = group {
            if !sort.is_empty() {
                // A sort before the merge would need a global order; sorting
                // the final merged groups is equivalent only when it is after
                // the group. The loop above records it but we apply it after.
            }
            return self.aggregate_grouped(&filter, &group, &sort, skip, limit);
        }

        self.find(&FindQuery {
            filter,
            projection,
            sort,
            skip,
            limit,
            ..Default::default()
        })
    }

    fn aggregate_write(
        &self,
        pipeline: &[Value],
        spec: crate::aggregate::AggregateWriteSpec,
    ) -> Result<Vec<Value>> {
        if spec.database.is_some() {
            return Err(Error::ShardedUnsupported {
                operation: "$out/$merge".into(),
                reason: "cross-database sharded writes are not supported".into(),
            });
        }
        let target = if spec.target == self.name() {
            None
        } else {
            Some(ShardedCollection::open(self.database_root(), &spec.target)?)
        };
        let target = target.as_ref().unwrap_or(self);
        let source = &pipeline[..pipeline.len() - 1];
        let incoming = self.aggregate(source)?;
        target.apply_write(&spec, &incoming)
    }

    fn restore_doc(&self, old: &Value) -> Result<()> {
        let id = old
            .get("_id")
            .and_then(Value::as_str)
            .ok_or_else(|| Error::Query("restored document lacks `_id`".into()))?;
        let mut set = old.as_object().cloned().unwrap_or_default();
        set.remove("_id");
        self.collection(self.shard_for(id))?.update_opts(
            &json!({"_id": id}),
            &json!({"$set": set}),
            false,
            true,
        )?;
        Ok(())
    }

    fn replace_doc(&self, old: &Value, new: &Value) -> Result<()> {
        let id = new
            .get("_id")
            .and_then(Value::as_str)
            .ok_or_else(|| Error::Query("$out/$merge replacement lacks `_id`".into()))?;
        let old_object = old.as_object().cloned().unwrap_or_default();
        let new_object = new.as_object().cloned().unwrap_or_default();
        let mut set = new_object.clone();
        set.remove("_id");
        let mut unset = Map::new();
        for field in old_object
            .keys()
            .filter(|field| *field != "_id" && !new_object.contains_key(*field))
        {
            unset.insert(field.clone(), Value::String(String::new()));
        }
        let mut update = Map::new();
        update.insert("$set".into(), Value::Object(set));
        if !unset.is_empty() {
            update.insert("$unset".into(), Value::Object(unset));
        }
        self.update(&json!({"_id": id}), &Value::Object(update), false)?;
        Ok(())
    }

    fn apply_write(
        &self,
        spec: &crate::aggregate::AggregateWriteSpec,
        incoming: &[Value],
    ) -> Result<Vec<Value>> {
        use crate::aggregate::{AggregateWriteKind, MergeWhenMatched, MergeWhenNotMatched};
        let mut inserted_ids: Vec<String> = Vec::new();
        let mut modified: Vec<(String, Value)> = Vec::new();
        let mut deleted: Vec<(String, Value)> = Vec::new();
        let rollback = |target: &Self,
                        inserted: &[String],
                        modified: &[(String, Value)],
                        deleted: &[(String, Value)]|
         -> Result<()> {
            for id in inserted.iter().rev() {
                target.delete(&json!({"_id": id}), false)?;
            }
            for (id, old) in modified.iter().rev() {
                match target.find_by_key(id)? {
                    Some(current) => target.replace_doc(&current, old)?,
                    None => target.restore_doc(old)?,
                }
            }
            for (_id, old) in deleted.iter().rev() {
                target.restore_doc(old)?;
            }
            Ok(())
        };
        let result: Result<Vec<Value>> = (|| match spec.kind {
            AggregateWriteKind::Out => {
                let current = self.find(&FindQuery::default())?;
                let current_by_id: BTreeMap<String, Value> = current
                    .into_iter()
                    .filter_map(|doc| {
                        let id = doc.get("_id").and_then(Value::as_str).map(str::to_string);
                        id.map(|id| (id, doc))
                    })
                    .collect();
                let mut incoming_ids = std::collections::HashSet::new();
                for doc in incoming {
                    let id = doc
                        .get("_id")
                        .and_then(Value::as_str)
                        .ok_or_else(|| Error::Query("$out result lacks `_id`".into()))?
                        .to_string();
                    incoming_ids.insert(id.clone());
                    if let Some(old) = current_by_id.get(&id) {
                        self.replace_doc(old, doc)?;
                        modified.push((id, old.clone()));
                    } else {
                        self.insert_one(doc.clone())?;
                        inserted_ids.push(id);
                    }
                }
                let fail_after_deletes = std::env::var("NONODB_SHARD_OUT_FAIL_AFTER_DELETES")
                    .ok()
                    .and_then(|value| value.parse::<usize>().ok());
                let mut deleted_count = 0usize;
                for id in current_by_id.keys() {
                    if !incoming_ids.contains(id) {
                        let old = current_by_id
                            .get(id)
                            .cloned()
                            .ok_or_else(|| Error::Query("$out stale row vanished".into()))?;
                        self.delete(&json!({"_id": id}), false)?;
                        deleted.push((id.clone(), old));
                        deleted_count += 1;
                        if fail_after_deletes == Some(deleted_count) {
                            return Err(Error::Query(
                                "test failpoint: $out failed after stale deletion".into(),
                            ));
                        }
                    }
                }
                Ok(vec![
                    json!({"target": spec.target, "inserted": incoming.len()}),
                ])
            }
            AggregateWriteKind::Merge => {
                let mut matched = 0usize;
                let mut changed = 0usize;
                let mut inserted = 0usize;
                let mut skipped = 0usize;
                for doc in incoming {
                    let filter = merge_filter(doc, &spec.on)?;
                    let existing = self.find(&FindQuery {
                        filter: filter.clone(),
                        limit: Some(1),
                        ..Default::default()
                    })?;
                    if let Some(old) = existing.first() {
                        matched += 1;
                        match &spec.when_matched {
                            MergeWhenMatched::KeepExisting => skipped += 1,
                            MergeWhenMatched::Fail => {
                                return Err(Error::Query(
                                    "$merge whenMatched=fail matched an existing document".into(),
                                ))
                            }
                            MergeWhenMatched::Replace => {
                                self.replace_doc(old, doc)?;
                                modified.push((
                                    old.get("_id")
                                        .and_then(Value::as_str)
                                        .unwrap_or_default()
                                        .to_string(),
                                    old.clone(),
                                ));
                                changed += 1;
                            }
                            MergeWhenMatched::Merge => {
                                let mut set = doc.as_object().cloned().unwrap_or_default();
                                set.remove("_id");
                                self.update(&filter, &json!({"$set": set}), false)?;
                                modified.push((
                                    old.get("_id")
                                        .and_then(Value::as_str)
                                        .unwrap_or_default()
                                        .to_string(),
                                    old.clone(),
                                ));
                                changed += 1;
                            }
                            MergeWhenMatched::Pipeline(stages) => {
                                let mut vars = std::collections::BTreeMap::new();
                                for (name, expression) in &spec.let_vars {
                                    vars.insert(
                                        name.clone(),
                                        crate::aggregate::eval_expression(doc, expression, &vars)?,
                                    );
                                }
                                vars.insert("new".into(), doc.clone());
                                let mut out = crate::aggregate::run_with_vars(
                                    vec![old.clone()],
                                    stages,
                                    1,
                                    &vars,
                                )?;
                                if out.len() != 1 {
                                    return Err(Error::Query(
                                        "$merge whenMatched pipeline must produce exactly one document"
                                            .into(),
                                    ));
                                }
                                let mut replacement = out.pop().expect("checked length");
                                let Some(replacement_object) = replacement.as_object_mut() else {
                                    return Err(Error::Query(
                                        "$merge whenMatched pipeline must produce an object".into(),
                                    ));
                                };
                                let old_id = old
                                    .get("_id")
                                    .and_then(Value::as_str)
                                    .ok_or_else(|| {
                                        Error::Query("existing document lacks `_id`".into())
                                    })?
                                    .to_string();
                                let new_id = replacement_object
                                    .get("_id")
                                    .and_then(Value::as_str)
                                    .map(str::to_string);
                                if new_id.as_deref().is_some_and(|id| id != old_id) {
                                    return Err(Error::Query(
                                        "$merge cannot change an existing document `_id`".into(),
                                    ));
                                }
                                if new_id.is_none() {
                                    replacement_object
                                        .insert("_id".into(), Value::String(old_id.clone()));
                                }
                                self.replace_doc(old, &replacement)?;
                                modified.push((old_id, old.clone()));
                                changed += 1;
                            }
                        }
                    } else {
                        match spec.when_not_matched {
                            MergeWhenNotMatched::Insert => {
                                self.insert_one(doc.clone())?;
                                inserted_ids.push(
                                    doc.get("_id")
                                        .and_then(Value::as_str)
                                        .unwrap_or_default()
                                        .to_string(),
                                );
                                inserted += 1;
                            }
                            MergeWhenNotMatched::Discard => skipped += 1,
                            MergeWhenNotMatched::Fail => {
                                return Err(Error::Query(
                                    "$merge whenNotMatched=fail found no match".into(),
                                ))
                            }
                        }
                    }
                }
                Ok(vec![json!({
                    "target": spec.target,
                    "matched": matched,
                    "modified": changed,
                    "inserted": inserted,
                    "skipped": skipped,
                })])
            }
        })();
        if result.is_err() {
            rollback(self, &inserted_ids, &modified, &deleted)?;
        }
        result
    }

    /// Bounded k-way `_id` merge over per-shard keyset pages.
    /// This preserves the global `_id` order that `aggregate_global` obtains
    /// by sorting the full vector, but keeps at most one page per shard in
    /// memory instead of every input document.
    fn aggregate_stream(&self, pipeline: &[Value]) -> Result<Option<Vec<Value>>> {
        // Leading `$match` stages are routing/filter predicates: evaluating
        // them at the shard cursor is equivalent and avoids re-reading fields
        // that a terminal `$facet` projection may drop.
        let mut matches = Vec::new();
        let mut start = 0usize;
        while let Some(matched) = pipeline.get(start).and_then(|stage| stage.get("$match")) {
            matches.push(matched.clone());
            start += 1;
        }
        let filter = match matches.len() {
            0 => json!({}),
            1 => matches.pop().expect("one filter"),
            _ => json!({"$and": matches}),
        };
        let stream_pipeline = &pipeline[start..];
        // The local planner projects the input of a *terminal* `$facet` to the
        // fields its branches reference. That projection is observable in
        // branch output (a raw branch row only contains the projected fields),
        // so mirror it for exact parity. Other pushdown projections only feed
        // accumulators and do not change the result rows.
        let projection = if stream_pipeline.len() == 1 {
            stream_pipeline[0]
                .get("$facet")
                .and_then(crate::aggregate::referenced_fields_projection)
        } else {
            None
        };
        let mut factory = || -> Result<Box<dyn crate::aggregate::RowCursor + '_>> {
            Ok(Box::new(ShardPageCursor::new(
                self,
                filter.clone(),
                projection.clone(),
            )?))
        };
        let host = ShardedAggregateHost { collection: self };
        crate::aggregate::run_stream_pipeline(
            &mut factory,
            stream_pipeline,
            crate::aggregate::max_docs(),
            Some(&host),
        )
    }

    /// Explicit full-input fallback for stages without a bounded streaming
    /// plan. It is instrumented (`SHARDED_AGG_GLOBAL_FALLBACKS` and
    /// `SHARDED_AGG_MATERIALIZED_DOCS`) and checks the memory budget
    /// incrementally, so callers can prove the streaming stages never reach
    /// it instead of guessing from wall-clock or RSS.
    fn aggregate_global(&self, pipeline: &[Value]) -> Result<Vec<Value>> {
        SHARDED_AGG_GLOBAL_FALLBACKS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let mut docs = Vec::new();
        for collection in &self.collections {
            collection.find_stream(&FindQuery::default(), |doc| {
                docs.push(doc);
                if docs.len() % 256 == 0 {
                    crate::memory::check_estimate(
                        "sharded_aggregate_global",
                        (256u64).saturating_mul(4096),
                    )?;
                }
                Ok(())
            })?;
        }
        SHARDED_AGG_MATERIALIZED_DOCS.fetch_add(docs.len(), std::sync::atomic::Ordering::Relaxed);
        // The local key-value collection exposes documents in _id order.
        // Sorting here gives the global fallback the same deterministic input
        // order, so random-free stages compare byte-for-byte with the local
        // reference.
        docs.sort_by(|left, right| compare_id_values(left.get("_id"), right.get("_id")));
        let host = ShardedAggregateHost { collection: self };
        crate::aggregate::run_with_host(docs, pipeline, crate::aggregate::max_docs(), Some(&host))
    }

    fn aggregate_search_stage(&self, spec: &Value, tail: &[Value]) -> Result<Vec<Value>> {
        // `$search` has no `skip` of its own, so depth comes from a leading
        // `$skip`/`$limit` in the tail. Fetching only the old hard 1000 rows
        // silently dropped rows of a deep `$skip` page.
        let depth = search_tail_depth(tail)?;
        let mut rows = Vec::new();
        for mut docs in self.fan_out_index("$search", |collection| {
            let rtxn = collection.env().read_txn()?;
            let docs = crate::search_compat::search_stage_in(collection, &rtxn, spec, depth)?;
            rtxn.commit()?;
            Ok(docs)
        })? {
            rows.append(&mut docs);
        }
        rows.sort_by(|left, right| {
            let a = left.get("_score").and_then(Value::as_f64).unwrap_or(0.0);
            let b = right.get("_score").and_then(Value::as_f64).unwrap_or(0.0);
            b.partial_cmp(&a)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| {
                    left.get("_id")
                        .map(Value::to_string)
                        .unwrap_or_default()
                        .cmp(&right.get("_id").map(Value::to_string).unwrap_or_default())
                })
        });
        let mut seen = HashSet::new();
        rows.retain(|row| {
            seen.insert(
                row.get("_id")
                    .map(Value::to_string)
                    .unwrap_or_else(|| row.to_string()),
            )
        });
        rows.truncate(depth);
        if tail.is_empty() {
            return Ok(rows);
        }
        let host = ShardedAggregateHost { collection: self };
        crate::aggregate::run_with_host(rows, tail, crate::aggregate::max_docs(), Some(&host))
    }

    fn aggregate_vector_search_stage(&self, spec: &Value, tail: &[Value]) -> Result<Vec<Value>> {
        let mut rows = Vec::new();
        for mut docs in self.fan_out_index("$vectorSearch", |collection| {
            let rtxn = collection.env().read_txn()?;
            let docs = crate::search_compat::vector_search_stage_in(collection, &rtxn, spec)?;
            rtxn.commit()?;
            Ok(docs)
        })? {
            rows.append(&mut docs);
        }
        rows.sort_by(|left, right| {
            let a = left
                .get("_distance")
                .and_then(Value::as_f64)
                .unwrap_or(f64::MAX);
            let b = right
                .get("_distance")
                .and_then(Value::as_f64)
                .unwrap_or(f64::MAX);
            a.partial_cmp(&b)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| {
                    left.get("_id")
                        .map(Value::to_string)
                        .unwrap_or_default()
                        .cmp(&right.get("_id").map(Value::to_string).unwrap_or_default())
                })
        });
        let mut seen = HashSet::new();
        rows.retain(|row| {
            seen.insert(
                row.get("_id")
                    .map(Value::to_string)
                    .unwrap_or_else(|| row.to_string()),
            )
        });
        let limit = spec
            .get("limit")
            .and_then(Value::as_u64)
            .unwrap_or(10)
            .clamp(1, 1000) as usize;
        rows.truncate(limit);
        if tail.is_empty() {
            return Ok(rows);
        }
        let host = ShardedAggregateHost { collection: self };
        crate::aggregate::run_with_host(rows, tail, crate::aggregate::max_docs(), Some(&host))
    }

    fn aggregate_search_meta_stage(&self, spec: &Value, tail: &[Value]) -> Result<Vec<Value>> {
        // Exact per-shard scan. The previous implementation counted documents
        // from a `limit(1000)` page per shard, so a >1000-match result was
        // undercounted and flagged `capped` with an empty `facets` object.
        let scans = self.fan_out_index("$searchMeta", |collection| {
            let rtxn = collection.env().read_txn()?;
            let scan = crate::search_compat::search_meta_scan_in(collection, &rtxn, spec)?;
            rtxn.commit()?;
            Ok(scan)
        })?;
        let mut merged = crate::search_compat::SearchMetaScan::default();
        for scan in scans {
            // `_id` routing is a pure function of the id, so shard match sets
            // are disjoint and the per-shard exact counts add up. This is
            // asserted by `sharded_search_meta_counts_every_match_exactly`.
            merged.merge(scan);
        }
        let value = merged.to_value();
        if tail.is_empty() {
            return Ok(vec![value]);
        }
        let host = ShardedAggregateHost { collection: self };
        crate::aggregate::run_with_host(
            vec![value],
            tail,
            crate::aggregate::max_docs(),
            Some(&host),
        )
    }

    fn aggregate_routed(&self, ids: &[String], pipeline: &[Value]) -> Result<Vec<Value>> {
        let mut by_shard: BTreeMap<usize, Vec<String>> = BTreeMap::new();
        for id in ids {
            by_shard
                .entry(self.shard_for(id))
                .or_default()
                .push(id.clone());
        }
        let mut docs = Vec::new();
        for (shard, shard_ids) in by_shard {
            crate::memory::check("sharded_aggregate_routed")?;
            let collection = self.collection(shard)?;
            for id in shard_ids {
                // Exact `_id` lookups use the primary-key fast path; `$in`
                // would fall back to a shard scan for every routed id.
                let query = FindQuery {
                    filter: json!({"_id": id}),
                    limit: Some(1),
                    ..Default::default()
                };
                let mut rows = collection.find(&query)?;
                crate::memory::check_estimate(
                    "sharded_aggregate_routed",
                    (rows.len() as u64).saturating_mul(4096),
                )?;
                docs.append(&mut rows);
            }
        }
        let host = ShardedAggregateHost { collection: self };
        crate::aggregate::run_with_host(docs, pipeline, crate::aggregate::max_docs(), Some(&host))
    }

    fn aggregate_filtered_grouped(
        &self,
        filter: &Value,
        group: &Value,
        sort: &[(String, i32)],
        skip: usize,
        limit: Option<usize>,
    ) -> Result<Vec<Value>> {
        // Page each shard with the same `_id` keyset used by the native path.
        // `find` receives the group projection, so columnar reads can decode
        // only the required fields instead of materializing every document.
        const PAGE: usize = 65536;
        let projection = projection_for_group(group);
        let mut builder = crate::aggregate::GroupBuilder::new(group)?;
        let mut seen = 0usize;
        for shard in 0..self.stores.len() {
            let mut after: Option<Value> = None;
            loop {
                let rows =
                    self.find_id_page(shard, filter, after.as_ref(), PAGE, Some(&projection))?;
                if rows.is_empty() {
                    break;
                }
                after = rows.last().and_then(|row| row.get("_id").cloned());
                for doc in rows {
                    builder.update(doc)?;
                    seen += 1;
                    if seen.is_multiple_of(4096) {
                        crate::memory::check("sharded_filtered_group")?;
                    }
                }
            }
        }
        let mut rows = builder.finish()?;
        if !sort.is_empty() {
            rows.sort_by(|left, right| crate::collection::compare_docs(left, right, sort));
        }
        let skip = skip.min(rows.len());
        rows.drain(..skip);
        if let Some(limit) = limit {
            rows.truncate(limit);
        }
        Ok(rows)
    }

    /// Executes a group whose accumulators have native partial state by
    /// feeding every shard through a k-way `_id` ordered stream. Only the
    /// accumulator state is retained, never a per-document envelope.
    fn aggregate_native_sidecar(
        &self,
        group: &Value,
        sort: &[(String, i32)],
        skip: usize,
        limit: Option<usize>,
    ) -> Result<Vec<Value>> {
        use crate::aggregate::{finish_native_state, merge_native_states, NativeGroupState};
        let field_specs = native_group_field_specs(group)?;
        let mut merged: BTreeMap<String, NativeGroupState> = BTreeMap::new();
        for collection in &self.collections {
            let Some(states) = crate::columnar::read_native_group_states(
                collection.env(),
                collection.name(),
                group,
            )?
            else {
                return Err(Error::GroupSidecarNotMaterialized(
                    "native group sidecar missing or unreadable".into(),
                ));
            };
            for state in states {
                let key = serde_json::to_string(&state.id)?;
                if let Some(existing) = merged.get_mut(&key) {
                    if existing.fields.len() != state.fields.len() {
                        return Err(Error::Query(
                            "native group sidecar field count mismatch".into(),
                        ));
                    }
                    for ((field, left), (right_field, right)) in
                        existing.fields.iter_mut().zip(state.fields)
                    {
                        if field != &right_field {
                            return Err(Error::Query("native group sidecar field mismatch".into()));
                        }
                        let (op, arg) = field_specs
                            .get(field)
                            .ok_or_else(|| Error::Query("native group field missing".into()))?;
                        merge_native_states(op, arg, left, right)?;
                    }
                } else {
                    merged.insert(key, state);
                }
            }
        }
        let mut rows = Vec::with_capacity(merged.len());
        for state in merged.into_values() {
            let mut row = Map::new();
            row.insert("_id".into(), state.id);
            for (field, value) in state.fields {
                let (op, arg) = field_specs
                    .get(&field)
                    .ok_or_else(|| Error::Query("native group field missing".into()))?;
                row.insert(field, finish_native_state(op, arg, value)?);
            }
            rows.push(Value::Object(row));
        }
        if !sort.is_empty() {
            rows.sort_by(|left, right| crate::collection::compare_docs(left, right, sort));
        }
        let skip = skip.min(rows.len());
        rows.drain(..skip);
        if let Some(limit) = limit {
            rows.truncate(limit);
        }
        Ok(rows)
    }

    fn aggregate_native_grouped(
        &self,
        filter: &Value,
        group: &Value,
        sort: &[(String, i32)],
        skip: usize,
        limit: Option<usize>,
    ) -> Result<Vec<Value>> {
        if crate::columnar::filter_is_empty(filter) {
            let mut ready = true;
            let mut missing = 0usize;
            for collection in &self.collections {
                if crate::columnar::collection_has_open_buckets_for_env(
                    collection.env(),
                    collection.name(),
                )? {
                    ready = false;
                    break;
                }
                if !crate::columnar::group_sidecar_ready(collection.env(), collection.name(), group)
                {
                    ready = false;
                    crate::columnar::start_group_sidecar(
                        collection.env(),
                        collection.name(),
                        group,
                    )?;
                    missing += 1;
                }
            }
            if !ready {
                if missing > 0 {
                    return Err(Error::GroupSidecarNotMaterialized(format!(
                        "for {missing} shard(s); native group sidecar build started; retry when ready, or use a filtered `$match` for the streaming fallback"
                    )));
                }
            } else {
                return self.aggregate_native_sidecar(group, sort, skip, limit);
            }
        }

        use std::collections::VecDeque;
        const PAGE: usize = 65536;

        let projection = projection_for_group(group);
        let mut builder = crate::aggregate::GroupBuilder::new(group)?;
        let mut cursors: Vec<(usize, Option<Value>, VecDeque<Value>, bool)> = Vec::new();
        for shard in 0..self.stores.len() {
            let rows = self.find_id_page(shard, filter, None, PAGE, Some(&projection))?;
            let done = rows.is_empty();
            cursors.push((shard, None, VecDeque::from(rows), done));
        }
        let mut seen = 0usize;
        loop {
            let mut best: Option<usize> = None;
            for index in 0..cursors.len() {
                let Some(doc) = cursors[index].2.front() else {
                    continue;
                };
                if best.is_none_or(|current| {
                    compare_id_values(
                        doc.get("_id"),
                        cursors[current].2.front().and_then(|row| row.get("_id")),
                    )
                    .is_lt()
                }) {
                    best = Some(index);
                }
            }
            let Some(index) = best else { break };
            let doc = cursors[index]
                .2
                .pop_front()
                .expect("cursor was selected from a non-empty front");
            let id = doc.get("_id").cloned().unwrap_or(Value::Null);
            builder.update(doc)?;
            seen += 1;
            if seen.is_multiple_of(4096) {
                crate::memory::check("sharded_native_group")?;
            }
            if cursors[index].2.is_empty() && !cursors[index].3 {
                let rows = self.find_id_page(index, filter, Some(&id), PAGE, Some(&projection))?;
                if rows.is_empty() {
                    cursors[index].3 = true;
                } else {
                    cursors[index].2 = VecDeque::from(rows);
                    cursors[index].1 = Some(id);
                }
            }
        }
        let mut rows = builder.finish()?;
        if !sort.is_empty() {
            rows.sort_by(|left, right| crate::collection::compare_docs(left, right, sort));
        }
        let skip = skip.min(rows.len());
        rows.drain(..skip);
        if let Some(limit) = limit {
            rows.truncate(limit);
        }
        Ok(rows)
    }

    fn find_id_page(
        &self,
        shard: usize,
        filter: &Value,
        after: Option<&Value>,
        limit: usize,
        projection: Option<&Value>,
    ) -> Result<Vec<Value>> {
        let query_filter = match after {
            Some(after) => {
                let after = json!({"_id": {"$gt": after}});
                if crate::columnar::filter_is_empty(filter) {
                    after
                } else {
                    json!({"$and": [filter, after]})
                }
            }
            None => filter.clone(),
        };
        self.collection(shard)?.find_projected_page(&FindQuery {
            filter: query_filter,
            projection: projection.cloned(),
            sort: vec![("_id".to_string(), 1)],
            limit: Some(limit),
            ..Default::default()
        })
    }

    fn aggregate_grouped(
        &self,
        filter: &Value,
        group: &Value,
        sort: &[(String, i32)],
        skip: usize,
        limit: Option<usize>,
    ) -> Result<Vec<Value>> {
        let ops = group_accumulator_names(group)?;
        if let Some(op) = ops.iter().find(|op| is_unbounded_group_accumulator(op)) {
            return Err(Error::ShardedUnsupported {
                operation: op.clone(),
                reason: "exact multi-shard result cardinality is O(number of input values); this accumulator is lane D, not a bounded-memory lane C measurement".into(),
            });
        }
        if !crate::columnar::filter_is_empty(filter) {
            let shards: Vec<(&heed::Env, &str)> = self
                .collections
                .iter()
                .map(|collection| (collection.env(), collection.name()))
                .collect();
            if let Some(mut rows) =
                crate::columnar::filtered_group_across_shards(&shards, group, filter)?
            {
                if !sort.is_empty() {
                    rows.sort_by(|left, right| crate::collection::compare_docs(left, right, sort));
                }
                let skip = skip.min(rows.len());
                rows.drain(..skip);
                if let Some(limit) = limit {
                    rows.truncate(limit);
                }
                return Ok(rows);
            }
        }
        if ops.iter().any(|op| is_native_group_accumulator(op)) {
            return self.aggregate_native_grouped(filter, group, sort, skip, limit);
        }
        if !crate::columnar::filter_is_empty(filter)
            && !self.collections.iter().all(|collection| {
                crate::columnar::filtered_group_sidecar_ready(
                    collection.env(),
                    collection.name(),
                    group,
                    filter,
                )
            })
        {
            return self.aggregate_filtered_grouped(filter, group, sort, skip, limit);
        }
        let (partial, plans) = build_group_plan(group)?;
        let has_generic = plans
            .iter()
            .any(|plan| matches!(plan.merge, GroupMerge::Generic { .. }));
        let mut partial_pipeline = Vec::new();
        if filter.as_object().is_some_and(|object| !object.is_empty()) {
            partial_pipeline.push(json!({"$match": filter}));
        }
        partial_pipeline.push(json!({"$group": partial}));

        if !has_generic
            && crate::columnar::filter_is_empty(filter)
            && std::env::var("NONODB_AGGREGATE_ALLOW_SCAN").ok().as_deref() != Some("1")
        {
            let mut missing = 0usize;
            let mut status = None;
            for collection in &self.collections {
                if crate::columnar::collection_has_open_rows_for_env(
                    collection.env(),
                    collection.name(),
                )? {
                    return Err(Error::GroupSidecarNotMaterialized(format!(
                        "collection `{}` has open/unsealed rows; seal them before the sidecar can serve `$group`, or set NONODB_AGGREGATE_ALLOW_SCAN=1 for an explicit general scan",
                        collection.name()
                    )));
                }
                let ready = crate::columnar::group_sidecar_ready(
                    collection.env(),
                    collection.name(),
                    &partial,
                );
                if !ready {
                    if status.is_none() {
                        status = Some(collection.store_id());
                    }
                    crate::columnar::start_group_sidecar(
                        collection.env(),
                        collection.name(),
                        &partial,
                    )?;
                    missing += 1;
                }
            }
            if missing > 0 {
                return Err(Error::GroupSidecarNotMaterialized(format!(
                    "for {missing} shard(s); background build started (first shard {}); retry when `group_sidecar_status` reports ready, or set NONODB_AGGREGATE_ALLOW_SCAN=1 for explicit general fallback",
                    status.unwrap_or(0)
                )));
            }
        }

        let mut merged: BTreeMap<String, Value> = BTreeMap::new();
        // Bound concurrency so several group scans cannot exhaust the shared
        // host memory budget. Four is a good default for an 8-core host; the
        // persistent collection handles remove the per-shard open cost.
        let width = std::env::var("SHARD_AGG_PARALLELISM")
            .ok()
            .and_then(|value| value.parse::<usize>().ok())
            .filter(|value| *value > 0)
            .unwrap_or(4)
            .min(self.collections.len());
        for batch in (0..self.collections.len()).step_by(width) {
            let end = (batch + width).min(self.collections.len());
            crate::memory::check("sharded_aggregate")?;
            let parts =
                std::thread::scope(|scope| {
                    let mut handles = Vec::with_capacity(end - batch);
                    for collection in &self.collections[batch..end] {
                        let pipeline = &partial_pipeline;
                        handles.push(scope.spawn(move || -> Result<Vec<Value>> {
                            collection.aggregate(pipeline)
                        }));
                    }
                    handles
                        .into_iter()
                        .map(|handle| {
                            handle.join().unwrap_or_else(|_| {
                                Err(Error::Query("sharded aggregate worker panicked".into()))
                            })
                        })
                        .collect::<Vec<_>>()
                });
            for part in parts {
                let rows = part?;
                crate::memory::check_estimate(
                    "sharded_aggregate",
                    (rows.len() as u64).saturating_mul(4096),
                )?;
                for row in rows {
                    let Some(object) = row.as_object() else {
                        return Err(Error::Query(
                            "group stage returned a non-object result".into(),
                        ));
                    };
                    let key = serde_json::to_string(object.get("_id").unwrap_or(&Value::Null))?;
                    if let Some(existing) = merged.get_mut(&key) {
                        merge_group_row(existing, object, &plans)?;
                    } else {
                        merged.insert(key, row);
                    }
                }
            }
        }
        let mut rows: Vec<Value> = merged.into_values().collect();
        for row in &mut rows {
            finalize_group_row(row, &plans)?;
        }
        if !sort.is_empty() {
            rows.sort_by(|left, right| crate::collection::compare_docs(left, right, sort));
        }
        let skip = skip.min(rows.len());
        rows.drain(..skip);
        if let Some(limit) = limit {
            rows.truncate(limit);
        }
        Ok(rows)
    }

    pub fn update(&self, filter: &Value, update: &Value, multi: bool) -> Result<usize> {
        if let Some(id) = direct_id(filter) {
            if self.replication.is_none() {
                return self
                    .collection(self.shard_for(&id))?
                    .update(filter, update, multi);
            }
            let shard = self.shard_for(&id);
            let store = &self.stores[shard];
            let mut wtxn = store.write_txn()?;
            let collection = store.collection_in(&mut wtxn, &self.catalog.collection)?;
            let before = self.document_after(&collection, &wtxn, &id)?;
            let modified = collection.update_txn(&mut wtxn, filter, update, multi)?;
            if modified > 0 {
                let after = self.document_after(&collection, &wtxn, &id)?;
                self.append_changes(
                    store,
                    &mut wtxn,
                    vec![crate::shard_replication::document_change(
                        &self.catalog.collection,
                        "update",
                        &id,
                        before,
                        after,
                    )],
                )?;
            }
            wtxn.commit()?;
            return Ok(modified);
        }
        if !multi {
            return Err(Error::ShardedUnsupported {
                operation: "update".into(),
                reason: "without exact `_id` touches multiple shards (multi=false)".into(),
            });
        }
        let mut total = 0usize;
        let mut committed_shards = Vec::new();
        let mut failed_shards = Vec::new();
        let mut first_error = None;
        for (shard, collection) in self.collections.iter().enumerate() {
            if shard_write_failpoint(shard) == Some(ShardWriteFailure::BeforeCommit) {
                let error = Error::Query(format!(
                    "injected update failure before commit on shard {shard} (test failpoint)"
                ));
                if first_error.is_none() {
                    first_error = Some(error);
                }
                failed_shards.push(ShardFailure::new(
                    shard as u32,
                    "invalid_query",
                    "injected update failure before commit (test failpoint)",
                ));
                continue;
            }
            match collection.update(filter, update, true) {
                Ok(changed) => {
                    if shard_write_failpoint(shard) == Some(ShardWriteFailure::AfterCommit) {
                        if first_error.is_none() {
                            first_error = Some(Error::Query(format!(
                                "injected update failure after commit on shard {shard} (test failpoint)"
                            )));
                        }
                        failed_shards.push(ShardFailure::new(
                            shard as u32,
                            "invalid_query",
                            "injected update failure after commit (test failpoint)",
                        ));
                        continue;
                    }
                    total = total.saturating_add(changed);
                    committed_shards.push(shard as u32);
                }
                Err(error) => {
                    let code = error.code().to_string();
                    let message = error.to_string();
                    if first_error.is_none() {
                        first_error = Some(error);
                    }
                    failed_shards.push(ShardFailure::new(shard as u32, code, message));
                }
            }
        }
        if !failed_shards.is_empty() {
            if committed_shards.is_empty() {
                return Err(first_error.unwrap_or_else(|| {
                    Error::Query("shard update failed without a committed shard".into())
                }));
            }
            return Err(Error::PartialCommit {
                operation: "update".into(),
                catalog_version: self.catalog.version,
                committed_shards,
                failed_shards,
                retry_safe: false,
                retry_hint:
                    "retry is not idempotent for a non-$set update; inspect committed shards first"
                        .into(),
            });
        }
        Ok(total)
    }

    pub fn delete(&self, filter: &Value, multi: bool) -> Result<usize> {
        if let Some(id) = direct_id(filter) {
            if self.replication.is_none() {
                return self.collection(self.shard_for(&id))?.delete(filter, multi);
            }
            let shard = self.shard_for(&id);
            let store = &self.stores[shard];
            let mut wtxn = store.write_txn()?;
            let collection = store.collection_in(&mut wtxn, &self.catalog.collection)?;
            let before = self.document_after(&collection, &wtxn, &id)?;
            let deleted = collection.delete_txn(&mut wtxn, filter, multi)?;
            if deleted > 0 {
                self.append_changes(
                    store,
                    &mut wtxn,
                    vec![crate::shard_replication::document_change(
                        &self.catalog.collection,
                        "delete",
                        &id,
                        before,
                        None,
                    )],
                )?;
            }
            wtxn.commit()?;
            return Ok(deleted);
        }
        if !multi {
            return Err(Error::ShardedUnsupported {
                operation: "delete".into(),
                reason: "without exact `_id` touches multiple shards (multi=false)".into(),
            });
        }
        let mut total = 0usize;
        let mut committed_shards = Vec::new();
        let mut failed_shards = Vec::new();
        let mut first_error = None;
        for (shard, collection) in self.collections.iter().enumerate() {
            if shard_write_failpoint(shard) == Some(ShardWriteFailure::BeforeCommit) {
                let error = Error::Query(format!(
                    "injected delete failure before commit on shard {shard} (test failpoint)"
                ));
                if first_error.is_none() {
                    first_error = Some(error);
                }
                failed_shards.push(ShardFailure::new(
                    shard as u32,
                    "invalid_query",
                    "injected delete failure before commit (test failpoint)",
                ));
                continue;
            }
            match collection.delete(filter, true) {
                Ok(deleted) => {
                    if shard_write_failpoint(shard) == Some(ShardWriteFailure::AfterCommit) {
                        if first_error.is_none() {
                            first_error = Some(Error::Query(format!(
                                "injected delete failure after commit on shard {shard} (test failpoint)"
                            )));
                        }
                        failed_shards.push(ShardFailure::new(
                            shard as u32,
                            "invalid_query",
                            "injected delete failure after commit (test failpoint)",
                        ));
                        continue;
                    }
                    total = total.saturating_add(deleted);
                    committed_shards.push(shard as u32);
                }
                Err(error) => {
                    let code = error.code().to_string();
                    let message = error.to_string();
                    if first_error.is_none() {
                        first_error = Some(error);
                    }
                    failed_shards.push(ShardFailure::new(shard as u32, code, message));
                }
            }
        }
        if !failed_shards.is_empty() {
            if committed_shards.is_empty() {
                return Err(first_error.unwrap_or_else(|| {
                    Error::Query("shard delete failed without a committed shard".into())
                }));
            }
            return Err(Error::PartialCommit {
                operation: "delete".into(),
                catalog_version: self.catalog.version,
                committed_shards,
                failed_shards,
                retry_safe: true,
                retry_hint: "safe to retry: committed shards no longer match the filter".into(),
            });
        }
        Ok(total)
    }

    /// Runs one index mutation/read on every shard and reports a typed partial
    /// failure that names the failed shard indexes instead of returning success
    /// for the shards that happened to work.
    fn fan_out_index<T>(
        &self,
        operation: &str,
        mut action: impl FnMut(&crate::Collection<'static>) -> Result<T>,
    ) -> Result<Vec<T>> {
        let mut values = Vec::with_capacity(self.collections.len());
        let mut failures = Vec::new();
        for (shard, collection) in self.collections.iter().enumerate() {
            let _scope = crate::progress::shard_scope(shard);
            if let Some(error) = index_injected_failure(operation, shard) {
                failures.push(format!("shard {shard}: {error}"));
                continue;
            }
            match action(collection) {
                Ok(value) => values.push(value),
                Err(error) => failures.push(format!("shard {shard}: {error}")),
            }
        }
        if !failures.is_empty() {
            return Err(shard_partial_failure(operation, &failures));
        }
        Ok(values)
    }

    /// Creates one index kind on every shard that does not already have it.
    ///
    /// Shards that already carried the index before this call are never rolled
    /// back. If a later shard fails, copies created by this call are removed
    /// with `rollback`; a rollback failure is reported instead of pretending
    /// the shards are consistent again.
    fn fan_out_index_create(
        &self,
        operation: &str,
        present: impl Fn(&crate::Collection<'static>) -> Result<bool>,
        create: impl Fn(&crate::Collection<'static>) -> Result<()>,
        rollback: impl Fn(&crate::Collection<'static>) -> Result<bool>,
    ) -> Result<()> {
        let mut already = Vec::with_capacity(self.collections.len());
        for (shard, collection) in self.collections.iter().enumerate() {
            let _scope = crate::progress::shard_scope(shard);
            match present(collection) {
                Ok(exists) => already.push(exists),
                Err(error) => {
                    return Err(shard_partial_failure(
                        operation,
                        &[format!("shard {shard}: {error}")],
                    ))
                }
            }
        }
        let mut created = Vec::new();
        for (shard, exists) in already.iter().enumerate() {
            if *exists {
                continue;
            }
            let _scope = crate::progress::shard_scope(shard);
            let outcome = match index_injected_failure(operation, shard) {
                Some(error) => Err(error),
                None => create(&self.collections[shard]),
            };
            match outcome {
                Ok(()) => created.push(shard),
                Err(error) => {
                    let mut rollback_failures = Vec::new();
                    for &done in &created {
                        let _scope = crate::progress::shard_scope(done);
                        match rollback(&self.collections[done]) {
                            Ok(_) => {}
                            Err(rollback_error) => {
                                rollback_failures.push(format!("shard {done}: {rollback_error}"))
                            }
                        }
                    }
                    let mut reason = format!("partial failure on shard {shard}: {error}");
                    if !created.is_empty() {
                        if rollback_failures.is_empty() {
                            reason.push_str(&format!(
                                "; rolled back copies created by this call on shard(s) {created:?}"
                            ));
                        } else {
                            reason.push_str(&format!(
                                "; rollback failed on {}",
                                rollback_failures.join("; ")
                            ));
                        }
                    }
                    return Err(Error::ShardedUnsupported {
                        operation: operation.into(),
                        reason,
                    });
                }
            }
        }
        Ok(())
    }

    pub fn create_text_index(&self, field: &str) -> Result<()> {
        self.fan_out_index_create(
            "create_text_index",
            |collection| {
                Ok(collection
                    .list_text_indexes()?
                    .iter()
                    .any(|name| name == field))
            },
            |collection| collection.create_text_index(field),
            |collection| collection.drop_text_index(field),
        )
    }

    pub fn drop_text_index(&self, field: &str) -> Result<bool> {
        let dropped = self.fan_out_index("drop_text_index", |collection| {
            collection.drop_text_index(field)
        })?;
        Ok(dropped.into_iter().any(|value| value))
    }

    pub fn list_text_indexes(&self) -> Result<Vec<String>> {
        let mut names: Vec<String> = Vec::new();
        for collection in &self.collections {
            for name in collection.list_text_indexes()? {
                if !names.contains(&name) {
                    names.push(name);
                }
            }
        }
        names.sort();
        Ok(names)
    }

    pub fn create_fuzzy_index(&self, field: &str) -> Result<()> {
        self.fan_out_index_create(
            "create_fuzzy_index",
            |collection| {
                Ok(collection
                    .list_fuzzy_indexes()?
                    .iter()
                    .any(|name| name == field))
            },
            |collection| collection.create_fuzzy_index(field),
            |collection| collection.drop_fuzzy_index(field),
        )
    }

    pub fn drop_fuzzy_index(&self, field: &str) -> Result<bool> {
        let dropped = self.fan_out_index("drop_fuzzy_index", |collection| {
            collection.drop_fuzzy_index(field)
        })?;
        Ok(dropped.into_iter().any(|value| value))
    }

    pub fn list_fuzzy_indexes(&self) -> Result<Vec<String>> {
        let mut names: Vec<String> = Vec::new();
        for collection in &self.collections {
            for name in collection.list_fuzzy_indexes()? {
                if !names.contains(&name) {
                    names.push(name);
                }
            }
        }
        names.sort();
        Ok(names)
    }

    pub fn create_vector_index(
        &self,
        field: &str,
        dims: usize,
        metric: VectorMetric,
    ) -> Result<()> {
        self.fan_out_index_create(
            "create_vector_index",
            |collection| {
                Ok(collection
                    .list_vector_indexes()?
                    .iter()
                    .any(|def| def.field == field))
            },
            |collection| collection.create_vector_index(field, dims, metric),
            |collection| collection.drop_vector_index(field),
        )
    }

    pub fn drop_vector_index(&self, field: &str) -> Result<bool> {
        let dropped = self.fan_out_index("drop_vector_index", |collection| {
            collection.drop_vector_index(field)
        })?;
        Ok(dropped.into_iter().any(|value| value))
    }

    pub fn list_vector_indexes(&self) -> Result<Vec<VectorDef>> {
        let mut defs: Vec<VectorDef> = Vec::new();
        for collection in &self.collections {
            for def in collection.list_vector_indexes()? {
                if !defs.iter().any(|existing| existing.field == def.field) {
                    defs.push(def);
                }
            }
        }
        defs.sort_by(|left, right| left.field.cmp(&right.field));
        Ok(defs)
    }

    pub fn create_search_index(&self, def: &SearchIndexDef) -> Result<()> {
        let kind = def.kind;
        let name = def.name.clone();
        self.fan_out_index_create(
            "create_search_index",
            |collection| has_search_index(collection, kind, &name),
            |collection| collection.create_search_index(def),
            |collection| collection.drop_search_index(kind, &name),
        )
    }

    /// Drops one search index from every shard. A shard failure is reported
    /// with the failed shard ids; the drop already applied on other shards is
    /// left in place and a rerun finishes the job.
    pub fn drop_search_index(&self, kind: SearchKind, name: &str) -> Result<bool> {
        let dropped = self.fan_out_index("drop_search_index", |collection| {
            collection.drop_search_index(kind, name)
        })?;
        Ok(dropped.into_iter().any(|value| value))
    }

    pub fn search(
        &self,
        field: &str,
        query: &str,
        filter: &Value,
        skip: usize,
        limit: Option<usize>,
    ) -> Result<Vec<Value>> {
        let take = limit.map(|value| skip.saturating_add(value));
        let mut rows = Vec::new();
        for page in self.fan_out_index("search", |collection| {
            let take = shard_fetch_depth(collection, take)?;
            collection.search(field, query, filter, 0, take)
        })? {
            rows.extend(page);
        }
        rows.sort_by(|left, right| {
            let a = left.get("_score").and_then(Value::as_f64).unwrap_or(0.0);
            let b = right.get("_score").and_then(Value::as_f64).unwrap_or(0.0);
            b.partial_cmp(&a)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| {
                    left.get("_id")
                        .map(Value::to_string)
                        .unwrap_or_default()
                        .cmp(&right.get("_id").map(Value::to_string).unwrap_or_default())
                })
        });
        let mut seen = HashSet::new();
        rows.retain(|row| {
            seen.insert(
                row.get("_id")
                    .map(Value::to_string)
                    .unwrap_or_else(|| row.to_string()),
            )
        });
        let skip = skip.min(rows.len());
        rows.drain(..skip);
        if let Some(limit) = limit {
            rows.truncate(limit);
        }
        Ok(rows)
    }

    pub fn fuzzy_search(
        &self,
        field: &str,
        query: &str,
        max_distance: usize,
        filter: &Value,
        limit: Option<usize>,
    ) -> Result<Vec<Value>> {
        let mut rows = Vec::new();
        for page in self.fan_out_index("fuzzy_search", |collection| {
            let limit = shard_fetch_depth(collection, limit)?;
            collection.fuzzy_search(field, query, max_distance, filter, limit)
        })? {
            rows.extend(page);
        }
        rows.sort_by(|left, right| {
            let a = left
                .get("_distance")
                .and_then(Value::as_f64)
                .unwrap_or(f64::MAX);
            let b = right
                .get("_distance")
                .and_then(Value::as_f64)
                .unwrap_or(f64::MAX);
            a.partial_cmp(&b)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| {
                    left.get("_id")
                        .map(Value::to_string)
                        .unwrap_or_default()
                        .cmp(&right.get("_id").map(Value::to_string).unwrap_or_default())
                })
        });
        let mut seen = HashSet::new();
        rows.retain(|row| {
            seen.insert(
                row.get("_id")
                    .map(Value::to_string)
                    .unwrap_or_else(|| row.to_string()),
            )
        });
        if let Some(limit) = limit {
            rows.truncate(limit);
        }
        Ok(rows)
    }

    pub fn vector_search(
        &self,
        field: &str,
        query: &[f32],
        filter: &Value,
        skip: usize,
        limit: Option<usize>,
    ) -> Result<Vec<Value>> {
        let take = limit.map(|value| skip.saturating_add(value));
        let mut rows = Vec::new();
        for page in self.fan_out_index("vector_search", |collection| {
            let take = shard_fetch_depth(collection, take)?;
            collection.vector_search(field, query, filter, 0, take)
        })? {
            rows.extend(page);
        }
        rows.sort_by(|left, right| {
            let a = left
                .get("_distance")
                .and_then(Value::as_f64)
                .unwrap_or(f64::MAX);
            let b = right
                .get("_distance")
                .and_then(Value::as_f64)
                .unwrap_or(f64::MAX);
            a.partial_cmp(&b)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| {
                    left.get("_id")
                        .map(Value::to_string)
                        .unwrap_or_default()
                        .cmp(&right.get("_id").map(Value::to_string).unwrap_or_default())
                })
        });
        let mut seen = HashSet::new();
        rows.retain(|row| {
            seen.insert(
                row.get("_id")
                    .map(Value::to_string)
                    .unwrap_or_else(|| row.to_string()),
            )
        });
        let skip = skip.min(rows.len());
        rows.drain(..skip);
        if let Some(limit) = limit {
            rows.truncate(limit);
        }
        Ok(rows)
    }

    pub fn hybrid_search(&self, options: HybridOptions) -> Result<Value> {
        let limit = options.limit;
        let mut merged = self.fan_out_index("hybrid_search", |collection| {
            collection.hybrid_search(options.clone())
        })?;
        let mut items = Vec::new();
        let mut edges = 0u64;
        let mut truncated = false;
        for value in &mut merged {
            if let Some(list) = value.get_mut("items").and_then(Value::as_array_mut) {
                items.append(list);
            }
            edges = edges.saturating_add(value.get("edges").and_then(Value::as_u64).unwrap_or(0));
            truncated |= value
                .get("truncated")
                .and_then(Value::as_bool)
                .unwrap_or(false);
        }
        // Hybrid items carry `id` (the graph node id), not `_id`.
        items.sort_by(|left, right| {
            let a = left.get("score").and_then(Value::as_f64).unwrap_or(0.0);
            let b = right.get("score").and_then(Value::as_f64).unwrap_or(0.0);
            b.partial_cmp(&a)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| {
                    let key = |row: &Value| {
                        row.get("id")
                            .or_else(|| row.get("_id"))
                            .map(Value::to_string)
                            .unwrap_or_else(|| row.to_string())
                    };
                    key(left).cmp(&key(right))
                })
        });
        let mut seen = HashSet::new();
        items.retain(|row| {
            seen.insert(
                row.get("id")
                    .or_else(|| row.get("_id"))
                    .map(Value::to_string)
                    .unwrap_or_else(|| row.to_string()),
            )
        });
        let nodes = items.len();
        items.truncate(limit);
        truncated |= items.len() == limit && nodes > limit;
        Ok(json!({
            "items": items,
            "nodes": nodes,
            "edges": edges,
            "truncated": truncated,
        }))
    }

    pub fn search_all(&self, request: &SearchAllRequest) -> Result<crate::SearchAllResponse> {
        let limit = request.limit.unwrap_or(10).min(crate::max_search_page());
        let mut per_shard = request.clone();
        per_shard.skip = 0;
        per_shard.limit = Some(request.skip.saturating_add(limit));
        let mut results = Vec::new();
        let mut sources: Vec<String> = Vec::new();
        let mut candidate_count = 0usize;
        let mut mode = request.mode;
        let mut rrf_k = 0usize;
        for out in self.fan_out_index("search_all", |collection| {
            let rtxn = collection.env().read_txn()?;
            let mut per_shard = per_shard.clone();
            per_shard.limit = shard_fetch_depth(collection, per_shard.limit)?;
            let out = collection.search_all_in(&rtxn, &per_shard)?;
            rtxn.commit()?;
            Ok(out)
        })? {
            mode = out.mode;
            rrf_k = out.rrf_k;
            candidate_count = candidate_count.saturating_add(out.candidate_count);
            for source in out.sources {
                if !sources.contains(&source) {
                    sources.push(source);
                }
            }
            results.extend(out.results);
        }
        results.sort_by(|left, right| {
            let a = left
                .get("_score")
                .and_then(Value::as_f64)
                .or_else(|| left.get("score").and_then(Value::as_f64))
                .unwrap_or(0.0);
            let b = right
                .get("_score")
                .and_then(Value::as_f64)
                .or_else(|| right.get("score").and_then(Value::as_f64))
                .unwrap_or(0.0);
            b.partial_cmp(&a)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| {
                    left.get("_id")
                        .map(Value::to_string)
                        .unwrap_or_default()
                        .cmp(&right.get("_id").map(Value::to_string).unwrap_or_default())
                })
        });
        let mut seen = HashSet::new();
        results.retain(|row| {
            let key = row
                .get("_id")
                .map(Value::to_string)
                .unwrap_or_else(|| row.to_string());
            seen.insert(key)
        });
        let skip = request.skip.min(results.len());
        results.drain(..skip);
        results.truncate(limit);
        sources.sort();
        Ok(crate::SearchAllResponse {
            results,
            mode,
            rrf_k,
            candidate_count,
            sources,
        })
    }

    /// Rebuilds every index of every shard, resuming after a restart.
    ///
    /// Progress is written after each shard, so a crash or a typed shard
    /// failure leaves a resumable marker instead of starting over. The marker
    /// is removed only when the last shard completes. A marker written for a
    /// different catalog version (or shard count) is rejected instead of being
    /// resumed against a changed index definition.
    pub fn reindex(&self) -> Result<Value> {
        let shard_count = self.collections.len();
        let catalog_version = self.catalog.version;
        let mut progress = self
            .read_reindex_progress()?
            .unwrap_or_else(|| ShardReindexProgress {
                schema: REINDEX_PROGRESS_SCHEMA,
                shards: shard_count,
                completed: Vec::new(),
                per_shard: Vec::new(),
                reindexed: 0,
                catalog_version: None,
            });
        if progress.shards != shard_count {
            return Err(Error::ShardedUnsupported {
                operation: "reindex".into(),
                reason: format!(
                    "resume marker describes {} shards but the catalog has {shard_count}; clear {} to rebuild",
                    progress.shards,
                    self.reindex_progress_path().display()
                ),
            });
        }
        match progress.catalog_version {
            Some(marker_version) if marker_version != catalog_version => {
                return Err(Error::ShardedUnsupported {
                    operation: "reindex".into(),
                    reason: format!(
                        "stale resume marker: written for catalog version {marker_version} but the catalog is now {catalog_version}; index definitions may have changed, clear {} to rebuild",
                        self.reindex_progress_path().display()
                    ),
                });
            }
            None => progress.catalog_version = Some(catalog_version),
            Some(_) => {}
        }
        let completed_before_start = progress.completed.len();
        let resumed = completed_before_start > 0;
        let stop_after = reindex_stop_after();
        let fail_shard = reindex_fail_shard();
        let mut completed_this_run = 0usize;
        for (shard, collection) in self.collections.iter().enumerate() {
            if progress.completed.contains(&shard) {
                continue;
            }
            let _scope = crate::progress::shard_scope(shard);
            let started = std::time::Instant::now();
            let outcome = self.observe_shard(shard, || {
                if fail_shard == Some(shard) {
                    Err(Error::Query(format!(
                        "injected reindex failure on shard {shard} (test failpoint)"
                    )))
                } else {
                    collection.reindex()
                }
            });
            let report = match outcome {
                Ok(report) => report,
                Err(error) => {
                    // Persist what already finished so the next call resumes.
                    self.write_reindex_progress(&progress)?;
                    return Err(Error::ShardedUnsupported {
                        operation: "reindex".into(),
                        reason: format!(
                            "partial failure on shard {shard}: {error}; {} of {shard_count} shards complete, rerun reindex to resume",
                            progress.completed.len()
                        ),
                    });
                }
            };
            let reindexed = report.secondary.len()
                + report.text.len()
                + report.fuzzy.len()
                + report.vector.len();
            progress.reindexed = progress.reindexed.saturating_add(reindexed);
            progress.completed.push(shard);
            progress.per_shard.push(json!({
                "shard": shard,
                "status": "done",
                "reindexed": reindexed,
                "secondary": report.secondary,
                "text": report.text,
                "fuzzy": report.fuzzy,
                "vector": report.vector,
                "duration_ms": started.elapsed().as_millis() as u64,
            }));
            self.write_reindex_progress(&progress)?;
            completed_this_run += 1;
            if stop_after.is_some_and(|budget| completed_this_run >= budget) {
                return Err(Error::Query(format!(
                    "shard reindex stopped after shard {shard} (test failpoint); rerun reindex to resume"
                )));
            }
        }
        std::fs::remove_file(self.reindex_progress_path()).ok();
        Ok(json!({
            "reindexed": progress.reindexed,
            "shards": shard_count,
            "catalog_version": catalog_version,
            "resumed": resumed,
            "completed_before_start": completed_before_start,
            "per_shard": progress.per_shard,
        }))
    }

    fn reindex_progress_path(&self) -> PathBuf {
        self.root.join(REINDEX_PROGRESS_FILE)
    }

    fn read_reindex_progress(&self) -> Result<Option<ShardReindexProgress>> {
        let path = self.reindex_progress_path();
        let raw = match std::fs::read(&path) {
            Ok(raw) => raw,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.into()),
        };
        let progress: ShardReindexProgress = serde_json::from_slice(&raw).map_err(|error| {
            Error::Query(format!(
                "corrupt reindex progress {}: {error}",
                path.display()
            ))
        })?;
        if progress.schema != REINDEX_PROGRESS_SCHEMA {
            return Err(Error::Query(format!(
                "unsupported reindex progress schema {} in {}",
                progress.schema,
                path.display()
            )));
        }
        Ok(Some(progress))
    }

    fn write_reindex_progress(&self, progress: &ShardReindexProgress) -> Result<()> {
        let path = self.reindex_progress_path();
        let temporary = path.with_extension("json.tmp");
        let raw = serde_json::to_vec_pretty(progress)?;
        {
            let mut file = File::create(&temporary)?;
            file.write_all(&raw)?;
            file.sync_all()?;
        }
        std::fs::rename(&temporary, &path)?;
        Ok(())
    }

    /// Per-shard reindex progress marker, if a rebuild is in flight.
    pub fn reindex_progress(&self) -> Result<Option<Value>> {
        Ok(self.read_reindex_progress()?.map(|progress| {
            let mut per_shard = progress.per_shard.clone();
            for shard in 0..progress.shards {
                if !progress.completed.contains(&shard) {
                    per_shard.push(json!({
                        "shard": shard,
                        "status": "pending",
                        "reindexed": 0,
                        "secondary": [],
                        "text": [],
                        "fuzzy": [],
                        "vector": [],
                    }));
                }
            }
            per_shard.sort_by_key(|row| row.get("shard").and_then(Value::as_u64).unwrap_or(0));
            let sums = |key: &str| -> usize {
                per_shard
                    .iter()
                    .map(|row| row[key].as_array().map(|values| values.len()).unwrap_or(0))
                    .sum()
            };
            json!({
                "shards": progress.shards,
                "completed": progress.completed.len(),
                "reindexed": progress.reindexed,
                "catalog_version": progress.catalog_version,
                "per_index": {
                    "secondary": sums("secondary"),
                    "text": sums("text"),
                    "fuzzy": sums("fuzzy"),
                    "vector": sums("vector"),
                },
                "per_shard": per_shard,
            })
        }))
    }

    pub fn get_graph(&self) -> Result<Option<GraphDef>> {
        for collection in &self.collections {
            if let Some(mut def) = collection.get_graph()? {
                def.node_collection = self.catalog.name.clone();
                def.edge_collection = self.catalog.name.clone();
                return Ok(Some(def));
            }
        }
        Ok(None)
    }

    pub fn set_graph(&mut self, def: GraphDef) -> Result<Value> {
        let mut local = def.clone();
        local.node_collection = SHARD_COLLECTION.to_string();
        local.edge_collection = SHARD_COLLECTION.to_string();
        for collection in &self.collections {
            collection.set_graph(local.clone())?;
        }
        Ok(json!({"graph": def, "shards": self.shard_count()}))
    }

    pub fn drop_graph(&self) -> Result<Value> {
        let mut dropped = false;
        for collection in &self.collections {
            dropped |= collection.drop_graph()?;
        }
        Ok(json!({"dropped": dropped}))
    }

    pub fn reindex_graph(&self) -> Result<Value> {
        let mut total = 0usize;
        for collection in &self.collections {
            total = total.saturating_add(collection.reindex_graph()?);
        }
        Ok(json!({"reindexed": total}))
    }

    pub fn graph_traverse(&self, options: TraverseOptions) -> Result<Value> {
        self.fan_out_graph(|collection| collection.graph_traverse(options.clone()))
    }

    pub fn graph_shortest_path(&self, options: ShortestPathOptions) -> Result<Value> {
        self.fan_out_graph(|collection| collection.graph_shortest_path(options.clone()))
    }

    pub fn graph_all_shortest_paths(&self, options: AllShortestPathsOptions) -> Result<Value> {
        self.fan_out_graph(|collection| collection.graph_all_shortest_paths(options.clone()))
    }

    pub fn graph_match(&self, options: GraphMatchOptions) -> Result<Value> {
        self.fan_out_graph(|collection| collection.graph_match(options.clone()))
    }

    pub fn graph_algorithm(&self, options: GraphAlgorithmOptions) -> Result<Value> {
        self.fan_out_graph(|collection| collection.graph_algorithm(options.clone()))
    }

    pub fn graph_neighbors(&self, options: NeighborsOptions) -> Result<Value> {
        self.fan_out_graph(|collection| collection.graph_neighbors(options.clone()))
    }

    pub fn graph_rebuild_status(&self) -> Result<Value> {
        self.fan_out_graph(|collection| collection.graph_rebuild_status())
    }

    pub fn cancel_graph_rebuild(&self) -> Result<bool> {
        let mut cancelled = false;
        for collection in &self.collections {
            cancelled |= collection.cancel_graph_rebuild()?;
        }
        Ok(cancelled)
    }

    pub fn graph_cypher(&self, options: CypherOptions) -> Result<Value> {
        let (query, limit, skip, order) = split_global_cypher_window(&options.query);
        let mut per_shard = options;
        per_shard.query = query;
        let mut merged =
            self.fan_out_graph(|collection| collection.graph_cypher(per_shard.clone()))?;
        if let Some(rows) = merged.get_mut("rows").and_then(Value::as_array_mut) {
            if !order.is_empty() {
                rows.sort_by(|left, right| {
                    for (field, ascending) in &order {
                        let a = left.get(field).unwrap_or(&Value::Null);
                        let b = right.get(field).unwrap_or(&Value::Null);
                        let ordering = value_sort_key(a).cmp(&value_sort_key(b));
                        if ordering != std::cmp::Ordering::Equal {
                            return if *ascending {
                                ordering
                            } else {
                                ordering.reverse()
                            };
                        }
                    }
                    std::cmp::Ordering::Equal
                });
            }
            if let Some(skip) = skip {
                rows.drain(0..skip.min(rows.len()));
            }
            if let Some(limit) = limit {
                rows.truncate(limit);
            }
        }
        Ok(merged)
    }

    fn fan_out_graph(
        &self,
        run: impl Fn(&crate::Collection<'_>) -> Result<Value>,
    ) -> Result<Value> {
        let mut values = Vec::with_capacity(self.collections.len());
        for collection in &self.collections {
            values.push(run(collection)?);
        }
        Ok(merge_graph_values(values))
    }
}

fn unique_lookup_keys(values: &[Value]) -> usize {
    let mut seen = HashSet::with_capacity(values.len());
    for value in values {
        seen.insert(value.to_string());
    }
    seen.len()
}

fn accumulate_lookup_stats(total: &mut LookupStats, shard: &LookupStats) {
    total.index_entries_read = total
        .index_entries_read
        .saturating_add(shard.index_entries_read);
    total.documents_read = total.documents_read.saturating_add(shard.documents_read);
    total.bytes_read = total.bytes_read.saturating_add(shard.bytes_read);
}

/// Returns the document `_id`, assigning the same UUID v4 shape as the
/// single-collection insert path when it is absent.
fn ensure_doc_id(doc: &mut Value) -> Result<String> {
    if let Some(id) = doc.get("_id").and_then(Value::as_str) {
        return Ok(id.to_string());
    }
    if doc.get("_id").is_some() {
        return Err(Error::InvalidId);
    }
    let id = uuid::Uuid::new_v4().to_string();
    doc.as_object_mut()
        .ok_or_else(|| Error::Query("document must be an object".into()))?
        .insert("_id".into(), Value::String(id.clone()));
    Ok(id)
}

/// Clamps a per-shard fetch depth to the rows that shard can actually hold.
///
/// A global page may ask for `skip + limit` rows, but a shard can never return
/// more documents than it stores; clamping keeps the per-shard page inside the
/// search page budget without changing the merged result.
fn shard_fetch_depth(
    collection: &crate::Collection<'_>,
    requested: Option<usize>,
) -> Result<Option<usize>> {
    let Some(requested) = requested else {
        return Ok(None);
    };
    let documents = collection.count(&Value::Object(Map::new()))?;
    Ok(Some(requested.min(documents)))
}

/// Rows the tail of a leading `$search` pipeline needs from the fan-out.
///
/// A leading `$skip`/`$limit` is the only way a `$search` pipeline paginates,
/// so the fan-out must fetch `skip + limit` rows instead of the historical
/// hard 1000. Requests above the page budget fail loudly.
fn search_tail_depth(tail: &[Value]) -> Result<usize> {
    let budget = crate::max_search_page();
    let mut skip = 0usize;
    let mut limit = budget;
    for stage in tail {
        let Some(object) = stage.as_object() else {
            break;
        };
        if let Some(value) = object.get("$skip") {
            skip = value
                .as_u64()
                .ok_or_else(|| Error::Query("$skip must be a non-negative integer".into()))?
                as usize;
            continue;
        }
        if let Some(value) = object.get("$limit") {
            limit = value
                .as_u64()
                .ok_or_else(|| Error::Query("$limit must be a non-negative integer".into()))?
                as usize;
        }
        break;
    }
    let depth = skip.saturating_add(limit);
    if depth > budget {
        return Err(Error::Query(format!(
            "$search page skip {skip} + limit {limit} exceeds the {budget} row search page budget; narrow the page"
        )));
    }
    Ok(depth)
}

fn direct_id(filter: &Value) -> Option<String> {
    let object = filter.as_object()?;
    if object.len() != 1 {
        return None;
    }
    object.get("_id")?.as_str().map(str::to_string)
}

/// Exact string `_id` even when the filter has extra predicates. Safe for
/// routing: all documents with that `_id` live on one shard.
fn filter_id(filter: &Value) -> Option<String> {
    filter.as_object()?.get("_id")?.as_str().map(str::to_string)
}

/// Exact `_id` values that may match. A leading `$match` using one of these
/// forms can be routed without fanning out to every shard.
fn filter_ids(filter: &Value) -> Option<Vec<String>> {
    let id = filter.as_object()?.get("_id")?;
    if let Some(id) = id.as_str() {
        return Some(vec![id.to_string()]);
    }
    let values = id.as_object()?.get("$in")?.as_array()?;
    let ids: Vec<String> = values
        .iter()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect();
    if ids.is_empty() {
        None
    } else {
        Some(ids)
    }
}

fn stable_hash(value: &str) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for byte in value.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

#[derive(Debug, Clone)]
enum GroupMerge {
    Sum,
    Count,
    Min,
    Max,
    Avg {
        sum: String,
        count: String,
    },
    Generic {
        op: String,
        arg: Value,
        hidden: String,
    },
}

#[derive(Debug, Clone)]
struct GroupPlan {
    field: String,
    merge: GroupMerge,
}

fn merge_filter(doc: &Value, on: &[String]) -> Result<Value> {
    let object = doc
        .as_object()
        .ok_or_else(|| Error::Query("$merge source row must be an object".into()))?;
    let mut filter = Map::new();
    for field in on {
        let value = object
            .get(field)
            .cloned()
            .ok_or_else(|| Error::Query(format!("$merge source row lacks `{field}`")))?;
        filter.insert(field.clone(), value);
    }
    Ok(Value::Object(filter))
}

/// Deterministic k-way merge cursor over per-shard `_id` keyset pages.
///
/// Each shard keeps at most one page in memory. The cursor yields the same
/// global `_id` order as sorting the full materialized vector, but never holds
/// the full logical collection.
struct ShardPageCursor<'a> {
    sharded: &'a ShardedCollection,
    filter: Value,
    projection: Option<Value>,
    cursors: Vec<ShardPageCursorState>,
}

struct ShardPageCursorState {
    shard: usize,
    after: Option<Value>,
    rows: VecDeque<Value>,
    done: bool,
}

const SHARD_STREAM_PAGE: usize = 65536;

impl<'a> ShardPageCursor<'a> {
    fn new(
        sharded: &'a ShardedCollection,
        filter: Value,
        projection: Option<Value>,
    ) -> Result<Self> {
        let mut cursors = Vec::with_capacity(sharded.stores.len());
        for shard in 0..sharded.stores.len() {
            let rows = sharded.find_id_page(
                shard,
                &filter,
                None,
                SHARD_STREAM_PAGE,
                projection.as_ref(),
            )?;
            let done = rows.is_empty();
            cursors.push(ShardPageCursorState {
                shard,
                after: None,
                rows: VecDeque::from(rows),
                done,
            });
        }
        Ok(Self {
            sharded,
            filter,
            projection,
            cursors,
        })
    }

    fn advance(&mut self, index: usize) -> Result<()> {
        if self.cursors[index].done || !self.cursors[index].rows.is_empty() {
            return Ok(());
        }
        let shard = self.cursors[index].shard;
        let after = self.cursors[index].after.clone();
        let page = self.sharded.find_id_page(
            shard,
            &self.filter,
            after.as_ref(),
            SHARD_STREAM_PAGE,
            self.projection.as_ref(),
        )?;
        let state = &mut self.cursors[index];
        if page.is_empty() {
            state.done = true;
        } else {
            state.rows = VecDeque::from(page);
        }
        Ok(())
    }
}

impl crate::aggregate::RowCursor for ShardPageCursor<'_> {
    fn next_row(&mut self) -> Result<Option<Value>> {
        for index in 0..self.cursors.len() {
            self.advance(index)?;
        }
        let mut best: Option<usize> = None;
        for index in 0..self.cursors.len() {
            let Some(doc) = self.cursors[index].rows.front() else {
                continue;
            };
            if best.is_none_or(|current| {
                compare_id_values(
                    doc.get("_id"),
                    self.cursors[current]
                        .rows
                        .front()
                        .and_then(|row| row.get("_id")),
                )
                .is_lt()
            }) {
                best = Some(index);
            }
        }
        let Some(index) = best else { return Ok(None) };
        let doc = self.cursors[index]
            .rows
            .pop_front()
            .expect("selected cursor is non-empty");
        self.cursors[index].after = doc.get("_id").cloned();
        SHARDED_AGG_STREAMED_DOCS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if self
            .cursors
            .iter()
            .map(|cursor| cursor.rows.len())
            .sum::<usize>()
            .is_multiple_of(4096)
        {
            crate::memory::check("sharded_aggregate_stream")?;
        }
        Ok(Some(doc))
    }
}

fn pipeline_requires_stream_plan(pipeline: &[Value]) -> bool {
    let mut group_seen = false;
    let mut match_count = 0usize;
    let mut project_count = 0usize;
    for stage in pipeline {
        let Some(object) = stage.as_object() else {
            return true;
        };
        let Some((name, _)) = object.iter().next() else {
            return true;
        };
        match name.as_str() {
            "$match" if !group_seen && match_count == 0 => match_count += 1,
            "$project" if !group_seen && project_count == 0 => project_count += 1,
            "$group" if !group_seen => group_seen = true,
            "$sort" | "$skip" | "$limit" if group_seen => {}
            _ => return true,
        }
    }
    // A projection before `$group` changes the group key/inputs. The
    // mergeable group path only receives filter/group/sort/skip/limit, so it
    // must not silently ignore the projection: route it through the streaming
    // plan, which applies the real prefix before grouping.
    group_seen && project_count > 0
}

fn generic_push_value(op: &str, arg: &Value) -> Result<Value> {
    let required = |name: &str| {
        arg.get(name)
            .cloned()
            .ok_or_else(|| Error::Query(format!("{op} requires `{name}`")))
    };
    match op {
        "$percentile" | "$histogram" => required("input"),
        "$vwap" => Ok(json!({"price": required("price")?, "volume": required("volume")?})),
        "$corr" | "$covariance" | "$regression" => {
            Ok(json!({"x": required("x")?, "y": required("y")?}))
        }
        "$counterAgg" | "$gaugeAgg" => {
            Ok(json!({"value": required("input")?, "time": required("time")?}))
        }
        _ => Ok(arg.clone()),
    }
}

/// Over-approximate projection for a `$group` specification.
///
/// Every `$-leaf` string under `$group._id` and under the accumulator argument
/// is treated as a required field. `$$`-prefixed variables are not document
/// fields and are skipped. `_id` is always included because the k-way merge
/// orders shards by it. Extra fields only cost bytes; a missing field would
/// corrupt the accumulator result.
pub(crate) fn projection_for_group(group: &Value) -> Value {
    fn collect(value: &Value, fields: &mut std::collections::BTreeSet<String>) {
        match value {
            Value::String(text) => {
                if let Some(field) = text.strip_prefix('$') {
                    if !field.is_empty() && !field.starts_with('$') {
                        fields.insert(field.to_string());
                    }
                }
            }
            Value::Array(items) => {
                for item in items {
                    collect(item, fields);
                }
            }
            Value::Object(object) => {
                for value in object.values() {
                    collect(value, fields);
                }
            }
            _ => {}
        }
    }

    let mut fields = std::collections::BTreeSet::from(["_id".to_string()]);
    if let Some(object) = group.as_object() {
        for spec in object.values() {
            collect(spec, &mut fields);
        }
    }
    Value::Object(Map::from_iter(
        fields.into_iter().map(|field| (field, Value::from(1))),
    ))
}

fn native_group_field_specs(group: &Value) -> Result<BTreeMap<String, (String, Value)>> {
    let object = group
        .as_object()
        .ok_or_else(|| Error::Query("$group must be an object".into()))?;
    let mut specs = BTreeMap::new();
    for (field, spec) in object {
        if field == "_id" {
            continue;
        }
        let accumulator = spec
            .as_object()
            .filter(|value| value.len() == 1)
            .ok_or_else(|| Error::Query(format!("$group accumulator `{field}` invalid")))?;
        let (op, arg) = accumulator.iter().next().expect("one accumulator");
        specs.insert(field.clone(), (op.clone(), arg.clone()));
    }
    Ok(specs)
}

fn group_accumulator_names(group: &Value) -> Result<Vec<String>> {
    let object = group
        .as_object()
        .ok_or_else(|| Error::Query("$group must be an object".into()))?;
    let mut ops = Vec::new();
    for (field, spec) in object {
        if field == "_id" {
            continue;
        }
        let spec = spec.as_object().ok_or_else(|| {
            Error::Query(format!("$group accumulator `{field}` must be an object"))
        })?;
        if spec.len() != 1 {
            return Err(Error::Query(format!(
                "$group accumulator `{field}` must contain exactly one operator"
            )));
        }
        ops.push(spec.keys().next().expect("one accumulator").clone());
    }
    Ok(ops)
}

fn is_unbounded_group_accumulator(op: &str) -> bool {
    matches!(op, "$push" | "$addToSet" | "$addToSetUnordered")
}

const NATIVE_SIDECAR_ENABLED: &[&str] = &[
    "$first",
    "$last",
    "$percentile",
    "$median",
    "$stdDevPop",
    "$stdDevSamp",
    "$histogram",
    "$counterAgg",
    "$gaugeAgg",
    "$vwap",
    "$corr",
    "$covariance",
    "$regression",
];

fn is_native_group_accumulator(op: &str) -> bool {
    NATIVE_SIDECAR_ENABLED.contains(&op)
}

fn build_group_plan(group: &Value) -> Result<(Value, Vec<GroupPlan>)> {
    let object = group
        .as_object()
        .ok_or_else(|| Error::Query("$group must be an object".into()))?;
    let mut partial = Map::new();
    let mut plans = Vec::new();
    let mut hidden = 0usize;
    for (field, spec) in object {
        if field == "_id" {
            partial.insert(field.clone(), spec.clone());
            continue;
        }
        let spec = spec.as_object().ok_or_else(|| {
            Error::Query(format!("$group accumulator `{field}` must be an object"))
        })?;
        if spec.len() != 1 {
            return Err(Error::Query(format!(
                "$group accumulator `{field}` must contain exactly one operator"
            )));
        }
        let (op, value) = spec.iter().next().expect("one accumulator");
        let merge = match op.as_str() {
            "$sum" => {
                partial.insert(field.clone(), json!({"$sum": value}));
                GroupMerge::Sum
            }
            "$count" => {
                partial.insert(field.clone(), json!({"$sum": 1}));
                GroupMerge::Count
            }
            "$min" => {
                partial.insert(field.clone(), json!({"$min": value}));
                GroupMerge::Min
            }
            "$max" => {
                partial.insert(field.clone(), json!({"$max": value}));
                GroupMerge::Max
            }
            "$avg" => {
                let sum = format!("__nonodb_avg_sum_{hidden}_{field}");
                let count = format!("__nonodb_avg_count_{hidden}_{field}");
                hidden += 1;
                // Count all input rows here; this is the same denominator for
                // the common numeric-field average and avoids a second scan.
                partial.insert(sum.clone(), json!({"$sum": value}));
                partial.insert(
                    count.clone(),
                    json!({"$sum": {"$cond": [{"$in": [{"$type": value}, ["int", "long", "double", "decimal"]]}, 1, 0]}}),
                );
                GroupMerge::Avg { sum, count }
            }
            other => {
                let hidden = format!("__nonodb_generic_{hidden}_{field}");
                let push = generic_push_value(other, value)?;
                partial.insert(
                    hidden.clone(),
                    json!({"$push": {"id": "$_id", "value": push}}),
                );
                GroupMerge::Generic {
                    op: other.to_string(),
                    arg: value.clone(),
                    hidden,
                }
            }
        };
        plans.push(GroupPlan {
            field: field.clone(),
            merge,
        });
    }
    if !partial.contains_key("_id") {
        return Err(Error::Query("$group requires `_id`".into()));
    }
    Ok((Value::Object(partial), plans))
}

fn number(value: Option<&Value>) -> f64 {
    value.and_then(Value::as_f64).unwrap_or(0.0)
}

fn merge_group_row(
    existing: &mut Value,
    incoming: &Map<String, Value>,
    plans: &[GroupPlan],
) -> Result<()> {
    let object = existing
        .as_object_mut()
        .ok_or_else(|| Error::Query("group result must be an object".into()))?;
    for plan in plans {
        match &plan.merge {
            GroupMerge::Sum | GroupMerge::Count => {
                let total = number(object.get(&plan.field)) + number(incoming.get(&plan.field));
                object.insert(plan.field.clone(), crate::aggregate::number_value(total));
            }
            GroupMerge::Min => {
                if let Some(value) = incoming.get(&plan.field).filter(|value| !value.is_null()) {
                    if object
                        .get(&plan.field)
                        .filter(|current| !current.is_null())
                        .is_none_or(|current| {
                            crate::aggregate::compare_value(value, current).is_lt()
                        })
                    {
                        object.insert(plan.field.clone(), value.clone());
                    }
                }
            }
            GroupMerge::Max => {
                if let Some(value) = incoming.get(&plan.field).filter(|value| !value.is_null()) {
                    if object
                        .get(&plan.field)
                        .filter(|current| !current.is_null())
                        .is_none_or(|current| {
                            crate::aggregate::compare_value(value, current).is_gt()
                        })
                    {
                        object.insert(plan.field.clone(), value.clone());
                    }
                }
            }
            GroupMerge::Avg { sum, count } => {
                let sum_value = number(object.get(sum)) + number(incoming.get(sum));
                let count_value = number(object.get(count)) + number(incoming.get(count));
                object.insert(sum.clone(), crate::aggregate::number_value(sum_value));
                object.insert(count.clone(), crate::aggregate::number_value(count_value));
            }
            GroupMerge::Generic { hidden, .. } => {
                let existing_values = object
                    .get_mut(hidden)
                    .and_then(Value::as_array_mut)
                    .ok_or_else(|| Error::Query("generic group state is not an array".into()))?;
                let incoming_values = incoming
                    .get(hidden)
                    .and_then(Value::as_array)
                    .ok_or_else(|| Error::Query("generic group partial is not an array".into()))?;
                let bytes = serde_json::to_vec(incoming_values)?.len() as u64;
                crate::memory::check_estimate("sharded_group_merge", bytes)?;
                let limit = std::env::var("NONODB_SHARD_GROUP_MAX_VALUES")
                    .ok()
                    .and_then(|value| value.parse::<usize>().ok())
                    .filter(|value| *value > 0)
                    .unwrap_or_else(crate::aggregate::max_docs);
                let total = existing_values.len().saturating_add(incoming_values.len());
                if total > limit {
                    return Err(Error::ResourceExhausted {
                        operation: "sharded_group_merge".into(),
                        requested_bytes: (total as u64).saturating_mul(8),
                        used_bytes: (existing_values.len() as u64).saturating_mul(8),
                        limit_bytes: (limit as u64).saturating_mul(8),
                    });
                }
                existing_values.extend(incoming_values.iter().cloned());
            }
        }
    }
    Ok(())
}

/// Strips trailing `SKIP n` / `LIMIT n` clauses so they can be applied to the
/// merged cross-shard row set instead of once per shard.
type CypherWindow = (String, Option<usize>, Option<usize>, Vec<(String, bool)>);

fn split_global_cypher_window(query: &str) -> CypherWindow {
    let mut words: Vec<&str> = query.split_whitespace().collect();
    let mut limit = None;
    let mut skip = None;
    loop {
        if words.len() < 2 {
            break;
        }
        let keyword = words[words.len() - 2].to_ascii_uppercase();
        let value = words[words.len() - 1].parse::<usize>().ok();
        let Some(value) = value else { break };
        match keyword.as_str() {
            "LIMIT" if limit.is_none() => {
                limit = Some(value);
                words.truncate(words.len() - 2);
            }
            "SKIP" if skip.is_none() => {
                skip = Some(value);
                words.truncate(words.len() - 2);
            }
            _ => break,
        }
    }
    let mut order = Vec::new();
    if let Some(index) = words.windows(2).rposition(|window| {
        window[0].eq_ignore_ascii_case("ORDER") && window[1].eq_ignore_ascii_case("BY")
    }) {
        let spec = words[index + 2..].join(" ");
        for part in spec.split(',') {
            let mut fields = part.split_whitespace();
            if let Some(field) = fields.next() {
                let field = field.trim_matches(|c| c == '`').to_string();
                let ascending = !fields
                    .next()
                    .is_some_and(|direction| direction.eq_ignore_ascii_case("DESC"));
                order.push((field, ascending));
            }
        }
        words.truncate(index);
    }
    (words.join(" "), limit, skip, order)
}

fn compare_id_values(left: Option<&Value>, right: Option<&Value>) -> std::cmp::Ordering {
    let left = left.unwrap_or(&Value::Null);
    let right = right.unwrap_or(&Value::Null);
    crate::aggregate::compare_value(left, right)
        .then_with(|| left.to_string().cmp(&right.to_string()))
}

fn value_sort_key(value: &Value) -> String {
    match value {
        Value::Number(number) => format!("{number:020}"),
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

fn merge_graph_values(values: Vec<Value>) -> Value {
    let mut arrays = Vec::new();
    let columns = values
        .first()
        .and_then(|value| value.get("columns"))
        .cloned()
        .unwrap_or_else(|| Value::Array(Vec::new()));
    let row_shape = !values.is_empty()
        && values
            .iter()
            .all(|value| value.get("rows").is_some_and(Value::is_array));
    if row_shape {
        for value in &values {
            if let Some(Value::Array(items)) = value.get("rows") {
                arrays.extend(items.iter().cloned());
            }
        }
    } else if values.iter().all(Value::is_array) {
        for value in values {
            if let Value::Array(items) = value {
                arrays.extend(items);
            }
        }
    } else if values
        .iter()
        .all(|value| value.get("items").is_some_and(Value::is_array))
    {
        let mut items = Vec::new();
        let mut nodes = 0u64;
        let mut edges = 0u64;
        let mut truncated = false;
        for value in &values {
            if let Some(Value::Array(part)) = value.get("items") {
                items.extend(part.iter().cloned());
            }
            nodes += value.get("nodes").and_then(Value::as_u64).unwrap_or(0);
            edges += value.get("edges").and_then(Value::as_u64).unwrap_or(0);
            truncated |= value
                .get("truncated")
                .and_then(Value::as_bool)
                .unwrap_or(false);
        }
        let mut seen = HashSet::new();
        items.retain(|item| seen.insert(item.to_string()));
        return json!({"items": items, "nodes": nodes, "edges": edges, "truncated": truncated});
    } else {
        return values.into_iter().next().unwrap_or(Value::Null);
    }
    let mut seen = HashSet::new();
    arrays.retain(|item| seen.insert(item.to_string()));
    if row_shape {
        return json!({"columns": columns, "rows": arrays, "row_count": arrays.len(), "truncated": false});
    }
    Value::Array(arrays)
}

fn finalize_group_row(row: &mut Value, plans: &[GroupPlan]) -> Result<()> {
    let object = row
        .as_object_mut()
        .ok_or_else(|| Error::Query("group result must be an object".into()))?;
    for plan in plans {
        match &plan.merge {
            GroupMerge::Avg { sum, count } => {
                let denominator = number(object.get(count));
                let value = if denominator == 0.0 {
                    Value::Null
                } else {
                    crate::aggregate::number_value(number(object.get(sum)) / denominator)
                };
                object.insert(plan.field.clone(), value);
                object.remove(sum);
                object.remove(count);
            }
            GroupMerge::Generic { op, arg, hidden } => {
                let mut envelopes = object
                    .remove(hidden)
                    .and_then(|value| value.as_array().cloned())
                    .ok_or_else(|| Error::Query("generic group state is not an array".into()))?;
                envelopes.sort_by(|left, right| compare_id_values(left.get("id"), right.get("id")));
                let values = envelopes
                    .into_iter()
                    .map(|mut envelope| {
                        envelope
                            .as_object_mut()
                            .and_then(|object| object.remove("value"))
                            .unwrap_or(Value::Null)
                    })
                    .collect();
                let value = crate::aggregate::finish_accumulator(op, arg, values)?;
                object.insert(plan.field.clone(), value);
            }
            _ => {}
        }
    }
    Ok(())
}

/// K-way merge of per-shard sorted pages using the shared document comparator.
///
/// Each shard has already been limited to `skip + limit`, so only that many
/// candidates per shard are materialized. The heap emits the global prefix in
/// order and the global skip is applied exactly once here.
fn merge_sorted_shards(
    shards: Vec<Vec<Value>>,
    sort: &[(String, i32)],
    skip: usize,
    limit: Option<usize>,
) -> Result<Vec<Value>> {
    use std::cmp::Ordering;
    use std::collections::BinaryHeap;

    struct MergeItem<'a> {
        doc: Value,
        shard: usize,
        sort: &'a [(String, i32)],
    }

    impl PartialEq for MergeItem<'_> {
        fn eq(&self, other: &Self) -> bool {
            self.cmp(other) == Ordering::Equal
        }
    }

    impl Eq for MergeItem<'_> {}

    impl PartialOrd for MergeItem<'_> {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            Some(self.cmp(other))
        }
    }

    impl Ord for MergeItem<'_> {
        fn cmp(&self, other: &Self) -> Ordering {
            // Reversed for a min-heap. `compare_docs` already ends with the
            // ascending `_id` tie-breaker, and the shard id only keeps the
            // ordering deterministic for duplicate ids.
            crate::collection::compare_docs(&other.doc, &self.doc, self.sort)
                .then_with(|| other.shard.cmp(&self.shard))
        }
    }

    let output_limit = limit.unwrap_or(usize::MAX);
    if output_limit == 0 {
        return Ok(Vec::new());
    }
    let mut iterators: Vec<_> = shards.into_iter().map(Vec::into_iter).collect();
    let mut heap = BinaryHeap::new();
    for (shard, iterator) in iterators.iter_mut().enumerate() {
        if let Some(doc) = iterator.next() {
            heap.push(MergeItem { doc, shard, sort });
        }
    }
    let mut seen = 0usize;
    let mut out = Vec::with_capacity(output_limit.min(1024));
    while let Some(item) = heap.pop() {
        if seen >= skip {
            out.push(item.doc);
            if out.len() >= output_limit {
                break;
            }
        }
        seen = seen.saturating_add(1);
        if seen.is_multiple_of(4096) {
            crate::memory::check("sharded_find_sort")?;
        }
        if let Some(doc) = iterators[item.shard].next() {
            heap.push(MergeItem {
                doc,
                shard: item.shard,
                sort,
            });
        }
    }
    Ok(out)
}

/// Bounded row batch used by the reshard scanner. The scanner never
/// materializes a whole shard: it walks `_id` keysets of this size.
const RESHARD_BATCH: usize = 512;

/// Outcome of an add-shard, resume or rollback operation.
#[derive(Debug, Clone, Serialize)]
pub struct ReshardReport {
    pub name: String,
    pub operation: String,
    pub resumed: bool,
    pub catalog_version_before: u64,
    pub catalog_version_after: u64,
    pub routing_epoch_before: u64,
    pub routing_epoch_after: u64,
    pub shards_before: usize,
    pub shards_after: usize,
    pub moved_documents: u64,
    pub phase: String,
    pub state: String,
}

impl ReshardReport {
    pub fn to_value(&self) -> Value {
        json!({
            "name": self.name,
            "operation": self.operation,
            "resumed": self.resumed,
            "catalog_version_before": self.catalog_version_before,
            "catalog_version_after": self.catalog_version_after,
            "routing_epoch_before": self.routing_epoch_before,
            "routing_epoch_after": self.routing_epoch_after,
            "shards_before": self.shards_before,
            "shards_after": self.shards_after,
            "moved_documents": self.moved_documents,
            "phase": self.phase,
            "state": self.state,
        })
    }
}

fn reshard_busy(catalog: &ShardCatalog, state: &str) -> Error {
    Error::CatalogBusy {
        name: catalog.name.clone(),
        catalog_version: catalog.version,
        state: state.to_string(),
    }
}

/// Test-only interruption point. The journal is already durable when this
/// returns an error, so the next `resume_reshard` exercises the real recovery.
fn reshard_stop_phase() -> Option<String> {
    std::env::var("NONODB_RESHARD_STOP_PHASE")
        .ok()
        .filter(|phase| !phase.is_empty())
}

fn stop_reshard_at(phase: &str, name: &str) -> Result<()> {
    if reshard_stop_phase().as_deref() == Some(phase) {
        return Err(Error::Query(format!(
            "injected reshard interruption after phase `{phase}` for `{name}` (test failpoint)"
        )));
    }
    Ok(())
}

/// Walks one shard in bounded `_id` keysets. `each` sees at most
/// [`RESHARD_BATCH`] documents and must not depend on the read transaction
/// staying open after it returns.
fn scan_shard_batches(
    collection: &crate::Collection<'_>,
    mut each: impl FnMut(&[Value]) -> Result<()>,
) -> Result<()> {
    let mut last: Option<String> = None;
    loop {
        let filter = match &last {
            Some(id) => json!({"_id": {"$gt": id}}),
            None => json!({}),
        };
        let rows = collection.find(&FindQuery {
            filter,
            sort: vec![("_id".to_string(), 1)],
            limit: Some(RESHARD_BATCH),
            ..Default::default()
        })?;
        if rows.is_empty() {
            break;
        }
        let mut next = last.clone();
        for doc in &rows {
            let id = doc
                .get("_id")
                .and_then(Value::as_str)
                .ok_or(Error::InvalidId)?;
            next = Some(id.to_string());
        }
        each(&rows)?;
        last = next;
        if rows.len() < RESHARD_BATCH {
            break;
        }
        crate::memory::check("shard_reshard_scan")?;
    }
    Ok(())
}

fn copy_shard_indexes(
    source: &crate::Collection<'_>,
    target: &crate::Collection<'_>,
) -> Result<()> {
    let existing: HashSet<String> = target
        .list_index_defs()?
        .into_iter()
        .map(|def| def.name())
        .collect();
    let specs: Vec<IndexSpec> = source
        .list_index_defs()?
        .into_iter()
        .filter(|def| !existing.contains(&def.name()))
        .map(|def| IndexSpec {
            fields: def.effective_fields(),
            name: def.name(),
            directions: def.directions(),
            unique: def.unique,
            sparse: def.sparse,
            partial_filter_expression: def.partial_filter_expression.clone(),
            include: def.include.clone(),
            geo: def.geo,
        })
        .collect();
    if !specs.is_empty() {
        target.create_indexes(&specs)?;
    }

    let rtxn = source.read_txn()?;
    let search_defs = source.search_index_defs_in(&rtxn)?;
    let vector_defs = source.list_vector_indexes_in(&rtxn)?;
    rtxn.commit()?;
    let text: HashSet<String> = target.list_text_indexes()?.into_iter().collect();
    let fuzzy: HashSet<String> = target.list_fuzzy_indexes()?.into_iter().collect();
    for def in search_defs {
        let present = match def.kind {
            SearchKind::Text => text.contains(&def.name),
            SearchKind::Fuzzy => fuzzy.contains(&def.name),
        };
        if !present {
            target.create_search_index(&def)?;
        }
    }
    let vectors: HashSet<String> = target
        .list_vector_indexes()?
        .into_iter()
        .map(|def| def.field)
        .collect();
    for def in vector_defs {
        if !vectors.contains(&def.field) {
            target.create_vector_index(&def.field, def.dims, def.metric)?;
        }
    }
    Ok(())
}

fn ensure_new_shard(
    database_root: &Path,
    catalog: &ShardCatalog,
    migration: &ShardMigration,
    source_collection: Option<&crate::Collection<'_>>,
) -> Result<Store> {
    let path = catalog.shard_path(database_root, &migration.added);
    std::fs::create_dir_all(&path)?;
    let store = Store::open_with_map_size(&path, catalog.map_size)?;
    let fresh = store.columnar_settings(&catalog.collection)?.is_none();
    if fresh {
        store.create_columnar_collection(&catalog.collection, &catalog.settings)?;
    }
    store.ensure_columnar_count(&catalog.collection)?;
    ShardedCollection::apply_metadata(std::slice::from_ref(&store), catalog)?;
    if let Some(source) = source_collection {
        let target = store.collection(&catalog.collection)?;
        copy_shard_indexes(source, &target)?;
    }
    Ok(store)
}

fn add_reshard_step(catalog: &ShardCatalog, added: &ShardEntry) -> Vec<RoutingStep> {
    let mut steps = catalog.routing_steps.clone();
    steps.push(RoutingStep {
        shard_count: added.id + 1,
        shard: added.id,
    });
    steps
}

/// Starts an add-shard operation, or resumes it when a journal already exists.
///
/// The operation only copies documents that the new routing step assigns to
/// the new shard (roughly `1/(N+1)` of the collection). Source copies are kept
/// until every moved document is durable on the new shard, then removed before
/// the single catalog publish. A crash at any point leaves a durable journal
/// that [`resume_reshard`] can finish; no reader ever sees a document twice or
/// loses it because the half-moved topology is `building` and rejects data
/// operations with `catalog_busy`.
pub fn add_shard(root: impl AsRef<Path>, name: &str) -> Result<ReshardReport> {
    let database_root = root.as_ref();
    let collection_root = database_root.join(name);
    let _lock = CatalogLock::acquire(&collection_root)?;
    let mut catalog = read_catalog(&collection_root)?;
    if let Some(migration) = catalog.migration.clone() {
        return resume_with_lock(database_root, name, catalog, migration, true);
    }
    catalog.ensure_writable_topology()?;
    if catalog.key != ShardKey::Hash {
        return Err(Error::ShardedUnsupported {
            operation: "add_shard".into(),
            reason: "resharding requires `shard_key: hash`; suffix routing is a test/import helper"
                .into(),
        });
    }
    let before = catalog.clone();
    let id = catalog.shards.len();
    let path = collection_root.join(format!("{SHARD_DIR_PREFIX}{id:04}"));
    if path.exists() {
        return Err(Error::Query(format!(
            "cannot add shard {id}: {} already exists; run shard-repair",
            path.display()
        )));
    }
    let added = ShardEntry {
        id,
        path: ShardCatalog::relative_shard_path(database_root, &path),
        rows: 0,
        state: ShardState::Building,
    };
    catalog.migration = Some(ShardMigration {
        operation: "add_shard".into(),
        previous_shards: id,
        previous_routing_epoch: catalog.routing_epoch,
        added: added.clone(),
        phase: ReshardPhase::Copying,
        copy_done: Vec::new(),
        delete_done: Vec::new(),
        moved_documents: 0,
        started_ms: now_ms(),
    });
    catalog.state = CatalogState::Building;
    publish_catalog(&collection_root, &mut catalog)?;
    let migration = catalog.migration.clone().expect("migration was just set");
    let report = resume_with_lock(database_root, name, catalog, migration, false)?;
    Ok(ReshardReport {
        catalog_version_before: before.version,
        routing_epoch_before: before.routing_epoch,
        shards_before: before.shards.len(),
        ..report
    })
}

/// Resumes an interrupted add-shard or rollback journal.
pub fn resume_reshard(root: impl AsRef<Path>, name: &str) -> Result<ReshardReport> {
    let database_root = root.as_ref();
    let collection_root = database_root.join(name);
    let _lock = CatalogLock::acquire(&collection_root)?;
    let catalog = read_catalog(&collection_root)?;
    let Some(migration) = catalog.migration.clone() else {
        return Err(Error::Query(format!(
            "collection `{name}` has no interrupted reshard to resume"
        )));
    };
    resume_with_lock(database_root, name, catalog, migration, true)
}

fn resume_with_lock(
    database_root: &Path,
    name: &str,
    mut catalog: ShardCatalog,
    migration: ShardMigration,
    resumed: bool,
) -> Result<ReshardReport> {
    let collection_root = database_root.join(name);
    let version_before = catalog.version;
    let epoch_before = catalog.routing_epoch;
    let shards_before = catalog.shards.len();
    let source_paths: Vec<PathBuf> = catalog
        .shards
        .iter()
        .map(|shard| catalog.shard_path(database_root, shard))
        .collect();
    let mut source_stores = Vec::with_capacity(source_paths.len());
    for path in &source_paths {
        source_stores.push(Store::open_with_map_size(path, catalog.map_size)?);
    }
    let source_collections = persistent_collections(&source_stores, &catalog.collection)?;
    let source_first = source_collections.first();

    if migration.operation == "rollback" {
        return finish_rollback(
            database_root,
            name,
            collection_root,
            catalog,
            migration,
            source_stores,
            source_collections,
            version_before,
            epoch_before,
            shards_before,
            resumed,
        );
    }

    let new_store = ensure_new_shard(
        database_root,
        &catalog,
        &migration,
        source_first.map(|collection| collection as &crate::Collection<'_>),
    )?;
    let new_collection = new_store.collection(&catalog.collection)?;
    let steps = add_reshard_step(&catalog, &migration.added);

    if migration.phase == ReshardPhase::Copying {
        for (shard, collection) in source_collections.iter().enumerate() {
            if migration.copy_done.contains(&shard) {
                continue;
            }
            let mut moved_here = 0u64;
            scan_shard_batches(collection, |rows| {
                for doc in rows {
                    let id = doc
                        .get("_id")
                        .and_then(Value::as_str)
                        .ok_or(Error::InvalidId)?;
                    if catalog.route_hash_with(id, &steps) != migration.added.id {
                        continue;
                    }
                    if new_collection.find_by_key(id)?.is_none() {
                        new_collection.insert_one(doc.clone())?;
                        moved_here = moved_here.saturating_add(1);
                    }
                }
                Ok(())
            })?;
            let migration_mut = catalog.migration.as_mut().expect("journal present");
            migration_mut.copy_done.push(shard);
            migration_mut.moved_documents =
                migration_mut.moved_documents.saturating_add(moved_here);
            publish_catalog(&collection_root, &mut catalog)?;
        }
        let migration_mut = catalog.migration.as_mut().expect("journal present");
        migration_mut.phase = ReshardPhase::Deleting;
        publish_catalog(&collection_root, &mut catalog)?;
        stop_reshard_at("copying", name)?;
    }

    // Every copied document is durable. Remove the stale source copies before
    // publishing; if this is interrupted, the journal still points at the old
    // topology and resume deletes the remaining copies first.
    let phase = catalog
        .migration
        .as_ref()
        .map(|migration| migration.phase)
        .unwrap_or(ReshardPhase::Deleting);
    if phase == ReshardPhase::Deleting {
        let copy_done = catalog
            .migration
            .as_ref()
            .map(|migration| migration.copy_done.clone())
            .unwrap_or_default();
        if copy_done.len() != source_collections.len() {
            return Err(Error::Query(format!(
                "reshard journal for `{name}` is corrupt: copy phase incomplete at delete phase"
            )));
        }
        for (shard, collection) in source_collections.iter().enumerate() {
            let done = catalog
                .migration
                .as_ref()
                .map(|migration| migration.delete_done.contains(&shard))
                .unwrap_or(false);
            if done {
                continue;
            }
            scan_shard_batches(collection, |rows| {
                for doc in rows {
                    let id = doc
                        .get("_id")
                        .and_then(Value::as_str)
                        .ok_or(Error::InvalidId)?;
                    if catalog.route_hash_with(id, &steps) == migration.added.id {
                        collection.delete(&json!({"_id": id}), false)?;
                    }
                }
                Ok(())
            })?;
            let migration_mut = catalog.migration.as_mut().expect("journal present");
            migration_mut.delete_done.push(shard);
            publish_catalog(&collection_root, &mut catalog)?;
        }
        stop_reshard_at("deleting", name)?;
    }

    // Publish point: shard list, routing step, epoch and state change together
    // in one durable catalog write. Before this line the old topology is
    // authoritative; after it the new topology is.
    let mut added = catalog
        .migration
        .as_ref()
        .map(|migration| migration.added.clone())
        .ok_or_else(|| Error::Query("reshard journal disappeared before publish".into()))?;
    added.state = ShardState::Active;
    added.rows = new_store
        .columnar_stats(&catalog.collection)?
        .map_or(0, |stats| stats.rows);
    let moved = catalog
        .migration
        .as_ref()
        .map(|migration| migration.moved_documents)
        .unwrap_or(0);
    let previous_routing_epoch = catalog
        .migration
        .as_ref()
        .map(|migration| migration.previous_routing_epoch)
        .unwrap_or(catalog.routing_epoch);
    catalog.shards.push(added.clone());
    catalog.routing_steps.push(RoutingStep {
        shard_count: added.id + 1,
        shard: added.id,
    });
    catalog.routing_epoch = catalog.routing_epoch.saturating_add(1).max(1);
    catalog.state = CatalogState::Active;
    catalog.migration = None;
    match catalog.indexes.as_mut() {
        Some(indexes) => indexes.push(
            source_first
                .map(|collection| collection.list_indexes())
                .transpose()?
                .unwrap_or_default(),
        ),
        None => {
            catalog.indexes = Some(
                source_collections
                    .iter()
                    .map(|collection| collection.list_indexes())
                    .collect::<Result<Vec<_>>>()?
                    .into_iter()
                    .chain(std::iter::once(Vec::new()))
                    .collect(),
            );
        }
    }
    catalog.last_reshard = Some(ReshardRecord {
        added_shard: added,
        previous_shards: shards_before,
        previous_routing_epoch,
        completed_version: catalog.version.saturating_add(1),
    });
    let version_after = publish_catalog(&collection_root, &mut catalog)?;
    Ok(ReshardReport {
        name: name.to_string(),
        operation: "add_shard".into(),
        resumed,
        catalog_version_before: version_before,
        catalog_version_after: version_after,
        routing_epoch_before: epoch_before,
        routing_epoch_after: catalog.routing_epoch,
        shards_before,
        shards_after: catalog.shards.len(),
        moved_documents: moved,
        phase: "complete".into(),
        state: catalog.state.as_str().into(),
    })
}

#[allow(clippy::too_many_arguments)]
fn finish_rollback(
    database_root: &Path,
    name: &str,
    collection_root: PathBuf,
    mut catalog: ShardCatalog,
    migration: ShardMigration,
    source_stores: Vec<Store>,
    source_collections: Vec<crate::Collection<'static>>,
    version_before: u64,
    epoch_before: u64,
    shards_before: usize,
    resumed: bool,
) -> Result<ReshardReport> {
    let old_steps: Vec<RoutingStep> = catalog
        .routing_steps
        .iter()
        .filter(|step| step.shard != migration.added.id)
        .cloned()
        .collect();
    let path = catalog.shard_path(database_root, &migration.added);
    let new_store = Store::open_with_map_size(&path, catalog.map_size)?;
    let new_collection = new_store.collection(&catalog.collection)?;
    let mut restored = 0u64;
    scan_shard_batches(&new_collection, |rows| {
        for doc in rows {
            let id = doc
                .get("_id")
                .and_then(Value::as_str)
                .ok_or(Error::InvalidId)?;
            let target = catalog.route_hash_with(id, &old_steps);
            if target >= source_collections.len() {
                return Err(Error::Query(format!(
                    "rollback route {target} for `{id}` is outside {} shards",
                    source_collections.len()
                )));
            }
            // A rollback may resurrect an `_id` deleted by the add phase. The
            // columnar upsert path is the only writer that can restore a
            // tombstoned id safely; a plain insert would report duplicate_key.
            let exists = source_collections[target].find_by_key(id)?.is_some();
            source_collections[target].update_opts(&json!({"_id": id}), doc, false, true)?;
            if !exists {
                restored = restored.saturating_add(1);
            }
        }
        Ok(())
    })?;

    catalog
        .shards
        .retain(|shard| shard.id != migration.added.id);
    catalog.routing_steps = old_steps;
    catalog.routing_epoch = migration.previous_routing_epoch;
    catalog.state = CatalogState::Active;
    catalog.migration = None;
    catalog.last_reshard = None;
    if let Some(indexes) = catalog.indexes.as_mut() {
        if indexes.len() > catalog.shards.len() {
            indexes.truncate(catalog.shards.len());
        }
    }
    let version_after = publish_catalog(&collection_root, &mut catalog)?;
    drop(new_store);
    if path.exists() {
        std::fs::remove_dir_all(&path)?;
    }
    let _ = source_stores;
    Ok(ReshardReport {
        name: name.to_string(),
        operation: "rollback".into(),
        resumed,
        catalog_version_before: version_before,
        catalog_version_after: version_after,
        routing_epoch_before: epoch_before,
        routing_epoch_after: catalog.routing_epoch,
        shards_before,
        shards_after: catalog.shards.len(),
        moved_documents: restored,
        phase: "complete".into(),
        state: catalog.state.as_str().into(),
    })
}

/// Rolls back the most recent completed add-shard, or an in-flight one.
///
/// Documents that live on the added shard are copied back to the previous
/// routing before the catalog forgets that shard; a crash resumes the copy.
pub fn rollback_reshard(root: impl AsRef<Path>, name: &str) -> Result<ReshardReport> {
    let database_root = root.as_ref();
    let collection_root = database_root.join(name);
    let _lock = CatalogLock::acquire(&collection_root)?;
    let mut catalog = read_catalog(&collection_root)?;
    match catalog.migration.clone() {
        Some(migration) if migration.operation == "rollback" => {}
        Some(migration) if migration.operation == "add_shard" => {
            // Roll back an in-flight add from whatever phase it stopped in.
            // The new shard holds every copied document; the copy/delete phases
            // are idempotent, so restoring from it is safe in either phase.
            catalog.migration = Some(ShardMigration {
                operation: "rollback".into(),
                previous_shards: migration.previous_shards,
                previous_routing_epoch: migration.previous_routing_epoch,
                added: migration.added,
                phase: ReshardPhase::RollingBack,
                copy_done: Vec::new(),
                delete_done: Vec::new(),
                moved_documents: migration.moved_documents,
                started_ms: now_ms(),
            });
            catalog.state = CatalogState::Building;
            publish_catalog(&collection_root, &mut catalog)?;
        }
        Some(migration) => {
            return Err(reshard_busy(&catalog, migration.phase_label()));
        }
        None => {
            let record = catalog.last_reshard.clone().ok_or_else(|| {
                Error::Query(format!(
                    "collection `{name}` has no completed add-shard to roll back"
                ))
            })?;
            let active = catalog
                .shards
                .iter()
                .any(|shard| shard.id == record.added_shard.id);
            if !active {
                return Err(Error::Query(format!(
                    "collection `{name}` rollback target shard {} is not in the catalog",
                    record.added_shard.id
                )));
            }
            catalog.migration = Some(ShardMigration {
                operation: "rollback".into(),
                previous_shards: record.previous_shards,
                previous_routing_epoch: record.previous_routing_epoch,
                added: record.added_shard,
                phase: ReshardPhase::RollingBack,
                copy_done: Vec::new(),
                delete_done: Vec::new(),
                moved_documents: 0,
                started_ms: now_ms(),
            });
            catalog.state = CatalogState::Building;
            publish_catalog(&collection_root, &mut catalog)?;
        }
    }
    let migration = catalog
        .migration
        .clone()
        .ok_or_else(|| Error::Query("rollback journal disappeared".into()))?;
    resume_with_lock(database_root, name, catalog, migration, true)
}

/// Persists the catalog atomically and durably: write to `catalog.json.tmp`,
/// fsync the file, rename, then fsync the parent directory.
pub fn write_catalog(root: &Path, catalog: &ShardCatalog) -> Result<()> {
    let path = root.join(CATALOG_FILE);
    let temporary = root.join(format!("{CATALOG_FILE}.tmp"));
    let bytes = serde_json::to_vec_pretty(catalog)?;
    {
        let mut file = std::fs::File::create(&temporary)?;
        file.write_all(&bytes)?;
        file.sync_all()?;
    }
    // Test-only crash window: lets the kill -9 drill stop between the durable
    // temp file and the atomic rename. Unset in normal operation.
    if let Ok(ms) = std::env::var("NONODB_CATALOG_WRITE_PAUSE_MS") {
        if let Ok(ms) = ms.parse::<u64>() {
            std::thread::sleep(std::time::Duration::from_millis(ms));
        }
    }
    std::fs::rename(&temporary, path)?;
    sync_dir(root)?;
    Ok(())
}

/// Persists the catalog after bumping its version. Returns the new version.
pub fn publish_catalog(root: &Path, catalog: &mut ShardCatalog) -> Result<u64> {
    let version = catalog.next_version();
    write_catalog(root, catalog)?;
    Ok(version)
}

fn sync_dir(path: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        std::fs::File::open(path)?.sync_all()?;
    }
    #[cfg(not(unix))]
    {
        let _ = path;
    }
    Ok(())
}

/// Reads the on-disk catalog without opening any shard environment.
pub fn read_catalog(root: &Path) -> Result<ShardCatalog> {
    let path = root.join(CATALOG_FILE);
    let bytes = std::fs::read(&path).map_err(|error| {
        Error::Query(format!(
            "sharded catalog {} is missing or unreadable: {error}",
            path.display()
        ))
    })?;
    let catalog: ShardCatalog = serde_json::from_slice(&bytes)?;
    Ok(catalog)
}

/// Reads the catalog of `<database_root>/<name>` from disk. This is the cheap
/// metadata path used by `list_collections`: no shard environment is opened.
pub fn catalog_info(root: impl AsRef<Path>, name: &str) -> Result<CatalogInfo> {
    let database_root = root.as_ref();
    let catalog = read_catalog(&database_root.join(name))?;
    Ok(catalog.info(database_root))
}

/// Metadata-only health of `<database_root>/<name>`.
pub fn health(root: impl AsRef<Path>, name: &str) -> Result<ShardHealth> {
    Ok(catalog_info(root, name)?.health)
}

/// Compares `<database_root>/<name>/catalog.json` with the on-disk shard set.
/// Does not open any shard and never deletes or rewrites files.
pub fn layout(root: impl AsRef<Path>, name: &str) -> Result<ShardLayoutReport> {
    let database_root = root.as_ref();
    let catalog = read_catalog(&database_root.join(name))?;
    Ok(catalog.layout(database_root))
}

/// Offline repair of a catalog/disk mismatch.
///
/// Missing, failed, or unreferenced `shard-*` directories are reported as
/// typed errors (`missing_shard`, `failed_shard`, `extra_shard`) and nothing is
/// changed, because deleting an unreferenced shard or fabricating a missing one
/// can destroy the only copy of data. When the shard set matches, recoverable
/// catalog state is repaired: stale `catalog.json.tmp` files are removed, a
/// completed `building` publish is activated, and a stale `repair_required`
/// flag is cleared with a durable version bump.
pub fn repair_catalog_layout(root: impl AsRef<Path>, name: &str) -> Result<ShardRepairReport> {
    let database_root = root.as_ref();
    let collection_root = database_root.join(name);
    let catalog = read_catalog(&collection_root)?;
    if let Some(migration) = &catalog.migration {
        return Err(Error::CatalogBusy {
            name: catalog.name.clone(),
            catalog_version: catalog.version,
            state: migration.phase_label().to_string(),
        });
    }
    let before_version = catalog.version;
    let layout = catalog.layout(database_root);
    if !layout.missing_shards.is_empty() {
        return Err(Error::Query(format!(
            "missing_shard name={name} shards={:?} catalog_version={}",
            layout.missing_shards, before_version
        )));
    }
    if !layout.failed_shards.is_empty() {
        return Err(Error::Query(format!(
            "failed_shard name={name} shards={:?} catalog_version={}",
            layout.failed_shards, before_version
        )));
    }
    if !layout.extra_shards.is_empty() {
        return Err(Error::Query(format!(
            "extra_shard name={name} shards={:?} catalog_version={}",
            layout.extra_shards, before_version
        )));
    }

    let mut catalog = catalog;
    let temporary = collection_root.join(format!("{CATALOG_FILE}.tmp"));
    let removed_temp_files = if temporary.exists() {
        std::fs::remove_file(&temporary)?;
        1
    } else {
        0
    };
    let cleared_repair_required = catalog.repair_required;
    catalog.repair_required = false;
    let activated_building = catalog.state == CatalogState::Building;
    if activated_building {
        catalog.state = CatalogState::Active;
    }
    let repaired = removed_temp_files > 0 || cleared_repair_required || activated_building;
    let after_version = if repaired {
        publish_catalog(&collection_root, &mut catalog)?
    } else {
        before_version
    };
    Ok(ShardRepairReport {
        name: name.to_string(),
        catalog_version_before: before_version,
        catalog_version_after: after_version,
        shards_recorded: layout.shards_recorded,
        shards_present: layout.shards_present,
        removed_temp_files,
        cleared_repair_required,
        activated_building,
        repaired,
    })
}

/// Verifies that every shard recorded in `<database_root>/<name>/catalog.json`
/// is present on disk. Does not open any shard.
pub fn validate(root: impl AsRef<Path>, name: &str) -> Result<()> {
    let database_root = root.as_ref();
    let catalog = read_catalog(&database_root.join(name))?;
    catalog.validate(database_root)
}

/// A small inspection helper used by tests and the CLI.
pub fn describe(root: impl AsRef<Path>, name: &str) -> Result<Value> {
    let collection = ShardedCollection::open(root, name)?;
    Ok(json!({
        "name": collection.name(),
        "version": collection.catalog_version(),
        "shards": collection.shard_count(),
        "documents": collection.count(&json!({}))?,
        "state": collection.catalog().state.as_str(),
        "health": collection.health(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options(shards: usize) -> ShardOptions {
        ShardOptions {
            shards,
            map_size: 64 * 1024 * 1024,
            ..Default::default()
        }
    }

    #[test]
    fn per_shard_metrics_and_observation_are_keyed_by_physical_shard() {
        let root = tempfile::tempdir().unwrap();
        let docs = ShardedCollection::create(root.path(), "docs", options(3)).unwrap();
        let mut ids = vec![None; 3];
        for index in 0..10_000 {
            let id = format!("t46-core-{index:04}");
            let shard = docs.route_shard(&id);
            ids[shard].get_or_insert(id);
            if ids.iter().all(Option::is_some) {
                break;
            }
        }
        let ids: Vec<String> = ids.into_iter().flatten().collect();
        for id in &ids {
            docs.insert_one(json!({"_id": id, "n": 1})).unwrap();
        }
        let counts = docs.count_by_shard(&json!({})).unwrap();
        assert_eq!(counts, vec![1, 1, 1]);

        let observation = docs.observation().unwrap();
        assert_eq!(observation["routing"]["shard_count"], 3);
        let shards = observation["shards"].as_array().unwrap();
        assert_eq!(shards.len(), 3);
        assert_eq!(
            shards
                .iter()
                .map(|row| row["rows"].as_u64().unwrap())
                .sum::<u64>(),
            3
        );
        let requests = observation["requests"]["shards"].as_array().unwrap();
        assert_eq!(requests.len(), 3);
        assert_eq!(
            requests
                .iter()
                .map(|row| row["requests_total"].as_u64().unwrap())
                .sum::<u64>(),
            // Three routed inserts plus three count_by_shard reads.
            6
        );
        assert!(requests
            .iter()
            .all(|row| row["errors_total"].as_u64().unwrap() == 0));
    }

    #[test]
    fn catalog_v2_writes_relative_paths_and_healthy_metadata() {
        let root = tempfile::tempdir().unwrap();
        let docs = ShardedCollection::create(root.path(), "docs", options(3)).unwrap();
        let info = docs.catalog_info();
        assert_eq!(info.name, "docs");
        assert!(info.sharded);
        assert_eq!(info.schema, CATALOG_SCHEMA);
        assert_eq!(info.catalog_version, 1);
        assert_eq!(info.routing_epoch, 1);
        assert_eq!(info.shard_count, 3);
        assert_eq!(info.shard_key, ShardKey::Hash);
        assert_eq!(info.profile, SHARDED_PROFILE);
        assert_eq!(info.state, CatalogState::Active);
        assert!(info.relative_paths);
        assert_eq!(info.health.state, ShardHealthState::Ok);
        assert_eq!(info.health.shards_total, 3);
        assert_eq!(info.health.shards_open, 3);
        assert_eq!(info.health.shards_missing, 0);
        assert_eq!(info.health.shards_failed, 0);
        assert!(!info.health.repair_required);
        assert_eq!(info.health.active_catalog_version, 1);

        // The on-disk catalog.json is schema 2 with paths relative to the root.
        let raw = read_catalog(&root.path().join("docs")).unwrap();
        assert_eq!(raw.schema, CATALOG_SCHEMA);
        assert_eq!(raw.name, "docs");
        assert!(raw
            .shards
            .iter()
            .all(|shard| !Path::new(&shard.path).is_absolute()));
        assert_eq!(raw.shards[0].path, "docs/shard-0000");

        // The metadata-only entry has the list_collections shape.
        let entry = catalog_info(root.path(), "docs").unwrap().collection_info();
        assert_eq!(entry["name"], json!("docs"));
        assert_eq!(entry["sharded"], json!(true));
        assert_eq!(entry["shard_count"], json!(3));
        assert_eq!(entry["shard_key"], json!("hash"));
        assert_eq!(entry["catalog_version"], json!(1));
        assert_eq!(entry["health"]["state"], json!("ok"));
        assert!(entry["columnar"].is_object());
    }

    #[test]
    fn catalog_info_never_opens_shards_and_reports_missing_ones() {
        let root = tempfile::tempdir().unwrap();
        {
            let _docs = ShardedCollection::create(root.path(), "docs", options(2)).unwrap();
        }
        // Corrupt one shard so any attempt to open it would fail, and remove
        // the other shard directory entirely.
        std::fs::write(root.path().join("docs/shard-0000/data.mdb"), b"not lmdb").unwrap();
        std::fs::remove_dir_all(root.path().join("docs/shard-0001")).unwrap();

        let info = catalog_info(root.path(), "docs").unwrap();
        assert_eq!(info.health.shards_total, 2);
        assert_eq!(info.health.shards_missing, 1);
        assert_eq!(info.health.shards_open, 1);
        assert_eq!(info.health.state, ShardHealthState::Degraded);
        assert!(info.health.repair_required);

        let error = validate(root.path(), "docs").unwrap_err();
        assert!(error.to_string().contains("missing shard"));
        assert!(ShardedCollection::open(root.path(), "docs").is_err());
    }

    #[test]
    fn legacy_schema_one_catalog_with_absolute_paths_still_opens() {
        let root = tempfile::tempdir().unwrap();
        {
            let _docs = ShardedCollection::create(root.path(), "docs", options(2)).unwrap();
        }
        let dir = root.path().join("docs");
        let raw: Value =
            serde_json::from_slice(&std::fs::read(dir.join(CATALOG_FILE)).unwrap()).unwrap();
        let shards: Vec<Value> = raw["shards"]
            .as_array()
            .unwrap()
            .iter()
            .map(|shard| {
                let relative = shard["path"].as_str().unwrap();
                json!({
                    "id": shard["id"],
                    "path": root.path().join(relative).to_string_lossy(),
                })
            })
            .collect();
        // A schema-1 file: no schema/state/profile/routing_epoch, absolute paths.
        let legacy = json!({
            "version": 7,
            "name": "docs",
            "collection": "docs",
            "settings": raw["settings"],
            "map_size": raw["map_size"],
            "key": "hash",
            "shards": shards,
        });
        std::fs::write(dir.join(CATALOG_FILE), serde_json::to_vec(&legacy).unwrap()).unwrap();

        let docs = ShardedCollection::open(root.path(), "docs").unwrap();
        // Opening normalizes absolute shard paths below the database root and
        // persists the migration, so the version is bumped above the legacy 7.
        assert!(docs.catalog_version() > 7);
        assert_eq!(docs.catalog().schema, LEGACY_CATALOG_SCHEMA);
        assert_eq!(docs.catalog().profile, SHARDED_PROFILE);
        assert_eq!(docs.catalog().state, CatalogState::Active);
        assert_eq!(docs.catalog().routing_epoch, 1);
        assert!(docs.catalog().relative_paths());
        assert_eq!(docs.health().state, ShardHealthState::Ok);
        assert_eq!(docs.count(&json!({})).unwrap(), 0);
    }

    #[test]
    fn publish_catalog_bumps_version_and_is_durable() {
        let root = tempfile::tempdir().unwrap();
        {
            let _docs = ShardedCollection::create(root.path(), "docs", options(1)).unwrap();
        }
        let dir = root.path().join("docs");
        let mut catalog = read_catalog(&dir).unwrap();
        catalog.state = CatalogState::Dropping;
        let version = publish_catalog(&dir, &mut catalog).unwrap();
        assert_eq!(version, 2);
        let reloaded = read_catalog(&dir).unwrap();
        assert_eq!(reloaded.version, 2);
        assert_eq!(reloaded.state, CatalogState::Dropping);
        assert!(!dir.join(format!("{CATALOG_FILE}.tmp")).exists());
        let info = catalog_info(root.path(), "docs").unwrap();
        assert_eq!(info.catalog_version, 2);
        assert_eq!(info.health.state, ShardHealthState::Dropping);
    }

    #[test]
    fn route_shard_is_deterministic_and_in_range() {
        let root = tempfile::tempdir().unwrap();
        let docs = ShardedCollection::create(root.path(), "docs", options(4)).unwrap();
        for id in ["a", "b", "c", "d-1", "d-s3"] {
            let first = docs.route_shard(id);
            assert_eq!(first, docs.route_shard(id));
            assert!(first < 4);
        }

        let mut suffix_options = options(2);
        suffix_options.key = ShardKey::Suffix;
        let suffix = ShardedCollection::create(root.path(), "suffix", suffix_options).unwrap();
        assert_eq!(suffix.route_shard("doc-s1"), 1);
        // Missing/out-of-range suffixes fall back to hash routing (legacy).
        assert!(suffix.route_shard("doc") < 2);
        assert!(suffix.route_shard("doc-s9") < 2);
    }

    #[test]
    fn catalog_v2_json_round_trips() {
        // `NONODB_TEST_SHARDED=1` is the test bootstrap switch: the same test
        // creates a ten-shard catalog so the suite exercises the 10-shard
        // shape used by data/comparable-1m instead of a one-shard smoke.
        let shards = if std::env::var("NONODB_TEST_SHARDED").ok().as_deref() == Some("1") {
            10
        } else {
            1
        };
        let root = tempfile::tempdir().unwrap();
        let docs = ShardedCollection::create(root.path(), "docs", options(shards)).unwrap();
        let encoded = serde_json::to_vec(docs.catalog()).unwrap();
        let decoded: ShardCatalog = serde_json::from_slice(&encoded).unwrap();
        assert_eq!(decoded.version, docs.catalog_version());
        assert_eq!(decoded.schema, CATALOG_SCHEMA);
        assert_eq!(decoded.shards.len(), shards);
    }

    #[test]
    fn write_profile_is_catalog_authoritative_for_all_ten_shards() {
        let root = tempfile::tempdir().unwrap();
        let mut docs = ShardedCollection::create(root.path(), "docs", options(10)).unwrap();
        for id in 0..50 {
            docs.insert_one(json!({"_id": format!("p{id}"), "v": id}))
                .unwrap();
        }
        for profile in ["standard", "columnar", "segment"] {
            let version = docs.set_write_profile(profile).unwrap();
            assert_eq!(docs.catalog().effective_write_profile(), profile);
            assert_eq!(docs.catalog_version(), version);
            let per_shard = docs.shard_metadata_all().unwrap();
            assert_eq!(per_shard.len(), 10);
            assert!(per_shard.iter().all(|shard| shard.write_profile == profile));
            assert_eq!(docs.count(&json!({})).unwrap(), 50);
        }
        let version = docs.catalog_version();
        drop(docs);
        let reopened = ShardedCollection::open(root.path(), "docs").unwrap();
        assert_eq!(reopened.catalog_version(), version);
        assert_eq!(reopened.catalog().effective_write_profile(), "segment");
        assert_eq!(reopened.count(&json!({})).unwrap(), 50);
    }

    #[test]
    fn retain_timeseries_deletes_the_same_cutoff_on_every_shard() {
        let root = tempfile::tempdir().unwrap();
        let mut docs = ShardedCollection::create(root.path(), "docs", options(10)).unwrap();
        docs.set_timeseries_settings(&crate::timeseries::Settings::new("ts"))
            .unwrap();
        for id in 0..100 {
            // 10 old rows and 90 rows at/after the cutoff.
            let ts = 1_700_000_000_000i64 + i64::from(id) * 1_000;
            docs.insert_one(json!({"_id": format!("r{id}"), "ts": ts}))
                .unwrap();
        }
        let report = docs.retain_timeseries(1_700_000_004_500).unwrap();
        assert_eq!(report.dropped_rows, 5);
        assert_eq!(report.remaining_rows, 95);
        assert_eq!(docs.count(&json!({})).unwrap(), 95);
        let old = docs.find_by_key("r0").unwrap();
        assert!(old.is_none());
        let kept = docs.find_by_key("r50").unwrap();
        assert!(kept.is_some());
    }

    #[test]
    fn index_status_lists_each_shard_instead_of_intersecting_them() {
        let root = tempfile::tempdir().unwrap();
        let docs = ShardedCollection::create(root.path(), "docs", options(3)).unwrap();
        docs.create_index(&IndexSpec {
            fields: vec!["v".to_string()],
            name: String::new(),
            directions: Vec::new(),
            unique: false,
            sparse: false,
            partial_filter_expression: None,
            include: Vec::new(),
            geo: false,
        })
        .unwrap();
        let per_shard = docs.list_indexes_by_shard().unwrap();
        assert_eq!(per_shard.len(), 3);
        assert!(per_shard.iter().all(|indexes| !indexes.is_empty()));
        let catalog = read_catalog(&root.path().join("docs")).unwrap();
        assert_eq!(catalog.indexes.as_deref(), Some(per_shard.as_slice()));
        drop(docs);
        let reopened = ShardedCollection::open(root.path(), "docs").unwrap();
        assert_eq!(
            reopened.catalog().indexes.as_deref(),
            Some(per_shard.as_slice())
        );
        assert!(reopened.drop_index("v").unwrap());
        let catalog = read_catalog(&root.path().join("docs")).unwrap();
        assert_eq!(
            catalog.indexes.as_deref(),
            Some(vec![Vec::new(); 3].as_slice())
        );
    }
    #[test]
    fn metadata_reads_stay_within_a_constant_document_budget() {
        let root = tempfile::tempdir().unwrap();
        let docs = ShardedCollection::create(root.path(), "docs", options(3)).unwrap();
        for i in 0..5000 {
            docs.insert_one(json!({"_id": format!("doc-{i:04}"), "n": i, "ts": 1000 + i}))
                .unwrap();
        }
        docs.seal().unwrap();
        docs.create_index(&IndexSpec {
            fields: vec!["n".to_string()],
            name: String::new(),
            directions: Vec::new(),
            unique: false,
            sparse: false,
            partial_filter_expression: None,
            include: Vec::new(),
            geo: false,
        })
        .unwrap();
        crate::columnar::SCAN_DOCS.store(0, std::sync::atomic::Ordering::Relaxed);
        crate::columnar::STATS_LEGACY_ENTRIES.store(0, std::sync::atomic::Ordering::Relaxed);
        let stats = docs.stats().unwrap();
        assert_eq!(stats.rows, 5000);
        assert_eq!(
            crate::columnar::SCAN_DOCS.load(std::sync::atomic::Ordering::Relaxed),
            0,
            "metrics/columnar stats must not decode documents"
        );
        assert_eq!(
            crate::columnar::STATS_LEGACY_ENTRIES.load(std::sync::atomic::Ordering::Relaxed),
            0,
            "metrics/columnar stats must not scan shard keyspaces"
        );
        // Poison the catalog with a marker that only a catalog read can return.
        // `list_indexes_by_shard` would return the real `n` index instead.
        let mut catalog = read_catalog(&docs.root).unwrap();
        catalog.indexes = Some(vec![vec![("catalog-sentinel".to_string(), false)]; 3]);
        publish_catalog(&docs.root, &mut catalog).unwrap();
        let indexes = docs.index_status();
        assert_eq!(indexes.len(), 3);
        assert!(
            indexes
                .iter()
                .all(|shard| shard == &vec![("catalog-sentinel".to_string(), false)]),
            "index_status must read the catalog, not list indexes by opening shards"
        );

        crate::columnar::SCAN_DOCS.store(0, std::sync::atomic::Ordering::Relaxed);
        let limit = 100;
        let (page, _) = docs.backfill_ttl("ts", 60, None, limit, true).unwrap();
        assert!(page.scanned <= (limit * 3) as u64);
        let touched = crate::columnar::SCAN_DOCS.load(std::sync::atomic::Ordering::Relaxed);
        assert!(
            touched <= ((limit as u64 + 512 + 16) * 3),
            "backfill touched {touched} documents for limit {limit} on 3 shards"
        );

        // A full `db.iter` stats scan would see these id keys disappear. The
        // counter cache must still report them, proving stats did not rescan.
        for store in &docs.stores {
            let mut wtxn = store.write_txn().unwrap();
            crate::columnar::delete_id_entries_for_test(
                &mut wtxn,
                store.env(),
                &docs.catalog().collection,
            )
            .unwrap();
            wtxn.commit().unwrap();
        }
        let rtxn = docs.stores[0].read_txn().unwrap();
        let scan = crate::columnar::stats_full_scan(
            &rtxn,
            docs.stores[0].env(),
            &docs.catalog().collection,
        )
        .unwrap();
        rtxn.commit().unwrap();
        assert_eq!(
            scan.id_bytes, 0,
            "test setup must leave no id bytes for a full scan"
        );
        let after = docs.stats().unwrap();
        assert!(after.id_bytes > 0, "stats rescanned the deleted id index");
    }

    #[test]
    fn group_projection_collects_all_accumulator_inputs() {
        let projection = projection_for_group(&json!({
            "_id": {"status": "$status", "ignored": "$$ROOT"},
            "n": {"$count": {}},
            "sum": {"$sum": "$amount"},
            "p": {"$percentile": {"input": "$latency", "p": [0.5, 0.9]}},
            "v": {"$vwap": {"price": "$price", "volume": "$qty"}},
            "c": {"$corr": {"x": "$x", "y": "$y"}},
            "g": {"$gaugeAgg": {"input": "$level", "time": "$ts"}}
        }));
        let fields: std::collections::BTreeSet<_> =
            projection.as_object().unwrap().keys().cloned().collect();
        for expected in [
            "_id", "status", "amount", "latency", "price", "qty", "x", "y", "level", "ts",
        ] {
            assert!(
                fields.contains(expected),
                "missing projection field {expected}: {fields:?}"
            );
        }
        assert!(!fields.contains("$$ROOT"));
    }
}
