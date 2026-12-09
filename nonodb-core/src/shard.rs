//! Phase 1 logical sharding for columnar collections.
//!
//! A logical collection owns independent LMDB environments. Point operations
//! route by `_id`; writes that would touch multiple shards are rejected. This
//! module deliberately exposes sharding in the type so callers can see when a
//! query becomes scatter-gather.

use std::collections::{BTreeMap, HashSet};
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use fs2::FileExt;

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

use crate::columnar::Settings as ColumnarSettings;
use crate::cypher::CypherOptions;
use crate::error::{Error, Result};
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
        Ok(())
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

    /// Opens an existing logical collection without taking the catalog lock or
    /// performing any write-side repair/count reconciliation. Read queries only.
    pub fn open_read_only(root: impl AsRef<Path>, name: &str) -> Result<Self> {
        let database_root = root.as_ref().to_path_buf();
        let root = database_root.join(name);
        let catalog = read_catalog(&root)?;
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
        let collection = Self::open(&database_root, name)?;
        let repaired = before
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
            ShardKey::Hash => (stable_hash(id) % shards) as usize,
            ShardKey::Suffix => id
                .rsplit_once("-s")
                .and_then(|(_, suffix)| suffix.parse::<usize>().ok())
                .filter(|shard| (*shard as u64) < shards)
                .unwrap_or_else(|| (stable_hash(id) % shards) as usize),
        }
    }

    fn shard_for(&self, id: &str) -> usize {
        self.route_shard(id)
    }

    pub fn collection(&self, shard: usize) -> Result<&crate::Collection<'static>> {
        Ok(&self.collections[shard])
    }

    pub fn insert_one(&self, mut doc: Value) -> Result<String> {
        let id = ensure_doc_id(&mut doc)?;
        let shard = self.shard_for(&id);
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
    }

    pub fn insert_many(&self, docs: &[Value]) -> Result<Vec<String>> {
        // Reserve the encoded input size before cloning documents into
        // per-shard batches. This keeps a large batch from becoming an
        // unbounded allocation on a constrained host.
        let estimated = docs.iter().try_fold(64u64 * 1024, |total, doc| {
            let bytes = serde_json::to_vec(doc)?.len() as u64;
            Ok::<u64, Error>(total.saturating_add(bytes).saturating_add(256))
        })?;
        let _budget = crate::memory::global().reserve("sharded_insert_many", estimated)?;

        let mut by_shard: BTreeMap<usize, Vec<Value>> = BTreeMap::new();
        for doc in docs {
            let mut doc = doc.clone();
            let id = ensure_doc_id(&mut doc)?;
            by_shard.entry(self.shard_for(&id)).or_default().push(doc);
        }
        let mut out = Vec::with_capacity(docs.len());
        let mut errors = Vec::new();
        std::thread::scope(|scope| {
            let mut handles = Vec::with_capacity(by_shard.len());
            for (shard, rows) in by_shard {
                let store = &self.stores[shard];
                let collection_name = &self.catalog.collection;
                let replication = self.replication.clone();
                handles.push(scope.spawn(move || -> Result<Vec<String>> {
                    let mut wtxn = store.write_txn()?;
                    let collection = store.collection_in(&mut wtxn, collection_name)?;
                    let ids = collection.insert_many_txn(&mut wtxn, &rows)?;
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
                    wtxn.commit()?;
                    Ok(ids)
                }));
            }
            for handle in handles {
                match handle.join() {
                    Ok(Ok(ids)) => out.extend(ids),
                    Ok(Err(error)) => errors.push(error),
                    Err(_) => errors.push(Error::Query("shard writer panicked".into())),
                }
            }
        });
        if let Some(error) = errors.into_iter().next() {
            return Err(error);
        }
        Ok(out)
    }

    pub fn find_by_key(&self, id: &str) -> Result<Option<Value>> {
        self.collection(self.shard_for(id))?.find_by_key(id)
    }

    /// Ordered point lookup by `_id` or a unique index.
    ///
    /// `_id` keys route to exactly one shard. Other keys are looked up on every
    /// shard and the first non-null result is kept; local unique indexes cannot
    /// prove global uniqueness, so callers see deterministic first-shard wins
    /// rather than a silently duplicated cross-shard answer.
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
                let (rows, shard_stats) = self
                    .collection(self.shard_for(id))?
                    .lookup_fields_report(by, values, projection)?;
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
                let (rows, shard_stats) =
                    self.collection(shard)?
                        .lookup_fields_report(by, &shard_values, projection)?;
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
                let (rows, shard_stats) = self
                    .collection(shard)?
                    .lookup_fields_report(by, values, projection)?;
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

    /// Runs time-series retention on every shard with one shared cutoff.
    ///
    /// Shards of a logical collection are generic columnar stores, so a
    /// time-series cut is a normal delete by the configured time field. The
    /// same filter and cutoff is sent to every shard; the report aggregates
    /// the shard results in shard-id order.
    pub fn retain_timeseries(&self, before_ms: i64) -> Result<crate::timeseries::RetainReport> {
        let settings = self.catalog.timeseries.as_ref().ok_or_else(|| {
            Error::Query(format!(
                "collection `{}` is not a time-series collection",
                self.catalog.collection
            ))
        })?;
        // Event times use Unix milliseconds. A non-positive cutoff is before
        // the supported epoch, so the pass cannot match any row; avoid a full
        // collection scan for the common "retain everything older than 1970"
        // probe while still reporting the exact remaining count.
        if before_ms <= 0 {
            let mut total = crate::timeseries::RetainReport::default();
            for store in &self.stores {
                total.remaining_rows = total.remaining_rows.saturating_add(
                    store
                        .collection(&self.catalog.collection)?
                        .count(&json!({}))? as u64,
                );
            }
            return Ok(total);
        }
        let field = settings.time_field.clone();
        let cutoff = crate::date::canonical(before_ms);
        let date_filter = json!({ field.clone(): { "$lt": cutoff } });
        let numeric_filter = json!({ field: { "$lt": before_ms } });
        let mut total = crate::timeseries::RetainReport::default();
        for store in &self.stores {
            let collection = store.collection(&self.catalog.collection)?;
            let date_rows = collection.delete(&date_filter, true)? as u64;
            let numeric_rows = collection.delete(&numeric_filter, true)? as u64;
            total.dropped_rows = total
                .dropped_rows
                .saturating_add(date_rows)
                .saturating_add(numeric_rows);
            total.remaining_rows = total
                .remaining_rows
                .saturating_add(collection.count(&json!({}))? as u64);
        }
        Ok(total)
    }

    /// Seals open buckets on every shard.
    pub fn seal(&self) -> Result<usize> {
        let mut total = 0usize;
        for store in &self.stores {
            total = total.saturating_add(store.seal_columnar(&self.catalog.collection)?);
        }
        Ok(total)
    }

    /// Compacts every shard serially. The global memory budget in each
    /// compact prevents a multi-shard OOM.
    pub fn compact(&self) -> Result<usize> {
        let mut total = 0usize;
        for store in &self.stores {
            total = total.saturating_add(store.compact_columnar(&self.catalog.collection)?);
        }
        Ok(total)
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
            .map(|shard| self.collection(shard)?.count(filter))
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
    /// the shards that already succeeded on a best-effort basis.
    pub fn create_index(&self, spec: &IndexSpec) -> Result<()> {
        if spec.fields.is_empty() {
            return Err(Error::Query("index requires at least one field".into()));
        }
        let name = if spec.name.is_empty() {
            spec.fields.join("+")
        } else {
            spec.name.clone()
        };
        let mut present = Vec::with_capacity(self.stores.len());
        for shard in 0..self.stores.len() {
            let indexes = self.collection(shard)?.list_indexes()?;
            present.push(indexes.iter().any(|(existing, _)| existing == &name));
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
            match self
                .collection(shard)?
                .create_indexes(std::slice::from_ref(spec))
            {
                Ok(()) => created.push(shard),
                Err(error) => {
                    for rollback in created {
                        if let Ok(collection) = self.collection(rollback) {
                            let _ = collection.drop_index(&name);
                        }
                    }
                    return Err(error);
                }
            }
        }
        self.record_indexes()?;
        Ok(())
    }

    /// Drops an index from every shard. Returns whether it existed anywhere.
    pub fn drop_index(&self, name: &str) -> Result<bool> {
        let mut dropped = false;
        for shard in 0..self.stores.len() {
            dropped |= self.collection(shard)?.drop_index(name)?;
        }
        if dropped {
            self.record_indexes()?;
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
            return self.collection(self.shard_for(&id))?.find(query);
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
            rows.extend(self.collection(shard)?.find(&local)?);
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
        let per_shard_limit = query
            .skip
            .saturating_add(global_limit)
            .min(crate::collection::max_find_docs());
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

    pub fn aggregate(&self, pipeline: &[Value]) -> Result<Vec<Value>> {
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

    fn aggregate_grouped(
        &self,
        filter: &Value,
        group: &Value,
        sort: &[(String, i32)],
        skip: usize,
        limit: Option<usize>,
    ) -> Result<Vec<Value>> {
        let (partial, plans) = build_group_plan(group)?;
        let mut partial_pipeline = Vec::new();
        if filter.as_object().is_some_and(|object| !object.is_empty()) {
            partial_pipeline.push(json!({"$match": filter}));
        }
        partial_pipeline.push(json!({"$group": partial}));

        if std::env::var("NONODB_AGGREGATE_ALLOW_SCAN").ok().as_deref() != Some("1") {
            if !crate::columnar::filter_is_empty(filter) {
                return Err(Error::GroupSidecarNotMaterialized(
                    "filtered `$match` + `$group` cannot use the unfiltered materialized sidecar; remove the filter, or set NONODB_AGGREGATE_ALLOW_SCAN=1 for an explicit general scan".into(),
                ));
            }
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
        for collection in &self.collections {
            total = total.saturating_add(collection.update(filter, update, true)?);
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
        for collection in &self.collections {
            total = total.saturating_add(collection.delete(filter, true)?);
        }
        Ok(total)
    }

    pub fn create_text_index(&self, field: &str) -> Result<()> {
        for collection in &self.collections {
            collection.create_text_index(field)?;
        }
        Ok(())
    }

    pub fn drop_text_index(&self, field: &str) -> Result<bool> {
        let mut dropped = false;
        for collection in &self.collections {
            dropped |= collection.drop_text_index(field)?;
        }
        Ok(dropped)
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
        for collection in &self.collections {
            collection.create_fuzzy_index(field)?;
        }
        Ok(())
    }

    pub fn drop_fuzzy_index(&self, field: &str) -> Result<bool> {
        let mut dropped = false;
        for collection in &self.collections {
            dropped |= collection.drop_fuzzy_index(field)?;
        }
        Ok(dropped)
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
        for collection in &self.collections {
            collection.create_vector_index(field, dims, metric)?;
        }
        Ok(())
    }

    pub fn drop_vector_index(&self, field: &str) -> Result<bool> {
        let mut dropped = false;
        for collection in &self.collections {
            dropped |= collection.drop_vector_index(field)?;
        }
        Ok(dropped)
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
        for collection in &self.collections {
            collection.create_search_index(def)?;
        }
        Ok(())
    }

    pub fn drop_search_index(&self, kind: SearchKind, name: &str) -> Result<bool> {
        let mut dropped = false;
        for collection in &self.collections {
            dropped |= collection.drop_search_index(kind, name)?;
        }
        Ok(dropped)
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
        for collection in &self.collections {
            rows.extend(collection.search(field, query, filter, 0, take)?);
        }
        rows.sort_by(|left, right| {
            let a = left.get("_score").and_then(Value::as_f64).unwrap_or(0.0);
            let b = right.get("_score").and_then(Value::as_f64).unwrap_or(0.0);
            b.partial_cmp(&a).unwrap_or(std::cmp::Ordering::Equal)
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
        for collection in &self.collections {
            rows.extend(collection.fuzzy_search(field, query, max_distance, filter, limit)?);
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
            a.partial_cmp(&b).unwrap_or(std::cmp::Ordering::Equal)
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
        for collection in &self.collections {
            rows.extend(collection.vector_search(field, query, filter, 0, take)?);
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
            a.partial_cmp(&b).unwrap_or(std::cmp::Ordering::Equal)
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
        let mut merged =
            self.fan_out_graph(|collection| collection.hybrid_search(options.clone()))?;
        if let Some(items) = merged.get_mut("items").and_then(Value::as_array_mut) {
            items.sort_by(|left, right| {
                let a = left.get("score").and_then(Value::as_f64).unwrap_or(0.0);
                let b = right.get("score").and_then(Value::as_f64).unwrap_or(0.0);
                b.partial_cmp(&a).unwrap_or(std::cmp::Ordering::Equal)
            });
            items.truncate(limit);
        }
        Ok(merged)
    }

    pub fn search_all(&self, request: &SearchAllRequest) -> Result<crate::SearchAllResponse> {
        let limit = request.limit.unwrap_or(10).min(1000);
        let mut per_shard = request.clone();
        per_shard.skip = 0;
        per_shard.limit = Some(request.skip.saturating_add(limit));
        let mut results = Vec::new();
        let mut sources: Vec<String> = Vec::new();
        let mut candidate_count = 0usize;
        let mut mode = request.mode;
        let mut rrf_k = 0usize;
        for collection in &self.collections {
            let rtxn = collection.env().read_txn()?;
            let out = collection.search_all_in(&rtxn, &per_shard)?;
            rtxn.commit()?;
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
            b.partial_cmp(&a).unwrap_or(std::cmp::Ordering::Equal)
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

    pub fn reindex(&self) -> Result<Value> {
        let mut total = 0usize;
        for collection in &self.collections {
            let report = collection.reindex()?;
            total = total
                .saturating_add(report.secondary.len())
                .saturating_add(report.text.len())
                .saturating_add(report.fuzzy.len())
                .saturating_add(report.vector.len());
        }
        Ok(json!({"reindexed": total}))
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
    Avg { sum: String, count: String },
}

#[derive(Debug, Clone)]
struct GroupPlan {
    field: String,
    merge: GroupMerge,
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
                partial.insert(count.clone(), json!({"$sum": 1}));
                GroupMerge::Avg { sum, count }
            }
            other => {
                return Err(Error::ShardedUnsupported {
                    operation: other.to_string(),
                    reason: "$group accumulator is not mergeable".into(),
                })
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

fn compare_json(left: &Value, right: &Value) -> std::cmp::Ordering {
    match (left, right) {
        (Value::Number(a), Value::Number(b)) => a
            .as_f64()
            .partial_cmp(&b.as_f64())
            .unwrap_or(std::cmp::Ordering::Equal),
        (Value::String(a), Value::String(b)) => a.cmp(b),
        (Value::Bool(a), Value::Bool(b)) => a.cmp(b),
        (Value::Null, Value::Null) => std::cmp::Ordering::Equal,
        (Value::Null, _) => std::cmp::Ordering::Less,
        (_, Value::Null) => std::cmp::Ordering::Greater,
        _ => left.to_string().cmp(&right.to_string()),
    }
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
                object.insert(plan.field.clone(), json!(total));
            }
            GroupMerge::Min => {
                if let Some(value) = incoming.get(&plan.field) {
                    if object
                        .get(&plan.field)
                        .is_none_or(|current| compare_json(value, current).is_lt())
                    {
                        object.insert(plan.field.clone(), value.clone());
                    }
                }
            }
            GroupMerge::Max => {
                if let Some(value) = incoming.get(&plan.field) {
                    if object
                        .get(&plan.field)
                        .is_none_or(|current| compare_json(value, current).is_gt())
                    {
                        object.insert(plan.field.clone(), value.clone());
                    }
                }
            }
            GroupMerge::Avg { sum, count } => {
                let sum_value = number(object.get(sum)) + number(incoming.get(sum));
                let count_value = number(object.get(count)) + number(incoming.get(count));
                object.insert(sum.clone(), json!(sum_value));
                object.insert(count.clone(), json!(count_value));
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
        if let GroupMerge::Avg { sum, count } = &plan.merge {
            let denominator = number(object.get(count));
            let value = if denominator == 0.0 {
                Value::Null
            } else {
                json!(number(object.get(sum)) / denominator)
            };
            object.insert(plan.field.clone(), value);
            object.remove(sum);
            object.remove(count);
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
}
