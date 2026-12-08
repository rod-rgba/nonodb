//! Per-shard replication for sharded (columnar) collections.
//!
//! Sharded collections own one LMDB environment per shard.  Each shard
//! environment already contains its own `_replication` sub-database and its
//! own local sequence, so a shard write and its log entry are committed by the
//! same LMDB transaction.  There is intentionally no global sequence and no
//! coordinator: the shard is the unit of ordering.
//!
//! This module is the offline/operator side of that design.  It discovers the
//! shard layout below a data root, reads per-shard heads and applied cursors,
//! applies contiguous shard transactions to a replica, performs a full-root
//! bootstrap/resync, computes the global prune watermark and performs the
//! manual, fenced promotion checks.  Transport (a local directory or a remote
//! tunnel exposing the same files) is deliberately outside this module.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::replication::ReplicationChange;
use crate::shard::{read_catalog, write_catalog};
use crate::{Error, Result, Store};

/// File that records the operator-visible replication role/epoch of a replica
/// root.  It is written before any writer is allowed to accept on a promoted
/// replica and is never part of the shard data itself.
pub const REPLICA_CATALOG_FILE: &str = "replication-catalog.json";
/// Legacy peer-fencing token file accepted by the daemon.
pub const PEER_TOKEN_FILE: &str = "cluster-peer-token";
/// Prefix of shard directories created by `ShardedCollection`.
pub const SHARD_DIR_PREFIX: &str = "shard-";

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

/// Explicitly releases an LMDB environment.  heed keeps an environment handle
/// in its process-wide registry until `prepare_for_closing` is called, so
/// callers that may reopen the same shard in one process must use this helper.
fn close_store(store: Store) {
    let env = store.env().clone();
    drop(store);
    env.prepare_for_closing().wait();
}

/// One physical shard discovered below a data root.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ShardLocation {
    /// Database directory name (`default` when the root itself is a database).
    pub database: String,
    /// Logical collection name.
    pub collection: String,
    /// Physical shard id from `catalog.json`.
    pub shard: usize,
    /// Catalog directory (the logical collection root).
    pub collection_root: PathBuf,
    /// Database root that owns `collection_root`.
    pub database_root: PathBuf,
    /// Absolute shard environment directory.
    pub path: PathBuf,
    /// Path relative to the data root.  This is the stable replication key.
    pub relative: String,
}

impl ShardLocation {
    pub fn key(&self) -> String {
        format!("{}/{}/{}", self.database, self.collection, self.shard)
    }

    pub fn store_key(&self) -> String {
        self.relative.clone()
    }
}

/// Per-shard progress used by status, lag and promotion.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ShardProgress {
    pub database: String,
    pub collection: String,
    pub shard: usize,
    pub relative: String,
    pub origin: Option<String>,
    pub epoch: u64,
    pub head: u64,
    pub applied: u64,
    pub lag: u64,
    pub replica_present: bool,
}

impl ShardProgress {
    pub fn key(&self) -> String {
        format!("{}/{}/{}", self.database, self.collection, self.shard)
    }
}

/// Aggregate per-shard status.  `max_lag` is the value an operator alert uses.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LagReport {
    pub shards: Vec<ShardProgress>,
    pub max_lag: u64,
    pub watermark: u64,
    pub caught_up: bool,
    pub generated_at_ms: u64,
}

impl LagReport {
    pub fn lagging_shard(&self) -> Option<&ShardProgress> {
        self.shards.iter().find(|shard| shard.lag > 0)
    }

    pub fn max_lag_shard(&self) -> Option<&ShardProgress> {
        self.shards.iter().max_by_key(|shard| shard.lag)
    }

    pub fn to_json(&self) -> serde_json::Value {
        json!({
            "shards": self.shards,
            "max_lag": self.max_lag,
            "watermark": self.watermark,
            "caught_up": self.caught_up,
            "generated_at_ms": self.generated_at_ms,
        })
    }
}

/// Replica role/epoch catalog written by promotion and prune.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ReplicaCatalog {
    pub version: u32,
    pub role: String,
    pub epoch: u64,
    pub origin: Option<String>,
    pub node_id: Option<String>,
    pub watermark: u64,
    pub promoted_at_ms: u64,
    pub fenced: bool,
    pub peer_token_sha256: Option<String>,
    pub shards: BTreeMap<String, ReplicaShardState>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct ReplicaShardState {
    pub head: u64,
    pub applied: u64,
    pub lag: u64,
    pub epoch: u64,
}

impl Default for ReplicaCatalog {
    fn default() -> Self {
        Self {
            version: 1,
            role: "replica".into(),
            epoch: 0,
            origin: None,
            node_id: None,
            watermark: 0,
            promoted_at_ms: 0,
            fenced: false,
            peer_token_sha256: None,
            shards: BTreeMap::new(),
        }
    }
}

impl ReplicaCatalog {
    pub fn from_report(report: &LagReport, origin: Option<String>) -> Self {
        let mut shards = BTreeMap::new();
        for shard in &report.shards {
            shards.insert(
                shard.key(),
                ReplicaShardState {
                    head: shard.head,
                    applied: shard.applied,
                    lag: shard.lag,
                    epoch: shard.epoch,
                },
            );
        }
        Self {
            version: 1,
            role: "replica".into(),
            epoch: 0,
            origin,
            node_id: None,
            watermark: report.watermark,
            promoted_at_ms: 0,
            fenced: false,
            peer_token_sha256: None,
            shards,
        }
    }

    pub fn refresh_shards(&mut self, report: &LagReport) {
        self.shards.clear();
        for shard in &report.shards {
            self.shards.insert(
                shard.key(),
                ReplicaShardState {
                    head: shard.head,
                    applied: shard.applied,
                    lag: shard.lag,
                    epoch: shard.epoch,
                },
            );
        }
        self.watermark = report.watermark;
    }
}

/// Result of applying shard logs to a replica root.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct SyncReport {
    pub source: String,
    pub replica: String,
    pub origin: Option<String>,
    pub full_root_copy: bool,
    pub shards_before: Vec<ShardProgress>,
    pub shards_after: Vec<ShardProgress>,
    pub applied_transactions: u64,
    pub copied_shards: usize,
    pub max_lag_before: u64,
    pub max_lag_after: u64,
    pub watermark: u64,
}

/// Result of a hard resync (all shard directories removed, then recopied).
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct ResyncReport {
    pub cleared_shards: usize,
    pub cleared_collections: usize,
    pub synced: SyncReport,
}

/// Result of prune.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct PruneReport {
    pub watermark: u64,
    pub pruned_records: u64,
    pub shards: Vec<ShardPrune>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ShardPrune {
    pub key: String,
    pub applied: u64,
    pub pruned: u64,
}

/// Proof that the old primary was fenced before promotion.  The proof is
/// produced by the caller (the CLI rotates a peer token) and must be present
/// for a promotion to succeed.  The library never guesses fencing.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct FencingProof {
    pub method: String,
    pub peer_token_sha256: String,
    pub fenced_at_ms: u64,
}

/// Result of a manual promotion.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PromotionReport {
    pub promoted: bool,
    pub role: String,
    pub epoch: u64,
    pub node_id: String,
    pub origin: Option<String>,
    pub watermark: u64,
    pub shards: Vec<ShardProgress>,
    pub max_lag: u64,
    pub fencing: FencingProof,
}

#[derive(Debug)]
pub enum PromotionError {
    NotCaughtUp {
        shard: String,
        lag: u64,
        applied: u64,
        head: u64,
        report: LagReport,
    },
    FencingRequired,
    EpochMismatch {
        expected: u64,
        actual: u64,
    },
    Other(String),
}

impl std::fmt::Display for PromotionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotCaughtUp { shard, lag, .. } => write!(
                f,
                "promotion refused: shard `{shard}` lags by {lag} sequences"
            ),
            Self::FencingRequired => write!(
                f,
                "promotion refused: old primary could not be fenced (peer token rotation is required)"
            ),
            Self::EpochMismatch { expected, actual } => write!(
                f,
                "promotion refused: expected epoch {expected}, replica catalog epoch is {actual}"
            ),
            Self::Other(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for PromotionError {}

fn relative_string(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

fn safe_component(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('.')
        && !name.contains('/')
        && !name.contains('\\')
        && !name.contains('\0')
}

/// Recursively finds every `catalog.json` below `root` without following
/// symlinks and without descending into shard data directories.
pub fn discover_shards(root: impl AsRef<Path>) -> Result<Vec<ShardLocation>> {
    let root = root.as_ref();
    if !root.is_dir() {
        return Err(Error::Query(format!(
            "data root is not a directory: {}",
            root.display()
        )));
    }
    let mut catalogs = Vec::new();
    find_catalogs(root, 0, &mut catalogs)?;
    catalogs.sort();
    let mut out = Vec::new();
    for collection_root in catalogs {
        let catalog = read_catalog(&collection_root)?;
        let database_root = collection_root
            .parent()
            .filter(|parent| *parent != root)
            .unwrap_or(root)
            .to_path_buf();
        let database = if database_root == root {
            "default".to_string()
        } else {
            database_root
                .file_name()
                .and_then(|name| name.to_str())
                .filter(|name| !name.is_empty())
                .unwrap_or("default")
                .to_string()
        };
        for shard in &catalog.shards {
            let mut shard_path = catalog.shard_path(&database_root, shard);
            if !shard_path.join("data.mdb").is_file() {
                let direct = catalog.shard_path(&collection_root, shard);
                if direct.join("data.mdb").is_file() {
                    shard_path = direct;
                }
            }
            out.push(ShardLocation {
                database: database.clone(),
                collection: catalog.name.clone(),
                shard: shard.id,
                collection_root: collection_root.clone(),
                database_root: database_root.clone(),
                relative: relative_string(root, &shard_path),
                path: shard_path,
            });
        }
    }
    out.sort_by_key(|left| left.key());
    Ok(out)
}

fn find_catalogs(path: &Path, depth: usize, out: &mut Vec<PathBuf>) -> Result<()> {
    if depth > 4 {
        return Ok(());
    }
    let entries = match fs::read_dir(path) {
        Ok(entries) => entries,
        Err(_) => return Ok(()),
    };
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_string();
        if !entry.file_type()?.is_dir() {
            continue;
        }
        if name == ".node"
            || name == "seg"
            || name == "search"
            || name == "vector-ann"
            || name == "backups"
            || name == "backup-keys"
            || name.starts_with(SHARD_DIR_PREFIX)
            || name.starts_with(".bootstrap-")
        {
            continue;
        }
        let child = entry.path();
        if child.join("catalog.json").is_file() {
            out.push(child.clone());
            // A collection directory contains only shard environments plus
            // catalog/sidecar files; do not look for nested catalogs.
            continue;
        }
        find_catalogs(&child, depth + 1, out)?;
    }
    Ok(())
}

fn infer_origin(store: &Store) -> Result<Option<String>> {
    let head = store.replication_head()?;
    if head == 0 {
        return Ok(None);
    }
    Ok(store
        .replication_after(head.saturating_sub(1), 1)?
        .first()
        .map(|txn| txn.origin.clone()))
}

fn applied_for(store: &Store, origin: Option<&str>) -> Result<u64> {
    match origin {
        Some(origin) => store.replication_applied(origin),
        None => store.replication_applied_global(),
    }
}

/// Reads the last applied epoch observed on a replica shard.
fn epoch_for(store: &Store, origin: Option<&str>) -> Result<u64> {
    match origin {
        Some(origin) => store.replication_applied_epoch(origin),
        None => Ok(0),
    }
}

/// Returns per-shard head/applied/lag.  `source_root` is the authoritative
/// primary root; `replica_root` may be the same path for a local check.
pub fn shard_lag(
    source_root: impl AsRef<Path>,
    replica_root: impl AsRef<Path>,
    origin: Option<&str>,
) -> Result<LagReport> {
    let source_root = source_root.as_ref();
    let replica_root = replica_root.as_ref();
    let locations = discover_shards(source_root)?;
    let mut shards = Vec::with_capacity(locations.len());
    for location in locations {
        let source = Store::open_read_only(&location.path)?;
        let head = source.replication_head()?;
        let shard_origin = match origin {
            Some(origin) => Some(origin.to_string()),
            None => infer_origin(&source)?,
        };
        close_store(source);
        let replica_path = replica_root.join(&location.relative);
        let (applied, epoch, present) = if replica_path.join("data.mdb").is_file() {
            let replica = Store::open_read_only(&replica_path)?;
            let applied = applied_for(&replica, shard_origin.as_deref())?;
            let epoch = epoch_for(&replica, shard_origin.as_deref())?;
            close_store(replica);
            (applied, epoch, true)
        } else {
            (0, 0, false)
        };
        shards.push(ShardProgress {
            database: location.database,
            collection: location.collection,
            shard: location.shard,
            relative: location.relative,
            origin: shard_origin,
            epoch,
            head,
            applied,
            lag: head.saturating_sub(applied),
            replica_present: present,
        });
    }
    let max_lag = shards.iter().map(|shard| shard.lag).max().unwrap_or(0);
    let watermark = shards.iter().map(|shard| shard.applied).min().unwrap_or(0);
    Ok(LagReport {
        caught_up: max_lag == 0,
        shards,
        max_lag,
        watermark,
        generated_at_ms: now_ms(),
    })
}

/// Copies a consistent snapshot of one shard environment plus its sidecars to
/// `target`.  `data.mdb` uses LMDB's compacting copy so a live shard is safe.
pub fn copy_shard_environment(source: &Path, target: &Path) -> Result<()> {
    if !source.join("data.mdb").is_file() {
        return Err(Error::Query(format!(
            "missing data.mdb in shard {}",
            source.display()
        )));
    }
    fs::create_dir_all(target)?;
    let store = Store::open_read_only(source)?;
    let data = target.join("data.mdb");
    let file = store.copy_to_file(&data, crate::heed::CompactionOption::Enabled)?;
    file.sync_all()?;
    let env = store.env().clone();
    drop(store);
    env.prepare_for_closing().wait();
    copy_side_files(source, target)?;
    Ok(())
}

fn copy_side_files(source: &Path, target: &Path) -> Result<()> {
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_string();
        if name == "data.mdb"
            || name == "lock.mdb"
            || name == ".node"
            || name.starts_with("data.mdb.before-")
            || name.ends_with(".tmp")
            || name.contains(".tmp-")
        {
            continue;
        }
        let from = entry.path();
        let to = target.join(&name);
        let ty = entry.file_type()?;
        if ty.is_dir() {
            copy_tree_consistent(&from, &to)?;
        } else if ty.is_file() {
            copy_file_atomic(&from, &to)?;
        }
    }
    Ok(())
}

/// Recursively copies a tree.  Any `data.mdb` found is copied with an LMDB
/// consistent snapshot; all other files are copied atomically.
pub fn copy_tree_consistent(source: &Path, target: &Path) -> Result<()> {
    fs::create_dir_all(target)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_string();
        if name == ".node"
            || name == "lock.mdb"
            || name.starts_with("data.mdb.before-")
            || name.ends_with(".tmp")
            || name.contains(".tmp-")
            || name.starts_with(".bootstrap-")
        {
            continue;
        }
        let from = entry.path();
        let to = target.join(&name);
        let ty = entry.file_type()?;
        if ty.is_dir() {
            copy_tree_consistent(&from, &to)?;
        } else if ty.is_file() {
            if name == "data.mdb" {
                let store = Store::open_read_only(source)?;
                let file = store.copy_to_file(&to, crate::heed::CompactionOption::Enabled)?;
                file.sync_all()?;
                let env = store.env().clone();
                drop(store);
                env.prepare_for_closing().wait();
            } else {
                copy_file_atomic(&from, &to)?;
            }
        }
    }
    Ok(())
}

fn copy_file_atomic(source: &Path, target: &Path) -> Result<()> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    let temporary = target.with_file_name(format!(
        ".{}.tmp-{}",
        target
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("file"),
        std::process::id()
    ));
    fs::copy(source, &temporary)?;
    {
        let file = fs::File::open(&temporary)?;
        file.sync_all()?;
    }
    fs::rename(&temporary, target)?;
    Ok(())
}

fn set_replica_shard_state(
    path: &Path,
    origin: &str,
    applied: u64,
    head: u64,
    epoch: u64,
) -> Result<()> {
    let store = Store::open(path)?;
    store.set_replication_state(origin, applied, head, epoch)?;
    close_store(store);
    Ok(())
}

fn copy_catalog(source_root: &Path, replica_root: &Path, location: &ShardLocation) -> Result<()> {
    let source_catalog = location.collection_root.join("catalog.json");
    if !source_catalog.is_file() {
        return Ok(());
    }
    let relative_root = location
        .collection_root
        .strip_prefix(source_root)
        .unwrap_or(&location.collection_root);
    let target_root = replica_root.join(relative_root);
    fs::create_dir_all(&target_root)?;
    copy_file_atomic(&source_catalog, &target_root.join("catalog.json"))?;
    let lock = location.collection_root.join("CATALOG.lock");
    if lock.is_file() {
        copy_file_atomic(&lock, &target_root.join("CATALOG.lock"))?;
    }
    Ok(())
}

/// Applies contiguous per-shard transactions from `source_root` to
/// `replica_root`.  The apply cursor is the replica shard's persisted
/// `replication:applied:<origin>` value; it is never guessed from a head.
pub fn sync_shard_logs(
    source_root: impl AsRef<Path>,
    replica_root: impl AsRef<Path>,
    origin: Option<&str>,
    epoch: u64,
    batch: usize,
    full_root_copy: bool,
) -> Result<SyncReport> {
    let source_root = source_root.as_ref();
    let replica_root = replica_root.as_ref();
    fs::create_dir_all(replica_root)?;
    let locations = discover_shards(source_root)?;
    let before = shard_lag(source_root, replica_root, origin)?;
    let mut report = SyncReport {
        source: source_root.display().to_string(),
        replica: replica_root.display().to_string(),
        origin: origin.map(str::to_string),
        full_root_copy,
        max_lag_before: before.max_lag,
        shards_before: before.shards.clone(),
        ..Default::default()
    };
    let batch = batch.max(1);
    if full_root_copy {
        hard_resync_shards(replica_root)?;
        crate::shard_replication::full_root_copy(source_root, replica_root)?;
    }
    let mut copied_collections = Vec::new();
    for location in locations {
        let source = Store::open_read_only(&location.path)?;
        let head = source.replication_head()?;
        let shard_origin = match origin {
            Some(origin) => origin.to_string(),
            None => infer_origin(&source)?.unwrap_or_else(|| "local".to_string()),
        };
        let replica_path = replica_root.join(&location.relative);
        if full_root_copy {
            close_store(source);
            set_replica_shard_state(&replica_path, &shard_origin, head, head, epoch)?;
            report.copied_shards += 1;
        } else if !replica_path.join("data.mdb").is_file() {
            close_store(source);
            copy_shard_environment(&location.path, &replica_path)?;
            set_replica_shard_state(&replica_path, &shard_origin, head, head, epoch)?;
            report.copied_shards += 1;
        } else {
            let target = Store::open(&replica_path)?;
            let mut applied = applied_for(&target, Some(&shard_origin))?;
            if applied > head {
                return Err(Error::Query(format!(
                    "replica shard {} applied {applied} is ahead of source head {head}",
                    location.key()
                )));
            }
            while applied < head {
                let txns = source.replication_after(applied, batch)?;
                if txns.is_empty() {
                    return Err(Error::Query(format!(
                        "replication_gap: shard {} has no changes after {applied}, source head {head}",
                        location.key()
                    )));
                }
                let mut progress = 0usize;
                for txn in txns {
                    if txn.seq != applied + 1 {
                        return Err(Error::Query(format!(
                            "replication_gap: shard {} expected seq {}, got {}",
                            location.key(),
                            applied + 1,
                            txn.seq
                        )));
                    }
                    target.apply_replication_txn(&txn)?;
                    applied = txn.seq;
                    report.applied_transactions += 1;
                    progress += 1;
                }
                if progress == 0 {
                    break;
                }
            }
            target.set_replication_source_head(&shard_origin, head)?;
            close_store(target);
            close_store(source);
        }
        if !copied_collections.contains(&location.collection_root) {
            copy_catalog(source_root, replica_root, &location)?;
            copied_collections.push(location.collection_root.clone());
        }
    }
    let after = shard_lag(source_root, replica_root, origin)?;
    report.shards_after = after.shards.clone();
    report.max_lag_after = after.max_lag;
    report.watermark = after.watermark;
    let mut catalog = read_replica_catalog(replica_root)
        .unwrap_or_else(|_| ReplicaCatalog::from_report(&after, origin.map(str::to_string)));
    catalog.refresh_shards(&after);
    catalog.origin = catalog.origin.or_else(|| origin.map(str::to_string));
    let _ = write_replica_catalog(replica_root, &catalog);
    Ok(report)
}

/// Removes every shard directory below `root`.  Used by hard resync before a
/// full copy, so no stale shard data can survive.
pub fn hard_resync_shards(root: impl AsRef<Path>) -> Result<usize> {
    let root = root.as_ref();
    let mut removed = 0usize;
    let mut stack = vec![root.to_path_buf()];
    while let Some(path) = stack.pop() {
        let entries = match fs::read_dir(&path) {
            Ok(entries) => entries,
            Err(_) => continue,
        };
        for entry in entries {
            let entry = entry?;
            if !entry.file_type()?.is_dir() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            if name == ".node" {
                continue;
            }
            let child = entry.path();
            if name.starts_with(SHARD_DIR_PREFIX) && child.join("data.mdb").is_file() {
                fs::remove_dir_all(&child)?;
                removed += 1;
            } else {
                stack.push(child);
            }
        }
    }
    Ok(removed)
}

/// Copies the complete data root: every database/shard environment, catalog,
/// sidecar, auth registry inside the root and node metadata files.  `.node`
/// and LMDB lock files stay node-local.
pub fn full_root_copy(source_root: impl AsRef<Path>, replica_root: impl AsRef<Path>) -> Result<()> {
    let source_root = source_root.as_ref();
    let replica_root = replica_root.as_ref();
    if !source_root.is_dir() {
        return Err(Error::Query(format!(
            "source root is not a directory: {}",
            source_root.display()
        )));
    }
    fs::create_dir_all(replica_root)?;
    copy_tree_consistent(source_root, replica_root)?;
    Ok(())
}

/// Hard resync: remove every shard directory, then copy the full root.  After
/// the copy each replica shard's applied cursor is set to its copied head.
pub fn hard_resync(
    source_root: impl AsRef<Path>,
    replica_root: impl AsRef<Path>,
    origin: Option<&str>,
    epoch: u64,
) -> Result<ResyncReport> {
    let source_root = source_root.as_ref();
    let replica_root = replica_root.as_ref();
    let cleared_shards = hard_resync_shards(replica_root)?;
    let cleared_collections = clear_replica_collections(replica_root)?;
    full_root_copy(source_root, replica_root)?;
    let locations = discover_shards(source_root)?;
    for location in &locations {
        let source = Store::open_read_only(&location.path)?;
        let head = source.replication_head()?;
        let shard_origin = match origin {
            Some(origin) => origin.to_string(),
            None => infer_origin(&source)?.unwrap_or_else(|| "local".to_string()),
        };
        close_store(source);
        let replica_path = replica_root.join(&location.relative);
        set_replica_shard_state(&replica_path, &shard_origin, head, head, epoch)?;
    }
    let synced = sync_shard_logs(source_root, replica_root, origin, epoch, 500, false)?;
    Ok(ResyncReport {
        cleared_shards,
        cleared_collections,
        synced,
    })
}

fn clear_replica_collections(root: &Path) -> Result<usize> {
    let mut catalogs = Vec::new();
    find_catalogs(root, 0, &mut catalogs)?;
    for collection_root in &catalogs {
        for name in ["catalog.json", "CATALOG.lock"] {
            let _ = fs::remove_file(collection_root.join(name));
        }
    }
    Ok(catalogs.len())
}

/// Computes the global prune watermark as the minimum applied sequence across
/// all shards, prunes each shard log through that watermark and records it in
/// the replica catalog.  A caller-supplied `through` may only lower it.
pub fn prune_replication_through(
    root: impl AsRef<Path>,
    origin: Option<&str>,
    through: Option<u64>,
) -> Result<PruneReport> {
    let root = root.as_ref();
    let locations = discover_shards(root)?;
    let mut applied = Vec::with_capacity(locations.len());
    for location in &locations {
        let store = Store::open_read_only(&location.path)?;
        let seq = applied_for(&store, origin)?;
        close_store(store);
        applied.push((location.clone(), seq));
    }
    let mut watermark = applied.iter().map(|(_, seq)| *seq).min().unwrap_or(0);
    if let Some(through) = through {
        watermark = watermark.min(through);
    }
    let mut report = PruneReport {
        watermark,
        ..Default::default()
    };
    for (location, seq) in applied {
        let store = Store::open(&location.path)?;
        let pruned = store.prune_replication_through(watermark)? as u64;
        close_store(store);
        report.pruned_records += pruned;
        report.shards.push(ShardPrune {
            key: location.key(),
            applied: seq,
            pruned,
        });
    }
    let mut catalog = read_replica_catalog(root).unwrap_or_default();
    catalog.watermark = watermark;
    let _ = write_replica_catalog(root, &catalog);
    Ok(report)
}

pub fn read_replica_catalog(root: impl AsRef<Path>) -> Result<ReplicaCatalog> {
    let path = root.as_ref().join(REPLICA_CATALOG_FILE);
    if !path.is_file() {
        return Ok(ReplicaCatalog::default());
    }
    let raw = fs::read(&path)?;
    Ok(serde_json::from_slice(&raw)?)
}

pub fn write_replica_catalog(root: impl AsRef<Path>, catalog: &ReplicaCatalog) -> Result<()> {
    let root = root.as_ref();
    fs::create_dir_all(root)?;
    let path = root.join(REPLICA_CATALOG_FILE);
    let temporary = root.join(format!("{REPLICA_CATALOG_FILE}.tmp"));
    let raw = serde_json::to_vec_pretty(catalog)?;
    {
        let mut file = fs::File::create(&temporary)?;
        file.write_all(&raw)?;
        file.sync_all()?;
    }
    fs::rename(&temporary, &path)?;
    #[cfg(unix)]
    {
        let _ = fs::File::open(root)?.sync_all();
    }
    Ok(())
}

/// Writes the promotion epoch into every replica collection catalog.  This is
/// the durable "epoch bump" that must be visible before a writer accepts.
pub fn bump_replica_catalog_epochs(root: impl AsRef<Path>, epoch: u64) -> Result<usize> {
    let root = root.as_ref();
    let mut catalogs = Vec::new();
    find_catalogs(root, 0, &mut catalogs)?;
    let mut updated = 0usize;
    for collection_root in catalogs {
        let mut catalog = read_catalog(&collection_root)?;
        if catalog.replication_epoch == epoch {
            continue;
        }
        catalog.replication_epoch = epoch;
        catalog.next_version();
        write_catalog(&collection_root, &catalog)?;
        updated += 1;
    }
    Ok(updated)
}

/// Manual promotion.  It prints/returns per-shard progress, refuses when any
/// shard lags (naming the shard), requires fencing proof, and writes the new
/// epoch before returning success.
pub fn promote_replica(
    source_root: impl AsRef<Path>,
    replica_root: impl AsRef<Path>,
    origin: Option<&str>,
    expected_epoch: u64,
    node_id: &str,
    fencing: Option<FencingProof>,
) -> std::result::Result<PromotionReport, PromotionError> {
    let source_root = source_root.as_ref();
    let replica_root = replica_root.as_ref();
    let report = shard_lag(source_root, replica_root, origin)
        .map_err(|error| PromotionError::Other(error.to_string()))?;
    if let Some(shard) = report.lagging_shard() {
        return Err(PromotionError::NotCaughtUp {
            shard: shard.key(),
            lag: shard.lag,
            applied: shard.applied,
            head: shard.head,
            report,
        });
    }
    let Some(fencing) = fencing else {
        return Err(PromotionError::FencingRequired);
    };
    let mut catalog = read_replica_catalog(replica_root)
        .map_err(|error| PromotionError::Other(error.to_string()))?;
    if expected_epoch != catalog.epoch {
        return Err(PromotionError::EpochMismatch {
            expected: expected_epoch,
            actual: catalog.epoch,
        });
    }
    let epoch = catalog.epoch.saturating_add(1).max(1);
    let origin = catalog
        .origin
        .clone()
        .or_else(|| origin.map(str::to_string))
        .or_else(|| report.shards.iter().find_map(|shard| shard.origin.clone()));
    catalog.role = "primary".into();
    catalog.epoch = epoch;
    catalog.origin = origin.clone();
    catalog.node_id = Some(node_id.to_string());
    catalog.promoted_at_ms = now_ms();
    catalog.fenced = true;
    catalog.peer_token_sha256 = Some(fencing.peer_token_sha256.clone());
    catalog.refresh_shards(&report);
    // Catalog epoch bump first, then the role marker.  A crash between the two
    // leaves the replica non-writable (role file still says replica), which is
    // safe and repeatable.
    bump_replica_catalog_epochs(replica_root, epoch)
        .map_err(|error| PromotionError::Other(error.to_string()))?;
    write_replica_catalog(replica_root, &catalog)
        .map_err(|error| PromotionError::Other(error.to_string()))?;
    Ok(PromotionReport {
        promoted: true,
        role: "primary".into(),
        epoch,
        node_id: node_id.to_string(),
        origin,
        watermark: report.watermark,
        shards: report.shards,
        max_lag: report.max_lag,
        fencing,
    })
}

/// Returns a sorted checksum of all `_id` values in a shard or single
/// collection.  Used by acceptance evidence for divergence detection.
pub fn sorted_id_checksum(store: &Store, collection: &str) -> Result<(u64, String)> {
    use sha2::{Digest, Sha256};
    let collection = store.collection(collection)?;
    let mut ids = Vec::new();
    let query = crate::FindQuery {
        filter: json!({}),
        projection: Some(json!({"_id": 1})),
        sort: Vec::new(),
        skip: 0,
        limit: None,
        comment: None,
        max_time_ms: None,
        hint: None,
    };
    for doc in collection.find(&query)? {
        if let Some(id) = doc.get("_id") {
            ids.push(match id {
                serde_json::Value::String(value) => value.clone(),
                other => other.to_string(),
            });
        }
    }
    ids.sort();
    let mut hasher = Sha256::new();
    for id in &ids {
        hasher.update(id.as_bytes());
        hasher.update(b"\n");
    }
    Ok((ids.len() as u64, hex(&hasher.finalize())))
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// Builds a `ReplicationChange` for a document operation in a shard.
pub fn document_change(
    collection: &str,
    op: &str,
    id: &str,
    before: Option<serde_json::Value>,
    after: Option<serde_json::Value>,
) -> ReplicationChange {
    ReplicationChange {
        collection: collection.to_string(),
        op: op.to_string(),
        id: id.to_string(),
        before,
        after,
        vault: false,
        ttl_at: None,
    }
}

/// Verifies that a path is safe to receive during a remote root sync.
pub fn safe_relative_path(raw: &str) -> Option<PathBuf> {
    let path = Path::new(raw);
    if path.is_absolute() {
        return None;
    }
    let mut clean = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => {
                let part = part.to_string_lossy();
                if !safe_component(&part) && part != "data.mdb" && part != "CATALOG.lock" {
                    return None;
                }
                clean.push(part.as_ref());
            }
            Component::CurDir => {}
            _ => return None,
        }
    }
    (!clean.as_os_str().is_empty()).then_some(clean)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shard::ShardCatalog;

    fn make_shards(root: &Path) -> Vec<PathBuf> {
        let database_root = root.to_path_buf();
        let collection_root = database_root.join("docs");
        std::fs::create_dir_all(&collection_root).unwrap();
        let mut shards = Vec::new();
        let mut paths = Vec::new();
        for id in 0..3usize {
            let path = collection_root.join(format!("shard-{id:04}"));
            std::fs::create_dir_all(&path).unwrap();
            let store = Store::open_with_map_size(&path, 32 * 1024 * 1024).unwrap();
            store
                .create_columnar_collection("docs", &Default::default())
                .unwrap();
            store.ensure_columnar_count("docs").unwrap();
            close_store(store);
            shards.push(crate::shard::ShardEntry {
                id,
                path: format!("docs/shard-{id:04}"),
                rows: 0,
                state: crate::shard::ShardState::Active,
            });
            paths.push(path);
        }
        let catalog = ShardCatalog {
            schema: crate::shard::CATALOG_SCHEMA,
            version: 1,
            name: "docs".into(),
            collection: "docs".into(),
            profile: "columnar".into(),
            settings: Default::default(),
            map_size: 32 * 1024 * 1024,
            key: crate::shard::ShardKey::Hash,
            routing_epoch: 1,
            state: crate::shard::CatalogState::Active,
            ttl_seconds: None,
            ttl_field: None,
            ttl_purge_history: false,
            write_profile: String::new(),
            timeseries: None,
            history_max_versions: None,
            indexes: Some(vec![Vec::new(); 3]),
            repair_required: false,
            replication_epoch: 0,
            shards,
            health: Default::default(),
        };
        write_catalog(&collection_root, &catalog).unwrap();
        std::fs::write(collection_root.join("CATALOG.lock"), b"").unwrap();
        paths
    }

    #[test]
    fn discovers_per_shard_local_sequences() {
        let dir = tempfile::tempdir().unwrap();
        let paths = make_shards(dir.path());
        for (index, path) in paths.iter().enumerate() {
            let store = Store::open(path).unwrap();
            for round in 0..(index as u64 + 1) {
                let mut wtxn = store.write_txn().unwrap();
                store
                    .append_replication_txn_ops_with_epoch_in(
                        &mut wtxn,
                        "node-a",
                        1,
                        vec![document_change(
                            "docs",
                            "insert",
                            &format!("id-{index}-{round}"),
                            None,
                            Some(json!({"_id": format!("id-{index}-{round}")})),
                        )],
                        vec![crate::replication::ReplicationOp::Document { change: 0 }],
                    )
                    .unwrap();
                wtxn.commit().unwrap();
            }
            close_store(store);
        }
        let locations = discover_shards(dir.path()).unwrap();
        assert_eq!(locations.len(), 3);
        let report = shard_lag(dir.path(), dir.path(), Some("node-a")).unwrap();
        assert_eq!(report.shards.len(), 3);
        assert_eq!(report.shards[0].head, 1);
        assert_eq!(report.shards[1].head, 2);
        assert_eq!(report.shards[2].head, 3);
        // A primary has no applied cursor, so every shard reports full lag.
        assert_eq!(report.max_lag, 3);
    }

    #[test]
    fn apply_resumes_from_last_applied_seq_per_shard() {
        let dir = tempfile::tempdir().unwrap();
        let primary = dir.path().join("primary");
        let replica = dir.path().join("replica");
        std::fs::create_dir_all(&primary).unwrap();
        let paths = make_shards(&primary);
        for path in &paths {
            let store = Store::open(path).unwrap();
            for round in 0..2u64 {
                let id = format!("{}-{round}", path.file_name().unwrap().to_string_lossy());
                let mut wtxn = store.write_txn().unwrap();
                store
                    .append_replication_txn_ops_with_epoch_in(
                        &mut wtxn,
                        "node-a",
                        1,
                        vec![document_change(
                            "docs",
                            "insert",
                            &id,
                            None,
                            Some(json!({"_id": id})),
                        )],
                        vec![crate::replication::ReplicationOp::Document { change: 0 }],
                    )
                    .unwrap();
                wtxn.commit().unwrap();
            }
            close_store(store);
        }
        let first = sync_shard_logs(&primary, &replica, Some("node-a"), 1, 10, true).unwrap();
        assert_eq!(first.max_lag_after, 0);
        assert_eq!(first.applied_transactions, 0);
        for location in discover_shards(&primary).unwrap() {
            let store = Store::open(replica.join(&location.relative)).unwrap();
            assert_eq!(store.replication_applied("node-a").unwrap(), 2);
            close_store(store);
        }
        // Two more transactions on shard 1 only.
        let path = &paths[1];
        let store = Store::open(path).unwrap();
        for round in 2..4u64 {
            let id = format!("late-{round}");
            let mut wtxn = store.write_txn().unwrap();
            store
                .append_replication_txn_ops_with_epoch_in(
                    &mut wtxn,
                    "node-a",
                    1,
                    vec![document_change(
                        "docs",
                        "insert",
                        &id,
                        None,
                        Some(json!({"_id": id})),
                    )],
                    vec![crate::replication::ReplicationOp::Document { change: 0 }],
                )
                .unwrap();
            wtxn.commit().unwrap();
        }
        close_store(store);
        let second = sync_shard_logs(&primary, &replica, Some("node-a"), 1, 10, false).unwrap();
        assert_eq!(second.applied_transactions, 2);
        assert_eq!(second.max_lag_after, 0);
    }

    #[test]
    fn lag_math_reports_max_and_watermark() {
        let location = |shard: usize, head: u64, applied: u64| ShardProgress {
            database: "default".into(),
            collection: "docs".into(),
            shard,
            relative: format!("default/docs/shard-{shard:04}"),
            origin: Some("node-a".into()),
            epoch: 1,
            head,
            applied,
            lag: head.saturating_sub(applied),
            replica_present: true,
        };
        let report = LagReport {
            shards: vec![location(0, 10, 10), location(1, 20, 17), location(2, 5, 4)],
            max_lag: 3,
            watermark: 4,
            caught_up: false,
            generated_at_ms: 0,
        };
        assert_eq!(report.max_lag_shard().unwrap().shard, 1);
        assert_eq!(report.lagging_shard().unwrap().shard, 1);
        assert_eq!(report.to_json()["max_lag"], 3);
    }

    #[test]
    fn promotion_refuses_lagging_shard_and_requires_fencing() {
        let dir = tempfile::tempdir().unwrap();
        let primary = dir.path().join("primary");
        let replica = dir.path().join("replica");
        std::fs::create_dir_all(&primary).unwrap();
        let paths = make_shards(&primary);
        for path in &paths {
            let store = Store::open(path).unwrap();
            let id = format!("{}-doc", path.file_name().unwrap().to_string_lossy());
            let mut wtxn = store.write_txn().unwrap();
            store
                .append_replication_txn_ops_with_epoch_in(
                    &mut wtxn,
                    "node-a",
                    1,
                    vec![document_change(
                        "docs",
                        "insert",
                        &id,
                        None,
                        Some(json!({"_id": id})),
                    )],
                    vec![crate::replication::ReplicationOp::Document { change: 0 }],
                )
                .unwrap();
            wtxn.commit().unwrap();
            close_store(store);
        }
        sync_shard_logs(&primary, &replica, Some("node-a"), 1, 10, true).unwrap();
        let path = &paths[2];
        let store = Store::open(path).unwrap();
        let mut wtxn = store.write_txn().unwrap();
        store
            .append_replication_txn_ops_with_epoch_in(
                &mut wtxn,
                "node-a",
                1,
                vec![document_change(
                    "docs",
                    "insert",
                    "lagging",
                    None,
                    Some(json!({"_id": "lagging"})),
                )],
                vec![crate::replication::ReplicationOp::Document { change: 0 }],
            )
            .unwrap();
        wtxn.commit().unwrap();
        close_store(store);
        let error =
            promote_replica(&primary, &replica, Some("node-a"), 0, "node-b", None).unwrap_err();
        let text = error.to_string();
        assert!(text.contains("default/docs/2"), "{text}");
        let proof = FencingProof {
            method: "peer_token_rotation".into(),
            peer_token_sha256: "abc".into(),
            fenced_at_ms: 1,
        };
        let error = promote_replica(&primary, &replica, Some("node-a"), 0, "node-b", Some(proof))
            .unwrap_err();
        assert!(matches!(error, PromotionError::NotCaughtUp { .. }));
    }

    #[test]
    fn promotion_bumps_epoch_and_fences_when_caught_up() {
        let dir = tempfile::tempdir().unwrap();
        let primary = dir.path().join("primary");
        let replica = dir.path().join("replica");
        std::fs::create_dir_all(&primary).unwrap();
        let paths = make_shards(&primary);
        for path in &paths {
            let store = Store::open(path).unwrap();
            let id = format!("{}-doc", path.file_name().unwrap().to_string_lossy());
            let mut wtxn = store.write_txn().unwrap();
            store
                .append_replication_txn_ops_with_epoch_in(
                    &mut wtxn,
                    "node-a",
                    1,
                    vec![document_change(
                        "docs",
                        "insert",
                        &id,
                        None,
                        Some(json!({"_id": id})),
                    )],
                    vec![crate::replication::ReplicationOp::Document { change: 0 }],
                )
                .unwrap();
            wtxn.commit().unwrap();
            close_store(store);
        }
        sync_shard_logs(&primary, &replica, Some("node-a"), 1, 10, true).unwrap();
        let proof = FencingProof {
            method: "peer_token_rotation".into(),
            peer_token_sha256: "deadbeef".into(),
            fenced_at_ms: 2,
        };
        let error =
            promote_replica(&primary, &replica, Some("node-a"), 0, "node-b", None).unwrap_err();
        assert!(matches!(error, PromotionError::FencingRequired));
        let promoted =
            promote_replica(&primary, &replica, Some("node-a"), 0, "node-b", Some(proof)).unwrap();
        assert_eq!(promoted.epoch, 1);
        assert_eq!(promoted.max_lag, 0);
        let catalog = read_replica_catalog(&replica).unwrap();
        assert_eq!(catalog.role, "primary");
        assert_eq!(catalog.epoch, 1);
        for location in discover_shards(&replica).unwrap() {
            let catalog = read_catalog(&location.collection_root).unwrap();
            assert_eq!(catalog.replication_epoch, 1);
        }
    }

    #[test]
    fn prune_watermark_is_min_applied_and_never_above_it() {
        let dir = tempfile::tempdir().unwrap();
        let paths = make_shards(dir.path());
        for (index, path) in paths.iter().enumerate() {
            let store = Store::open(path).unwrap();
            for round in 0..(index as u64 + 2) {
                let id = format!("{index}-{round}");
                let mut wtxn = store.write_txn().unwrap();
                store
                    .append_replication_txn_ops_with_epoch_in(
                        &mut wtxn,
                        "node-a",
                        1,
                        vec![document_change(
                            "docs",
                            "insert",
                            &id,
                            None,
                            Some(json!({"_id": id})),
                        )],
                        vec![crate::replication::ReplicationOp::Document { change: 0 }],
                    )
                    .unwrap();
                wtxn.commit().unwrap();
            }
            store
                .set_replication_state("node-a", index as u64 + 1, index as u64 + 2, 1)
                .unwrap();
            close_store(store);
        }
        let report = prune_replication_through(dir.path(), Some("node-a"), Some(999)).unwrap();
        assert_eq!(report.watermark, 1);
        for location in discover_shards(dir.path()).unwrap() {
            let store = Store::open(&location.path).unwrap();
            assert!(store
                .replication_after(0, 100)
                .unwrap()
                .iter()
                .all(|txn| txn.seq > 1));
            close_store(store);
        }
    }

    #[test]
    fn hard_resync_removes_stale_shard_directories() {
        let dir = tempfile::tempdir().unwrap();
        let primary = dir.path().join("primary");
        let replica = dir.path().join("replica");
        std::fs::create_dir_all(&primary).unwrap();
        let paths = make_shards(&primary);
        sync_shard_logs(&primary, &replica, Some("node-a"), 1, 10, true).unwrap();
        let stale = replica.join("default/docs/shard-9999");
        std::fs::create_dir_all(&stale).unwrap();
        std::fs::write(stale.join("data.mdb"), b"stale").unwrap();
        let report = hard_resync(&primary, &replica, Some("node-a"), 1).unwrap();
        assert!(report.cleared_shards >= 1);
        assert!(!stale.exists());
        // The new replica is complete and has zero stale shard dirs.
        let locations = discover_shards(&replica).unwrap();
        assert_eq!(locations.len(), paths.len());
    }

    #[test]
    fn full_root_copy_includes_catalog_lock_and_sidecars() {
        let dir = tempfile::tempdir().unwrap();
        let primary = dir.path().join("primary");
        let replica = dir.path().join("replica");
        std::fs::create_dir_all(&primary).unwrap();
        let paths = make_shards(&primary);
        let sidecar = paths[0].join("colproj-test.bin");
        std::fs::write(&sidecar, b"sidecar").unwrap();
        std::fs::write(primary.join("webhooks-state.json"), b"{}").unwrap();
        full_root_copy(&primary, &replica).unwrap();
        assert!(replica.join("docs/catalog.json").is_file());
        assert!(replica.join("docs/CATALOG.lock").exists());
        assert!(replica.join("docs/shard-0000/colproj-test.bin").is_file());
        assert!(replica.join("webhooks-state.json").is_file());
        assert!(!replica.join(".node").exists());
    }
}
