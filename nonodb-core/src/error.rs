use thiserror::Error;

pub type Result<T> = std::result::Result<T, Error>;

/// One shard that failed during a partially committed multi-shard operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShardFailure {
    pub shard: u32,
    pub code: String,
    pub message: String,
}

impl ShardFailure {
    pub fn new(shard: u32, code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            shard,
            code: code.into(),
            message: message.into(),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("lmdb: {0}")]
    Lmdb(#[from] heed::Error),

    #[error("json: {0}")]
    Json(#[from] serde_json::Error),

    #[error("json: {0}")]
    JsonFast(String),

    #[error("io: {0}")]
    Io(#[from] std::io::Error),

    #[error("invalid query: {0}")]
    Query(String),

    #[error("timeout: {0}")]
    Timeout(String),

    #[error("cross-shard operation unsupported: {0}")]
    CrossShard(String),

    #[error("sharded: {operation} not supported ({reason})")]
    ShardedUnsupported { operation: String, reason: String },

    #[error("unsupported operation {operation} ({group}): {reason}")]
    UnsupportedOperation {
        operation: String,
        group: String,
        reason: String,
        alternatives: Vec<String>,
    },

    #[error("catalog busy for `{name}` (catalog version {catalog_version}, state {state})")]
    CatalogBusy {
        name: String,
        catalog_version: u64,
        state: String,
    },

    #[error("unavailable shard {shard} of {shard_count} (catalog version {catalog_version}, health {health})")]
    UnavailableShard {
        shard: u32,
        shard_count: usize,
        catalog_version: u64,
        health: String,
    },

    #[error(
        "partial commit in {operation}: {committed_shards:?} committed, {failed_shards:?} failed"
    )]
    PartialCommit {
        operation: String,
        catalog_version: u64,
        committed_shards: Vec<u32>,
        failed_shards: Vec<ShardFailure>,
        retry_safe: bool,
        retry_hint: String,
    },

    #[error("invalid SQL: {0}")]
    Sql(String),

    #[error("invalid collection name: {0:?}")]
    InvalidCollectionName(String),

    #[error("duplicate key: {0}")]
    DuplicateKey(String),

    #[error("document `_id` must be a string")]
    InvalidId,

    #[error("document too large: {0} bytes (limit {1})")]
    DocumentTooLarge(usize, usize),

    #[error("result too large: {0} bytes (limit {1})")]
    ResultTooLarge(usize, usize),

    #[error(
        "resource exhausted in {operation}: requested {requested_bytes} bytes, used {used_bytes}, limit {limit_bytes}"
    )]
    ResourceExhausted {
        operation: String,
        requested_bytes: u64,
        used_bytes: u64,
        limit_bytes: u64,
    },

    #[error("invalid TTL: {0}")]
    InvalidTtl(String),

    #[error("invalid date: {0}")]
    InvalidDate(String),

    #[error("invalid numeric: {0}")]
    InvalidNumeric(String),

    #[error("invalid binary: {0}")]
    InvalidBinary(String),

    #[error("invalid object id: {0}")]
    InvalidObjectId(String),

    #[error("invalid timestamp: {0}")]
    InvalidTimestamp(String),

    #[error("invalid regex: {0}")]
    InvalidRegex(String),

    /// Vault/encryption error with a stable API code.
    #[error("{message}")]
    Vault { code: &'static str, message: String },

    /// A consumer group fell behind the retained part of its stream.
    #[error("stream truncated: {0}")]
    StreamTruncated(String),

    /// A commit presented a lease that no longer owns the batch.
    #[error("stale lease: {0}")]
    StaleLease(String),

    /// A commit moved a group offset backwards or past the stream head.
    #[error("commit out of order: {0}")]
    CommitOutOfOrder(String),

    /// A segment file failed structural or checksum validation.
    #[error("segment corruption: {0}")]
    SegmentCorrupt(String),

    /// A segment write request violated the format contract.
    #[error("segment format error: {0}")]
    SegmentFormat(String),

    /// A `$group` plan has no materialized sidecar yet.
    #[error("group spec not materialized: {0}")]
    GroupSidecarNotMaterialized(String),
}

impl Error {
    /// Stable API/wire code for this error.
    ///
    /// The daemon protocol and the MongoDB wire layer must use this method so
    /// a core error can never acquire two different public codes. Callers that
    /// dispatch on behaviour use the code, never the message.
    pub fn code(&self) -> &'static str {
        match self {
            Self::DuplicateKey(_) => "duplicate_key",
            Self::InvalidId => "invalid_id",
            Self::Query(_) => "invalid_query",
            Self::Timeout(_) => "timeout",
            Self::CrossShard(_) => "cross_shard",
            Self::ResourceExhausted { .. } => "resource_exhausted",
            Self::ShardedUnsupported { .. } | Self::UnsupportedOperation { .. } => {
                "unsupported_operation"
            }
            Self::CatalogBusy { .. } => "catalog_busy",
            Self::UnavailableShard { .. } => "unavailable_shard",
            Self::PartialCommit { .. } => "partial_commit",
            Self::Sql(_) => "invalid_sql",
            Self::InvalidCollectionName(_) => "invalid_collection",
            Self::DocumentTooLarge(_, _) => "document_too_large",
            Self::ResultTooLarge(_, _) => "result_too_large",
            Self::InvalidTtl(_) => "invalid_ttl",
            Self::InvalidDate(_) => "invalid_date",
            Self::InvalidNumeric(_) => "invalid_numeric",
            Self::InvalidBinary(_) => "invalid_binary",
            Self::InvalidObjectId(_) => "invalid_object_id",
            Self::InvalidTimestamp(_) => "invalid_timestamp",
            Self::InvalidRegex(_) => "invalid_regex",
            Self::Json(_) | Self::JsonFast(_) => "invalid_json",
            Self::Lmdb(_) => "storage",
            Self::Io(_) => "io",
            Self::Vault { code, .. } => code,
            Self::StreamTruncated(_) => "stream_truncated",
            Self::StaleLease(_) => "stale_lease",
            Self::CommitOutOfOrder(_) => "commit_out_of_order",
            Self::SegmentCorrupt(_) => "segment_corrupt",
            Self::SegmentFormat(_) => "segment_format",
            Self::GroupSidecarNotMaterialized(_) => "group_sidecar_not_materialized",
        }
    }

    pub fn unsupported(
        operation: impl Into<String>,
        group: impl Into<String>,
        reason: impl Into<String>,
    ) -> Self {
        Self::UnsupportedOperation {
            operation: operation.into(),
            group: group.into(),
            reason: reason.into(),
            alternatives: Vec::new(),
        }
    }

    pub fn unavailable_shard(
        shard: u32,
        shard_count: usize,
        catalog_version: u64,
        health: impl Into<String>,
    ) -> Self {
        Self::UnavailableShard {
            shard,
            shard_count,
            catalog_version,
            health: health.into(),
        }
    }
}
