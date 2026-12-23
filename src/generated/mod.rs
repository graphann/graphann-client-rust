//! Types for the GraphANN HTTP API, generated from the OpenAPI spec.
//!
//! **This file is generated. Do not hand-edit it.**
//!
//! - Source spec: `api/openapi/spec.yaml` (GraphANN API v4.163.10)
//! - Generator:   `graphann-codegen` (typify), committed under `codegen/`
//! - Command:     `cargo run -p graphann-codegen`
//!
//! To change a type, change the spec and regenerate. Hand edits are
//! overwritten by the next run, and the `generated_matches_spec` test in
//! `tests/generated_staleness.rs` fails until the file matches the spec
//! again.

/// Error types.
pub mod error {
    /// Error from a `TryFrom` or `FromStr` implementation.
    pub struct ConversionError(::std::borrow::Cow<'static, str>);
    impl ::std::error::Error for ConversionError {}
    impl ::std::fmt::Display for ConversionError {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> Result<(), ::std::fmt::Error> {
            ::std::fmt::Display::fmt(&self.0, f)
        }
    }
    impl ::std::fmt::Debug for ConversionError {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> Result<(), ::std::fmt::Error> {
            ::std::fmt::Debug::fmt(&self.0, f)
        }
    }
    impl From<&'static str> for ConversionError {
        fn from(value: &'static str) -> Self {
            Self(value.into())
        }
    }
    impl From<String> for ConversionError {
        fn from(value: String) -> Self {
            Self(value.into())
        }
    }
}
///`AddDocumentsRequest`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "required": [
///    "documents"
///  ],
///  "properties": {
///    "bulk": {
///      "description": "Enables bulk-ingest mode: in addition to deferring the\nper-batch save (`bulk` implies `defer_save`), the per-node\nHNSW graph insert is deferred and the delta graph is built\nonce, concurrently, when the caller POSTs to `.../flush`.\nThe fast path for large loads. IMPORTANT: bulk-ingested data\nis NOT searchable until `.../flush` builds the graph. Also\nsettable via the `?bulk=true` query param. Default false\npreserves the immediately-searchable per-node insert\nbehavior.\n",
///      "default": false,
///      "type": "boolean"
///    },
///    "defer_save": {
///      "description": "Skips the per-batch full-delta save during a bulk load: data\nstays in memory (index marked dirty) and is persisted once\nthe caller POSTs to `.../flush`. Avoids an O(N^2) full-delta\nre-save on every ingest request. Also settable via the\n`?defer_save=true` query param. Default false preserves the\nper-batch save behavior.\n",
///      "default": false,
///      "type": "boolean"
///    },
///    "documents": {
///      "type": "array",
///      "items": {
///        "$ref": "#/definitions/Document"
///      },
///      "minItems": 1
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct AddDocumentsRequest {
    /// Enables bulk-ingest mode: in addition to deferring the
    /// per-batch save (`bulk` implies `defer_save`), the per-node
    /// HNSW graph insert is deferred and the delta graph is built
    /// once, concurrently, when the caller POSTs to `.../flush`.
    /// The fast path for large loads. IMPORTANT: bulk-ingested data
    /// is NOT searchable until `.../flush` builds the graph. Also
    /// settable via the `?bulk=true` query param. Default false
    /// preserves the immediately-searchable per-node insert
    /// behavior.
    #[serde(default)]
    pub bulk: bool,
    /// Skips the per-batch full-delta save during a bulk load: data
    /// stays in memory (index marked dirty) and is persisted once
    /// the caller POSTs to `.../flush`. Avoids an O(N^2) full-delta
    /// re-save on every ingest request. Also settable via the
    /// `?defer_save=true` query param. Default false preserves the
    /// per-batch save behavior.
    #[serde(default)]
    pub defer_save: bool,
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub documents: ::std::vec::Vec<Document>,
}
impl ::std::convert::From<&AddDocumentsRequest> for AddDocumentsRequest {
    fn from(value: &AddDocumentsRequest) -> Self {
        value.clone()
    }
}
///`AddDocumentsResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "added": {
///      "description": "Number of documents added.",
///      "type": "integer"
///    },
///    "chunk_ids": {
///      "description": "IDs of created chunks. These are store.ChunkID values, which are\nSTRINGS -- earlier revisions of this document typed them as\nintegers, which no server has ever sent.\n",
///      "type": "array",
///      "items": {
///        "type": "string"
///      }
///    },
///    "external_ids": {
///      "description": "Present only when the server minted external IDs during this\ningest. A sharded index requires an external ID per document (it\nis the routing key), so documents that arrive without one are\ngiven one; this returns the durable IDs. Absent entirely for\nunsharded ingests and for sharded ingests where the client\nsupplied every ID.\n",
///      "type": "array",
///      "items": {
///        "type": "string"
///      }
///    },
///    "index_id": {
///      "type": "string"
///    },
///    "warnings": {
///      "description": "Advisory only -- the request still succeeds and every document is\nstill ingested. Currently populated only on the precomputed-vector\npath (every document carries `vector`) for a document whose text\nexceeds the embedder's estimated token budget. The client already\ncomputed the vector for that exact text, so the document is never\nrejected -- but any FUTURE re-embed of the stored text (a\ntext-ingested index's rerank re-embed, or a model switch/reembed)\nwill silently truncate it at the model's token limit. Chunk\ndocuments before embedding them to avoid this.\n",
///      "type": "array",
///      "items": {
///        "type": "string"
///      }
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct AddDocumentsResponse {
    ///Number of documents added.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub added: ::std::option::Option<i64>,
    /// IDs of created chunks. These are store.ChunkID values, which are
    /// STRINGS -- earlier revisions of this document typed them as
    /// integers, which no server has ever sent.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub chunk_ids: ::std::vec::Vec<::std::string::String>,
    /// Present only when the server minted external IDs during this
    /// ingest. A sharded index requires an external ID per document (it
    /// is the routing key), so documents that arrive without one are
    /// given one; this returns the durable IDs. Absent entirely for
    /// unsharded ingests and for sharded ingests where the client
    /// supplied every ID.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub external_ids: ::std::vec::Vec<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub index_id: ::std::option::Option<::std::string::String>,
    /// Advisory only -- the request still succeeds and every document is
    /// still ingested. Currently populated only on the precomputed-vector
    /// path (every document carries `vector`) for a document whose text
    /// exceeds the embedder's estimated token budget. The client already
    /// computed the vector for that exact text, so the document is never
    /// rejected -- but any FUTURE re-embed of the stored text (a
    /// text-ingested index's rerank re-embed, or a model switch/reembed)
    /// will silently truncate it at the model's token limit. Chunk
    /// documents before embedding them to avoid this.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub warnings: ::std::vec::Vec<::std::string::String>,
}
impl ::std::convert::From<&AddDocumentsResponse> for AddDocumentsResponse {
    fn from(value: &AddDocumentsResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for AddDocumentsResponse {
    fn default() -> Self {
        Self {
            added: Default::default(),
            chunk_ids: Default::default(),
            external_ids: Default::default(),
            index_id: Default::default(),
            warnings: Default::default(),
        }
    }
}
///Body of `GET /v1/admin/backups`.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "Body of `GET /v1/admin/backups`.",
///  "type": "object",
///  "required": [
///    "backups",
///    "next_cursor",
///    "total"
///  ],
///  "properties": {
///    "backups": {
///      "type": "array",
///      "items": {
///        "$ref": "#/definitions/AdminBackupRow"
///      }
///    },
///    "next_cursor": {
///      "description": "Opaque cursor for the next page. Empty on the last page.",
///      "type": "string"
///    },
///    "total": {
///      "description": "Count of backups matching the filters, before paging.",
///      "type": "integer"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct AdminBackupList {
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub backups: ::std::vec::Vec<AdminBackupRow>,
    ///Opaque cursor for the next page. Empty on the last page.
    pub next_cursor: ::std::string::String,
    ///Count of backups matching the filters, before paging.
    pub total: i64,
}
impl ::std::convert::From<&AdminBackupList> for AdminBackupList {
    fn from(value: &AdminBackupList) -> Self {
        value.clone()
    }
}
///One backup row in GET /v1/admin/backups.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "One backup row in GET /v1/admin/backups.",
///  "type": "object",
///  "required": [
///    "created_at",
///    "id",
///    "index_id",
///    "index_name",
///    "num_chunks",
///    "tenant_id",
///    "tenant_name",
///    "total_size"
///  ],
///  "properties": {
///    "created_at": {
///      "type": "string",
///      "format": "date-time"
///    },
///    "id": {
///      "description": "Opaque backup id, also the storage key prefix.",
///      "type": "string"
///    },
///    "index_id": {
///      "type": "string"
///    },
///    "index_name": {
///      "description": "Empty when the owning index no longer exists.",
///      "type": "string"
///    },
///    "num_chunks": {
///      "type": "integer"
///    },
///    "tenant_id": {
///      "type": "string"
///    },
///    "tenant_name": {
///      "description": "Empty when the owning tenant no longer exists.",
///      "type": "string"
///    },
///    "total_size": {
///      "type": "integer",
///      "format": "int64"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct AdminBackupRow {
    pub created_at: ::chrono::DateTime<::chrono::offset::Utc>,
    ///Opaque backup id, also the storage key prefix.
    pub id: ::std::string::String,
    pub index_id: ::std::string::String,
    ///Empty when the owning index no longer exists.
    pub index_name: ::std::string::String,
    pub num_chunks: i64,
    pub tenant_id: ::std::string::String,
    ///Empty when the owning tenant no longer exists.
    pub tenant_name: ::std::string::String,
    pub total_size: i64,
}
impl ::std::convert::From<&AdminBackupRow> for AdminBackupRow {
    fn from(value: &AdminBackupRow) -> Self {
        value.clone()
    }
}
/// Body of `POST /v1/admin/cleanup-orphans`. `min_age` and `dry_run` echo
/// the values the server actually applied, so a caller can confirm which
/// cutoff was used. When `dry_run` is true, `removed` lists what *would*
/// have been removed and nothing is deleted.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "Body of `POST /v1/admin/cleanup-orphans`. `min_age` and `dry_run` echo\nthe values the server actually applied, so a caller can confirm which\ncutoff was used. When `dry_run` is true, `removed` lists what *would*\nhave been removed and nothing is deleted.\n",
///  "type": "object",
///  "required": [
///    "dry_run",
///    "freed_bytes",
///    "min_age",
///    "removed"
///  ],
///  "properties": {
///    "dry_run": {
///      "description": "Echoes whether the sweep was a dry run.",
///      "type": "boolean"
///    },
///    "freed_bytes": {
///      "type": "integer",
///      "format": "int64"
///    },
///    "min_age": {
///      "description": "Minimum-age cutoff actually applied, as a Go duration string.",
///      "type": "string",
///      "example": "1h"
///    },
///    "reembed_spills": {
///      "description": "Absolute paths of abandoned re-embed spill directories removed (or, under dry_run, that would be removed).",
///      "type": "array",
///      "items": {
///        "type": "string"
///      }
///    },
///    "removed": {
///      "description": "Absolute paths removed (or, under dry_run, that would be removed).",
///      "type": "array",
///      "items": {
///        "type": "string"
///      }
///    },
///    "stale_files": {
///      "$ref": "#/definitions/CleanupStaleFiles"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct AdminCleanupResponse {
    ///Echoes whether the sweep was a dry run.
    pub dry_run: bool,
    pub freed_bytes: i64,
    ///Minimum-age cutoff actually applied, as a Go duration string.
    pub min_age: ::std::string::String,
    ///Absolute paths of abandoned re-embed spill directories removed (or, under dry_run, that would be removed).
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub reembed_spills: ::std::vec::Vec<::std::string::String>,
    ///Absolute paths removed (or, under dry_run, that would be removed).
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub removed: ::std::vec::Vec<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub stale_files: ::std::option::Option<CleanupStaleFiles>,
}
impl ::std::convert::From<&AdminCleanupResponse> for AdminCleanupResponse {
    fn from(value: &AdminCleanupResponse) -> Self {
        value.clone()
    }
}
/// Body of `POST /v1/admin/gc`, written by IncrementalHandlers.RunGCAll.
/// Reports the total across every loaded index; there is no per-index
/// breakdown and no count of indexes swept.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "Body of `POST /v1/admin/gc`, written by IncrementalHandlers.RunGCAll.\nReports the total across every loaded index; there is no per-index\nbreakdown and no count of indexes swept.\n",
///  "type": "object",
///  "required": [
///    "deleted_count"
///  ],
///  "properties": {
///    "deleted_count": {
///      "description": "Total expired documents deleted across all loaded indexes.",
///      "type": "integer"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct AdminGcResponse {
    ///Total expired documents deleted across all loaded indexes.
    pub deleted_count: i64,
}
impl ::std::convert::From<&AdminGcResponse> for AdminGcResponse {
    fn from(value: &AdminGcResponse) -> Self {
        value.clone()
    }
}
///`ApiError`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "required": [
///    "code",
///    "message"
///  ],
///  "properties": {
///    "code": {
///      "description": "Machine-readable error code.",
///      "type": "string",
///      "enum": [
///        "internal_error",
///        "bad_request",
///        "unauthorized",
///        "forbidden",
///        "not_found",
///        "chunk_uuid_unknown",
///        "conflict",
///        "quota_exceeded",
///        "rate_limited",
///        "validation_error",
///        "index_not_ready",
///        "index_building",
///        "service_unavailable",
///        "payload_too_large",
///        "insufficient_storage",
///        "not_implemented",
///        "bad_gateway",
///        "unprocessable_entity"
///      ]
///    },
///    "details": {
///      "description": "Optional structured details about the error."
///    },
///    "message": {
///      "description": "Human-readable error message.",
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ApiError {
    ///Machine-readable error code.
    pub code: ApiErrorCode,
    ///Optional structured details about the error.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub details: ::std::option::Option<::serde_json::Value>,
    ///Human-readable error message.
    pub message: ::std::string::String,
}
impl ::std::convert::From<&ApiError> for ApiError {
    fn from(value: &ApiError) -> Self {
        value.clone()
    }
}
///Machine-readable error code.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "Machine-readable error code.",
///  "type": "string",
///  "enum": [
///    "internal_error",
///    "bad_request",
///    "unauthorized",
///    "forbidden",
///    "not_found",
///    "chunk_uuid_unknown",
///    "conflict",
///    "quota_exceeded",
///    "rate_limited",
///    "validation_error",
///    "index_not_ready",
///    "index_building",
///    "service_unavailable",
///    "payload_too_large",
///    "insufficient_storage",
///    "not_implemented",
///    "bad_gateway",
///    "unprocessable_entity"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum ApiErrorCode {
    #[serde(rename = "internal_error")]
    InternalError,
    #[serde(rename = "bad_request")]
    BadRequest,
    #[serde(rename = "unauthorized")]
    Unauthorized,
    #[serde(rename = "forbidden")]
    Forbidden,
    #[serde(rename = "not_found")]
    NotFound,
    #[serde(rename = "chunk_uuid_unknown")]
    ChunkUuidUnknown,
    #[serde(rename = "conflict")]
    Conflict,
    #[serde(rename = "quota_exceeded")]
    QuotaExceeded,
    #[serde(rename = "rate_limited")]
    RateLimited,
    #[serde(rename = "validation_error")]
    ValidationError,
    #[serde(rename = "index_not_ready")]
    IndexNotReady,
    #[serde(rename = "index_building")]
    IndexBuilding,
    #[serde(rename = "service_unavailable")]
    ServiceUnavailable,
    #[serde(rename = "payload_too_large")]
    PayloadTooLarge,
    #[serde(rename = "insufficient_storage")]
    InsufficientStorage,
    #[serde(rename = "not_implemented")]
    NotImplemented,
    #[serde(rename = "bad_gateway")]
    BadGateway,
    #[serde(rename = "unprocessable_entity")]
    UnprocessableEntity,
}
impl ::std::convert::From<&Self> for ApiErrorCode {
    fn from(value: &ApiErrorCode) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for ApiErrorCode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::InternalError => f.write_str("internal_error"),
            Self::BadRequest => f.write_str("bad_request"),
            Self::Unauthorized => f.write_str("unauthorized"),
            Self::Forbidden => f.write_str("forbidden"),
            Self::NotFound => f.write_str("not_found"),
            Self::ChunkUuidUnknown => f.write_str("chunk_uuid_unknown"),
            Self::Conflict => f.write_str("conflict"),
            Self::QuotaExceeded => f.write_str("quota_exceeded"),
            Self::RateLimited => f.write_str("rate_limited"),
            Self::ValidationError => f.write_str("validation_error"),
            Self::IndexNotReady => f.write_str("index_not_ready"),
            Self::IndexBuilding => f.write_str("index_building"),
            Self::ServiceUnavailable => f.write_str("service_unavailable"),
            Self::PayloadTooLarge => f.write_str("payload_too_large"),
            Self::InsufficientStorage => f.write_str("insufficient_storage"),
            Self::NotImplemented => f.write_str("not_implemented"),
            Self::BadGateway => f.write_str("bad_gateway"),
            Self::UnprocessableEntity => f.write_str("unprocessable_entity"),
        }
    }
}
impl ::std::str::FromStr for ApiErrorCode {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "internal_error" => Ok(Self::InternalError),
            "bad_request" => Ok(Self::BadRequest),
            "unauthorized" => Ok(Self::Unauthorized),
            "forbidden" => Ok(Self::Forbidden),
            "not_found" => Ok(Self::NotFound),
            "chunk_uuid_unknown" => Ok(Self::ChunkUuidUnknown),
            "conflict" => Ok(Self::Conflict),
            "quota_exceeded" => Ok(Self::QuotaExceeded),
            "rate_limited" => Ok(Self::RateLimited),
            "validation_error" => Ok(Self::ValidationError),
            "index_not_ready" => Ok(Self::IndexNotReady),
            "index_building" => Ok(Self::IndexBuilding),
            "service_unavailable" => Ok(Self::ServiceUnavailable),
            "payload_too_large" => Ok(Self::PayloadTooLarge),
            "insufficient_storage" => Ok(Self::InsufficientStorage),
            "not_implemented" => Ok(Self::NotImplemented),
            "bad_gateway" => Ok(Self::BadGateway),
            "unprocessable_entity" => Ok(Self::UnprocessableEntity),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ApiErrorCode {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for ApiErrorCode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ApiErrorCode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ApiKeyListItem`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "required": [
///    "created_at",
///    "id",
///    "name",
///    "user_id"
///  ],
///  "properties": {
///    "created_at": {
///      "type": "string",
///      "format": "date-time"
///    },
///    "id": {
///      "type": "string"
///    },
///    "last_used_at": {
///      "description": "Set when the key has been validated at least once.",
///      "type": "string",
///      "format": "date-time"
///    },
///    "name": {
///      "type": "string"
///    },
///    "user_id": {
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ApiKeyListItem {
    pub created_at: ::chrono::DateTime<::chrono::offset::Utc>,
    pub id: ::std::string::String,
    ///Set when the key has been validated at least once.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub last_used_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    pub name: ::std::string::String,
    pub user_id: ::std::string::String,
}
impl ::std::convert::From<&ApiKeyListItem> for ApiKeyListItem {
    fn from(value: &ApiKeyListItem) -> Self {
        value.clone()
    }
}
///`ApiKeyStatusResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "required": [
///    "admin_token_configured",
///    "metrics_public",
///    "strict_auth",
///    "tenant_key_enforcement",
///    "tenants"
///  ],
///  "properties": {
///    "admin_token_configured": {
///      "description": "Whether the node admin token (--admin-token) is set. Never the token itself.",
///      "type": "boolean"
///    },
///    "metrics_public": {
///      "type": "boolean"
///    },
///    "strict_auth": {
///      "type": "boolean"
///    },
///    "tenant_key_enforcement": {
///      "description": "False only when GRAPHANN_TENANT_KEY_ENFORCEMENT=off.",
///      "type": "boolean"
///    },
///    "tenants": {
///      "description": "Scoped to the caller: every tenant for a node admin, only the\ncaller's own tenant for a tenant-authenticated caller, or\nevery tenant except keyed ones for an anonymous caller.\n",
///      "type": "array",
///      "items": {
///        "$ref": "#/definitions/APIKeyStatusTenantRow"
///      }
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ApiKeyStatusResponse {
    ///Whether the node admin token (--admin-token) is set. Never the token itself.
    pub admin_token_configured: bool,
    pub metrics_public: bool,
    pub strict_auth: bool,
    ///False only when GRAPHANN_TENANT_KEY_ENFORCEMENT=off.
    pub tenant_key_enforcement: bool,
    /// Scoped to the caller: every tenant for a node admin, only the
    /// caller's own tenant for a tenant-authenticated caller, or
    /// every tenant except keyed ones for an anonymous caller.
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub tenants: ::std::vec::Vec<ApiKeyStatusTenantRow>,
}
impl ::std::convert::From<&ApiKeyStatusResponse> for ApiKeyStatusResponse {
    fn from(value: &ApiKeyStatusResponse) -> Self {
        value.clone()
    }
}
///`ApiKeyStatusTenantRow`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "required": [
///    "active_keys",
///    "locked",
///    "tenant_id",
///    "tenant_name"
///  ],
///  "properties": {
///    "active_keys": {
///      "description": "Number of active (non-revoked) API keys this tenant holds.",
///      "type": "integer"
///    },
///    "locked": {
///      "description": "Whether the tenant may be addressed only with one of its own\nkeys (the per-tenant key rule): active_keys > 0 AND the rule's\nkill switch (GRAPHANN_TENANT_KEY_ENFORCEMENT=off) is not set.\n",
///      "type": "boolean"
///    },
///    "tenant_id": {
///      "type": "string"
///    },
///    "tenant_name": {
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ApiKeyStatusTenantRow {
    ///Number of active (non-revoked) API keys this tenant holds.
    pub active_keys: i64,
    /// Whether the tenant may be addressed only with one of its own
    /// keys (the per-tenant key rule): active_keys > 0 AND the rule's
    /// kill switch (GRAPHANN_TENANT_KEY_ENFORCEMENT=off) is not set.
    pub locked: bool,
    pub tenant_id: ::std::string::String,
    pub tenant_name: ::std::string::String,
}
impl ::std::convert::From<&ApiKeyStatusTenantRow> for ApiKeyStatusTenantRow {
    fn from(value: &ApiKeyStatusTenantRow) -> Self {
        value.clone()
    }
}
///`BackupChunkInfo`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "key": {
///      "description": "Storage key for this chunk.",
///      "type": "string"
///    },
///    "sha256": {
///      "type": "string"
///    },
///    "size": {
///      "description": "Compressed on-storage size in bytes.",
///      "type": "integer",
///      "format": "int64"
///    },
///    "uncompressed_size": {
///      "type": "integer",
///      "format": "int64"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BackupChunkInfo {
    ///Storage key for this chunk.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub key: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub sha256: ::std::option::Option<::std::string::String>,
    ///Compressed on-storage size in bytes.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub size: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub uncompressed_size: ::std::option::Option<i64>,
}
impl ::std::convert::From<&BackupChunkInfo> for BackupChunkInfo {
    fn from(value: &BackupChunkInfo) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for BackupChunkInfo {
    fn default() -> Self {
        Self {
            key: Default::default(),
            sha256: Default::default(),
            size: Default::default(),
            uncompressed_size: Default::default(),
        }
    }
}
///`BackupManifest`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "chunks": {
///      "type": "array",
///      "items": {
///        "$ref": "#/definitions/BackupChunkInfo"
///      }
///    },
///    "created_at": {
///      "type": "string",
///      "format": "date-time"
///    },
///    "id": {
///      "description": "Same value as the backup id returned alongside the manifest.",
///      "type": "string"
///    },
///    "meta": {
///      "$ref": "#/definitions/BackupMeta"
///    },
///    "total_size": {
///      "type": "integer",
///      "format": "int64"
///    },
///    "version": {
///      "type": "integer"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BackupManifest {
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub chunks: ::std::vec::Vec<BackupChunkInfo>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub created_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    ///Same value as the backup id returned alongside the manifest.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub meta: ::std::option::Option<BackupMeta>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub total_size: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub version: ::std::option::Option<i64>,
}
impl ::std::convert::From<&BackupManifest> for BackupManifest {
    fn from(value: &BackupManifest) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for BackupManifest {
    fn default() -> Self {
        Self {
            chunks: Default::default(),
            created_at: Default::default(),
            id: Default::default(),
            meta: Default::default(),
            total_size: Default::default(),
            version: Default::default(),
        }
    }
}
///`BackupMeta`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "description": {
///      "type": "string"
///    },
///    "graphann_version": {
///      "type": "string"
///    },
///    "index_id": {
///      "type": "string"
///    },
///    "labels": {
///      "type": "object",
///      "additionalProperties": {
///        "type": "string"
///      }
///    },
///    "tenant_id": {
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BackupMeta {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub description: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub graphann_version: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub index_id: ::std::option::Option<::std::string::String>,
    #[serde(
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub labels: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub tenant_id: ::std::option::Option<::std::string::String>,
}
impl ::std::convert::From<&BackupMeta> for BackupMeta {
    fn from(value: &BackupMeta) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for BackupMeta {
    fn default() -> Self {
        Self {
            description: Default::default(),
            graphann_version: Default::default(),
            index_id: Default::default(),
            labels: Default::default(),
            tenant_id: Default::default(),
        }
    }
}
/// Body of `GET /v1/admin/backups/status`. `enabled`, `keep`, `runs_ok`
/// and `runs_failed` are always present in the response, so they come
/// back zero-valued (`enabled: false`, `keep: 0`, `runs_ok: 0`,
/// `runs_failed: 0`) rather than omitted when no --backup-cron
/// schedule is configured. Every other field (`schedule`,
/// `interval_seconds`, `next_run`, `last_run`, `last_success`,
/// `last_run_ok`) is absent until the scheduler has populated it.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "Body of `GET /v1/admin/backups/status`. `enabled`, `keep`, `runs_ok`\nand `runs_failed` are always present in the response, so they come\nback zero-valued (`enabled: false`, `keep: 0`, `runs_ok: 0`,\n`runs_failed: 0`) rather than omitted when no --backup-cron\nschedule is configured. Every other field (`schedule`,\n`interval_seconds`, `next_run`, `last_run`, `last_success`,\n`last_run_ok`) is absent until the scheduler has populated it.\n",
///  "type": "object",
///  "required": [
///    "enabled",
///    "keep",
///    "runs_failed",
///    "runs_ok"
///  ],
///  "properties": {
///    "enabled": {
///      "description": "True once a scheduler is running (--backup-cron and either --backup-dir or --backup-s3-bucket set).",
///      "type": "boolean"
///    },
///    "interval_seconds": {
///      "description": "Cadence derived from the cron spec, in seconds.",
///      "type": "integer",
///      "format": "int64"
///    },
///    "keep": {
///      "description": "Number of backups retained per index after each run.",
///      "type": "integer"
///    },
///    "last_run": {
///      "description": "Timestamp of the most recent run, successful or not.",
///      "type": "string",
///      "format": "date-time"
///    },
///    "last_run_ok": {
///      "description": "Whether the most recent run succeeded.",
///      "type": "boolean"
///    },
///    "last_success": {
///      "description": "Timestamp of the most recent successful run.",
///      "type": "string",
///      "format": "date-time"
///    },
///    "next_run": {
///      "description": "Timestamp of the next scheduled run.",
///      "type": "string",
///      "format": "date-time"
///    },
///    "runs_failed": {
///      "description": "Total failed runs since the process started.",
///      "type": "integer",
///      "format": "int64"
///    },
///    "runs_ok": {
///      "description": "Total successful runs since the process started.",
///      "type": "integer",
///      "format": "int64"
///    },
///    "schedule": {
///      "description": "The cron spec the scheduler was started with.",
///      "type": "string",
///      "example": "0 2 * * *"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BackupScheduleStatus {
    ///True once a scheduler is running (--backup-cron and either --backup-dir or --backup-s3-bucket set).
    pub enabled: bool,
    ///Cadence derived from the cron spec, in seconds.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub interval_seconds: ::std::option::Option<i64>,
    ///Number of backups retained per index after each run.
    pub keep: i64,
    ///Timestamp of the most recent run, successful or not.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub last_run: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    ///Whether the most recent run succeeded.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub last_run_ok: ::std::option::Option<bool>,
    ///Timestamp of the most recent successful run.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub last_success: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    ///Timestamp of the next scheduled run.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub next_run: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    ///Total failed runs since the process started.
    pub runs_failed: i64,
    ///Total successful runs since the process started.
    pub runs_ok: i64,
    ///The cron spec the scheduler was started with.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub schedule: ::std::option::Option<::std::string::String>,
}
impl ::std::convert::From<&BackupScheduleStatus> for BackupScheduleStatus {
    fn from(value: &BackupScheduleStatus) -> Self {
        value.clone()
    }
}
/// Condensed view returned by list-backups. NOTE: this struct has
/// no JSON tags on the server, so the field names below are the Go
/// field names verbatim (capitalized), not the snake_case used
/// elsewhere in this API.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "Condensed view returned by list-backups. NOTE: this struct has\nno JSON tags on the server, so the field names below are the Go\nfield names verbatim (capitalized), not the snake_case used\nelsewhere in this API.\n",
///  "type": "object",
///  "properties": {
///    "CreatedAt": {
///      "type": "string",
///      "format": "date-time"
///    },
///    "ID": {
///      "type": "string"
///    },
///    "IndexID": {
///      "type": "string"
///    },
///    "NumChunks": {
///      "type": "integer"
///    },
///    "TenantID": {
///      "type": "string"
///    },
///    "TotalSize": {
///      "type": "integer",
///      "format": "int64"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BackupSummary {
    #[serde(
        rename = "CreatedAt",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub created_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    #[serde(
        rename = "ID",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "IndexID",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub index_id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "NumChunks",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub num_chunks: ::std::option::Option<i64>,
    #[serde(
        rename = "TenantID",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub tenant_id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "TotalSize",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub total_size: ::std::option::Option<i64>,
}
impl ::std::convert::From<&BackupSummary> for BackupSummary {
    fn from(value: &BackupSummary) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for BackupSummary {
    fn default() -> Self {
        Self {
            created_at: Default::default(),
            id: Default::default(),
            index_id: Default::default(),
            num_chunks: Default::default(),
            tenant_id: Default::default(),
            total_size: Default::default(),
        }
    }
}
///`BatchSearchRequest`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "required": [
///    "queries"
///  ],
///  "properties": {
///    "queries": {
///      "description": "Up to 128 independent queries, each valid on its own against `/search`.",
///      "type": "array",
///      "items": {
///        "$ref": "#/definitions/SearchRequest"
///      },
///      "maxItems": 128,
///      "minItems": 1
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BatchSearchRequest {
    ///Up to 128 independent queries, each valid on its own against `/search`.
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub queries: ::std::vec::Vec<SearchRequest>,
}
impl ::std::convert::From<&BatchSearchRequest> for BatchSearchRequest {
    fn from(value: &BatchSearchRequest) -> Self {
        value.clone()
    }
}
///`BatchSearchResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "responses": {
///      "description": "One entry per request query, in the same order.",
///      "type": "array",
///      "items": {
///        "$ref": "#/definitions/BatchSearchResult"
///      }
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BatchSearchResponse {
    ///One entry per request query, in the same order.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub responses: ::std::vec::Vec<BatchSearchResult>,
}
impl ::std::convert::From<&BatchSearchResponse> for BatchSearchResponse {
    fn from(value: &BatchSearchResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for BatchSearchResponse {
    fn default() -> Self {
        Self {
            responses: Default::default(),
        }
    }
}
///`BatchSearchResult`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "answerable": {
///      "description": "As `SearchResponse.answerable`, for a query that sets `min_score`.",
///      "type": "boolean"
///    },
///    "context": {
///      "$ref": "#/definitions/ContextInfo"
///    },
///    "error": {
///      "description": "Set when this one query failed, with an empty `results` and a `total` of 0; the rest of the batch is unaffected.",
///      "type": "string"
///    },
///    "exhaustive": {
///      "description": "As `SearchResponse.exhaustive`, for a related walk in the batch.",
///      "type": "boolean"
///    },
///    "min_score_applied": {
///      "description": "As `SearchResponse.min_score_applied`, for a query that sets `min_score`.",
///      "type": "boolean"
///    },
///    "results": {
///      "type": "array",
///      "items": {
///        "$ref": "#/definitions/SearchResult"
///      }
///    },
///    "total": {
///      "type": "integer"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BatchSearchResult {
    ///As `SearchResponse.answerable`, for a query that sets `min_score`.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub answerable: ::std::option::Option<bool>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub context: ::std::option::Option<ContextInfo>,
    ///Set when this one query failed, with an empty `results` and a `total` of 0; the rest of the batch is unaffected.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    ///As `SearchResponse.exhaustive`, for a related walk in the batch.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub exhaustive: ::std::option::Option<bool>,
    ///As `SearchResponse.min_score_applied`, for a query that sets `min_score`.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub min_score_applied: ::std::option::Option<bool>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub results: ::std::vec::Vec<SearchResult>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub total: ::std::option::Option<i64>,
}
impl ::std::convert::From<&BatchSearchResult> for BatchSearchResult {
    fn from(value: &BatchSearchResult) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for BatchSearchResult {
    fn default() -> Self {
        Self {
            answerable: Default::default(),
            context: Default::default(),
            error: Default::default(),
            exhaustive: Default::default(),
            min_score_applied: Default::default(),
            results: Default::default(),
            total: Default::default(),
        }
    }
}
///`BulkDeleteByExternalIDsRequest`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "required": [
///    "external_ids"
///  ],
///  "properties": {
///    "external_ids": {
///      "description": "Client-provided external IDs to delete.",
///      "type": "array",
///      "items": {
///        "type": "string"
///      },
///      "minItems": 1
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BulkDeleteByExternalIDsRequest {
    ///Client-provided external IDs to delete.
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub external_ids: ::std::vec::Vec<::std::string::String>,
}
impl ::std::convert::From<&BulkDeleteByExternalIDsRequest> for BulkDeleteByExternalIDsRequest {
    fn from(value: &BulkDeleteByExternalIDsRequest) -> Self {
        value.clone()
    }
}
///`BulkDeleteByExternalIDsResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "chunks_deleted": {
///      "type": "integer"
///    },
///    "deleted_per_id": {
///      "description": "Map of external ID to number of chunks deleted.",
///      "type": "object",
///      "additionalProperties": {
///        "type": "integer"
///      }
///    },
///    "documents_deleted": {
///      "type": "integer"
///    },
///    "index_id": {
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BulkDeleteByExternalIDsResponse {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunks_deleted: ::std::option::Option<i64>,
    ///Map of external ID to number of chunks deleted.
    #[serde(
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub deleted_per_id: ::std::collections::HashMap<::std::string::String, i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub documents_deleted: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub index_id: ::std::option::Option<::std::string::String>,
}
impl ::std::convert::From<&BulkDeleteByExternalIDsResponse> for BulkDeleteByExternalIDsResponse {
    fn from(value: &BulkDeleteByExternalIDsResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for BulkDeleteByExternalIDsResponse {
    fn default() -> Self {
        Self {
            chunks_deleted: Default::default(),
            deleted_per_id: Default::default(),
            documents_deleted: Default::default(),
            index_id: Default::default(),
        }
    }
}
///`BulkDeleteDocumentsRequest`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "required": [
///    "document_ids"
///  ],
///  "properties": {
///    "document_ids": {
///      "type": "array",
///      "items": {
///        "type": "integer"
///      },
///      "minItems": 1
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BulkDeleteDocumentsRequest {
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub document_ids: ::std::vec::Vec<i64>,
}
impl ::std::convert::From<&BulkDeleteDocumentsRequest> for BulkDeleteDocumentsRequest {
    fn from(value: &BulkDeleteDocumentsRequest) -> Self {
        value.clone()
    }
}
///`BulkDeleteDocumentsResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "chunks_deleted": {
///      "type": "integer"
///    },
///    "deleted_per_doc": {
///      "description": "Map of document ID to number of chunks deleted.",
///      "type": "object",
///      "additionalProperties": {
///        "type": "integer"
///      }
///    },
///    "documents_deleted": {
///      "type": "integer"
///    },
///    "index_id": {
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BulkDeleteDocumentsResponse {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunks_deleted: ::std::option::Option<i64>,
    ///Map of document ID to number of chunks deleted.
    #[serde(
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub deleted_per_doc: ::std::collections::HashMap<::std::string::String, i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub documents_deleted: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub index_id: ::std::option::Option<::std::string::String>,
}
impl ::std::convert::From<&BulkDeleteDocumentsResponse> for BulkDeleteDocumentsResponse {
    fn from(value: &BulkDeleteDocumentsResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for BulkDeleteDocumentsResponse {
    fn default() -> Self {
        Self {
            chunks_deleted: Default::default(),
            deleted_per_doc: Default::default(),
            documents_deleted: Default::default(),
            index_id: Default::default(),
        }
    }
}
///`ChunkResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "chunk_id": {
///      "description": "For display. The server can give the number to another chunk after a compaction, a delete or a\nrestart, so do not store it and do not use it to delete.\n",
///      "type": "integer"
///    },
///    "chunk_index": {
///      "type": "integer"
///    },
///    "document_id": {
///      "type": "integer"
///    },
///    "end": {
///      "description": "End byte offset in the original document.",
///      "type": "integer"
///    },
///    "external_id": {
///      "description": "Set only for an index with more than one shard.",
///      "type": "string"
///    },
///    "start": {
///      "description": "Start byte offset in the original document.",
///      "type": "integer"
///    },
///    "text": {
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ChunkResponse {
    /// For display. The server can give the number to another chunk after a compaction, a delete or a
    /// restart, so do not store it and do not use it to delete.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunk_id: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunk_index: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub document_id: ::std::option::Option<i64>,
    ///End byte offset in the original document.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub end: ::std::option::Option<i64>,
    ///Set only for an index with more than one shard.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub external_id: ::std::option::Option<::std::string::String>,
    ///Start byte offset in the original document.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub start: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub text: ::std::option::Option<::std::string::String>,
}
impl ::std::convert::From<&ChunkResponse> for ChunkResponse {
    fn from(value: &ChunkResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for ChunkResponse {
    fn default() -> Self {
        Self {
            chunk_id: Default::default(),
            chunk_index: Default::default(),
            document_id: Default::default(),
            end: Default::default(),
            external_id: Default::default(),
            start: Default::default(),
            text: Default::default(),
        }
    }
}
///`Citation`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "required": [
///    "end",
///    "start",
///    "text"
///  ],
///  "properties": {
///    "end": {
///      "description": "UTF-8 byte offset of the sentence end, exclusive.",
///      "type": "integer"
///    },
///    "start": {
///      "description": "UTF-8 byte offset of the sentence start in the passage `text`, on a code point boundary.",
///      "type": "integer"
///    },
///    "text": {
///      "description": "The cited sentence, equal to the bytes `[start, end)` of the passage `text`.",
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Citation {
    ///UTF-8 byte offset of the sentence end, exclusive.
    pub end: i64,
    ///UTF-8 byte offset of the sentence start in the passage `text`, on a code point boundary.
    pub start: i64,
    ///The cited sentence, equal to the bytes `[start, end)` of the passage `text`.
    pub text: ::std::string::String,
}
impl ::std::convert::From<&Citation> for Citation {
    fn from(value: &Citation) -> Self {
        value.clone()
    }
}
/// Result of the stale `.part` and temporary file sweep of
/// `POST /v1/admin/cleanup-orphans`. Present only when the sweep ran.
/// When `dry_run` is true, `removed` lists what a real run would remove
/// and nothing is deleted.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "Result of the stale `.part` and temporary file sweep of\n`POST /v1/admin/cleanup-orphans`. Present only when the sweep ran.\nWhen `dry_run` is true, `removed` lists what a real run would remove\nand nothing is deleted.\n",
///  "type": "object",
///  "required": [
///    "failed",
///    "freed_bytes",
///    "protected",
///    "removed"
///  ],
///  "properties": {
///    "error": {
///      "description": "Set when the sweep did not run to the end, for example when the transfer\nstate was unreadable. Nothing is removed in that case.\n",
///      "type": "string"
///    },
///    "failed": {
///      "description": "Number of files whose removal or listing failed. The sweep goes on after each.",
///      "type": "integer"
///    },
///    "freed_bytes": {
///      "description": "Size of the files in `removed`.",
///      "type": "integer",
///      "format": "int64"
///    },
///    "protected": {
///      "description": "Number of stale-looking files kept because a running or resumable transfer uses their directory.",
///      "type": "integer"
///    },
///    "removed": {
///      "description": "Absolute paths removed (or, under dry_run, that would be removed).",
///      "type": "array",
///      "items": {
///        "type": "string"
///      }
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CleanupStaleFiles {
    /// Set when the sweep did not run to the end, for example when the transfer
    /// state was unreadable. Nothing is removed in that case.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    ///Number of files whose removal or listing failed. The sweep goes on after each.
    pub failed: i64,
    ///Size of the files in `removed`.
    pub freed_bytes: i64,
    ///Number of stale-looking files kept because a running or resumable transfer uses their directory.
    pub protected: i64,
    ///Absolute paths removed (or, under dry_run, that would be removed).
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub removed: ::std::vec::Vec<::std::string::String>,
}
impl ::std::convert::From<&CleanupStaleFiles> for CleanupStaleFiles {
    fn from(value: &CleanupStaleFiles) -> Self {
        value.clone()
    }
}
///`ClearPendingResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "index_id": {
///      "type": "string"
///    },
///    "message": {
///      "type": "string"
///    },
///    "status": {
///      "type": "string",
///      "enum": [
///        "cleared"
///      ]
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ClearPendingResponse {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub index_id: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub message: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<ClearPendingResponseStatus>,
}
impl ::std::convert::From<&ClearPendingResponse> for ClearPendingResponse {
    fn from(value: &ClearPendingResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for ClearPendingResponse {
    fn default() -> Self {
        Self {
            index_id: Default::default(),
            message: Default::default(),
            status: Default::default(),
        }
    }
}
///`ClearPendingResponseStatus`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "string",
///  "enum": [
///    "cleared"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum ClearPendingResponseStatus {
    #[serde(rename = "cleared")]
    Cleared,
}
impl ::std::convert::From<&Self> for ClearPendingResponseStatus {
    fn from(value: &ClearPendingResponseStatus) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for ClearPendingResponseStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Cleared => f.write_str("cleared"),
        }
    }
}
impl ::std::str::FromStr for ClearPendingResponseStatus {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "cleared" => Ok(Self::Cleared),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ClearPendingResponseStatus {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for ClearPendingResponseStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ClearPendingResponseStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ClearResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "index_id": {
///      "type": "string"
///    },
///    "message": {
///      "type": "string"
///    },
///    "status": {
///      "type": "string",
///      "enum": [
///        "cleared"
///      ]
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ClearResponse {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub index_id: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub message: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<ClearResponseStatus>,
}
impl ::std::convert::From<&ClearResponse> for ClearResponse {
    fn from(value: &ClearResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for ClearResponse {
    fn default() -> Self {
        Self {
            index_id: Default::default(),
            message: Default::default(),
            status: Default::default(),
        }
    }
}
///`ClearResponseStatus`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "string",
///  "enum": [
///    "cleared"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum ClearResponseStatus {
    #[serde(rename = "cleared")]
    Cleared,
}
impl ::std::convert::From<&Self> for ClearResponseStatus {
    fn from(value: &ClearResponseStatus) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for ClearResponseStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Cleared => f.write_str("cleared"),
        }
    }
}
impl ::std::str::FromStr for ClearResponseStatus {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "cleared" => Ok(Self::Cleared),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ClearResponseStatus {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for ClearResponseStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ClearResponseStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ClusterHealthResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "alive_nodes": {
///      "type": "integer"
///    },
///    "cluster_size": {
///      "type": "integer"
///    },
///    "raft_has_leader": {
///      "type": "boolean"
///    },
///    "status": {
///      "type": "string",
///      "enum": [
///        "ok",
///        "degraded",
///        "unhealthy"
///      ]
///    },
///    "under_replicated_shards": {
///      "type": "integer"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ClusterHealthResponse {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub alive_nodes: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub cluster_size: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub raft_has_leader: ::std::option::Option<bool>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<ClusterHealthResponseStatus>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub under_replicated_shards: ::std::option::Option<i64>,
}
impl ::std::convert::From<&ClusterHealthResponse> for ClusterHealthResponse {
    fn from(value: &ClusterHealthResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for ClusterHealthResponse {
    fn default() -> Self {
        Self {
            alive_nodes: Default::default(),
            cluster_size: Default::default(),
            raft_has_leader: Default::default(),
            status: Default::default(),
            under_replicated_shards: Default::default(),
        }
    }
}
///`ClusterHealthResponseStatus`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "string",
///  "enum": [
///    "ok",
///    "degraded",
///    "unhealthy"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum ClusterHealthResponseStatus {
    #[serde(rename = "ok")]
    Ok,
    #[serde(rename = "degraded")]
    Degraded,
    #[serde(rename = "unhealthy")]
    Unhealthy,
}
impl ::std::convert::From<&Self> for ClusterHealthResponseStatus {
    fn from(value: &ClusterHealthResponseStatus) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for ClusterHealthResponseStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Ok => f.write_str("ok"),
            Self::Degraded => f.write_str("degraded"),
            Self::Unhealthy => f.write_str("unhealthy"),
        }
    }
}
impl ::std::str::FromStr for ClusterHealthResponseStatus {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "ok" => Ok(Self::Ok),
            "degraded" => Ok(Self::Degraded),
            "unhealthy" => Ok(Self::Unhealthy),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ClusterHealthResponseStatus {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for ClusterHealthResponseStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ClusterHealthResponseStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/// The content of one index summed over its shards in cluster mode. Each shard counts once,
/// from its most caught-up replica, so every node reports the same totals once the replicas
/// converge. Present only on index reads from a cluster node.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "The content of one index summed over its shards in cluster mode. Each shard counts once,\nfrom its most caught-up replica, so every node reports the same totals once the replicas\nconverge. Present only on index reads from a cluster node.\n",
///  "type": "object",
///  "required": [
///    "bytes",
///    "chunks",
///    "documents",
///    "partial",
///    "shards_ok",
///    "shards_total"
///  ],
///  "properties": {
///    "bytes": {
///      "type": "integer",
///      "format": "int64"
///    },
///    "chunks": {
///      "type": "integer",
///      "format": "int64"
///    },
///    "documents": {
///      "type": "integer",
///      "format": "int64"
///    },
///    "partial": {
///      "description": "True when a shard had no replica that answered, so the totals leave it out.",
///      "type": "boolean"
///    },
///    "shards_ok": {
///      "description": "Shards with at least one replica that answered.",
///      "type": "integer"
///    },
///    "shards_total": {
///      "type": "integer"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ClusterIndexCounts {
    pub bytes: i64,
    pub chunks: i64,
    pub documents: i64,
    ///True when a shard had no replica that answered, so the totals leave it out.
    pub partial: bool,
    ///Shards with at least one replica that answered.
    pub shards_ok: i64,
    pub shards_total: i64,
}
impl ::std::convert::From<&ClusterIndexCounts> for ClusterIndexCounts {
    fn from(value: &ClusterIndexCounts) -> Self {
        value.clone()
    }
}
///Body of `GET /v1/jobs?scope=cluster` on a cluster node.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "Body of `GET /v1/jobs?scope=cluster` on a cluster node.",
///  "type": "object",
///  "required": [
///    "jobs",
///    "nodes_down",
///    "nodes_ok",
///    "nodes_total",
///    "partial",
///    "total"
///  ],
///  "properties": {
///    "jobs": {
///      "description": "The jobs of every node that answered, newest first.",
///      "type": "array",
///      "items": {
///        "allOf": [
///          {
///            "$ref": "#/definitions/Job"
///          },
///          {
///            "type": "object",
///            "properties": {
///              "node": {
///                "description": "The node that holds the job.",
///                "type": "string"
///              }
///            }
///          }
///        ]
///      }
///    },
///    "nodes_down": {
///      "description": "Nodes that did not answer or sent an unreadable answer.",
///      "type": "array",
///      "items": {
///        "type": "string"
///      }
///    },
///    "nodes_ok": {
///      "description": "Number of nodes that answered.",
///      "type": "integer"
///    },
///    "nodes_total": {
///      "description": "Number of nodes that the cluster knows.",
///      "type": "integer"
///    },
///    "partial": {
///      "description": "True when one or more nodes did not answer.",
///      "type": "boolean"
///    },
///    "total": {
///      "description": "Number of jobs in `jobs`.",
///      "type": "integer"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ClusterJobs {
    ///The jobs of every node that answered, newest first.
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub jobs: ::std::vec::Vec<ClusterJobsJobsItem>,
    ///Nodes that did not answer or sent an unreadable answer.
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub nodes_down: ::std::vec::Vec<::std::string::String>,
    ///Number of nodes that answered.
    pub nodes_ok: i64,
    ///Number of nodes that the cluster knows.
    pub nodes_total: i64,
    ///True when one or more nodes did not answer.
    pub partial: bool,
    ///Number of jobs in `jobs`.
    pub total: i64,
}
impl ::std::convert::From<&ClusterJobs> for ClusterJobs {
    fn from(value: &ClusterJobs) -> Self {
        value.clone()
    }
}
///`ClusterJobsJobsItem`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "allOf": [
///    {
///      "$ref": "#/definitions/Job"
///    },
///    {
///      "type": "object",
///      "properties": {
///        "node": {
///          "description": "The node that holds the job.",
///          "type": "string"
///        }
///      }
///    }
///  ]
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ClusterJobsJobsItem {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub completed_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub created_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub index_id: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub job_id: ::std::option::Option<::std::string::String>,
    /// `reembed` is a hot model switch. `compaction`, `backup` and `restore` are records of
    /// work the schedulers and handlers run, listed so they show in the job views.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub kind: ::std::option::Option<ClusterJobsJobsItemKind>,
    ///The node that holds the job.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub node: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub progress: ::std::option::Option<JobProgress>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub started_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<ClusterJobsJobsItemStatus>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub tenant_id: ::std::option::Option<::std::string::String>,
}
impl ::std::convert::From<&ClusterJobsJobsItem> for ClusterJobsJobsItem {
    fn from(value: &ClusterJobsJobsItem) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for ClusterJobsJobsItem {
    fn default() -> Self {
        Self {
            completed_at: Default::default(),
            created_at: Default::default(),
            error: Default::default(),
            index_id: Default::default(),
            job_id: Default::default(),
            kind: Default::default(),
            node: Default::default(),
            progress: Default::default(),
            started_at: Default::default(),
            status: Default::default(),
            tenant_id: Default::default(),
        }
    }
}
/// `reembed` is a hot model switch. `compaction`, `backup` and `restore` are records of
/// work the schedulers and handlers run, listed so they show in the job views.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "`reembed` is a hot model switch. `compaction`, `backup` and `restore` are records of\nwork the schedulers and handlers run, listed so they show in the job views.\n",
///  "type": "string",
///  "enum": [
///    "reembed",
///    "compaction",
///    "backup",
///    "restore"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum ClusterJobsJobsItemKind {
    #[serde(rename = "reembed")]
    Reembed,
    #[serde(rename = "compaction")]
    Compaction,
    #[serde(rename = "backup")]
    Backup,
    #[serde(rename = "restore")]
    Restore,
}
impl ::std::convert::From<&Self> for ClusterJobsJobsItemKind {
    fn from(value: &ClusterJobsJobsItemKind) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for ClusterJobsJobsItemKind {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Reembed => f.write_str("reembed"),
            Self::Compaction => f.write_str("compaction"),
            Self::Backup => f.write_str("backup"),
            Self::Restore => f.write_str("restore"),
        }
    }
}
impl ::std::str::FromStr for ClusterJobsJobsItemKind {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "reembed" => Ok(Self::Reembed),
            "compaction" => Ok(Self::Compaction),
            "backup" => Ok(Self::Backup),
            "restore" => Ok(Self::Restore),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ClusterJobsJobsItemKind {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for ClusterJobsJobsItemKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ClusterJobsJobsItemKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ClusterJobsJobsItemStatus`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "string",
///  "enum": [
///    "queued",
///    "running",
///    "completed",
///    "failed"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum ClusterJobsJobsItemStatus {
    #[serde(rename = "queued")]
    Queued,
    #[serde(rename = "running")]
    Running,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
}
impl ::std::convert::From<&Self> for ClusterJobsJobsItemStatus {
    fn from(value: &ClusterJobsJobsItemStatus) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for ClusterJobsJobsItemStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Queued => f.write_str("queued"),
            Self::Running => f.write_str("running"),
            Self::Completed => f.write_str("completed"),
            Self::Failed => f.write_str("failed"),
        }
    }
}
impl ::std::str::FromStr for ClusterJobsJobsItemStatus {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "queued" => Ok(Self::Queued),
            "running" => Ok(Self::Running),
            "completed" => Ok(Self::Completed),
            "failed" => Ok(Self::Failed),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ClusterJobsJobsItemStatus {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for ClusterJobsJobsItemStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ClusterJobsJobsItemStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ClusterNodeView`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "addr": {
///      "type": "string"
///    },
///    "id": {
///      "type": "string"
///    },
///    "last_seen": {
///      "type": "string",
///      "format": "date-time"
///    },
///    "state": {
///      "type": "string",
///      "enum": [
///        "alive",
///        "suspect",
///        "dead"
///      ]
///    },
///    "zone": {
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ClusterNodeView {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub addr: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub last_seen: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub state: ::std::option::Option<ClusterNodeViewState>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub zone: ::std::option::Option<::std::string::String>,
}
impl ::std::convert::From<&ClusterNodeView> for ClusterNodeView {
    fn from(value: &ClusterNodeView) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for ClusterNodeView {
    fn default() -> Self {
        Self {
            addr: Default::default(),
            id: Default::default(),
            last_seen: Default::default(),
            state: Default::default(),
            zone: Default::default(),
        }
    }
}
///`ClusterNodeViewState`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "string",
///  "enum": [
///    "alive",
///    "suspect",
///    "dead"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum ClusterNodeViewState {
    #[serde(rename = "alive")]
    Alive,
    #[serde(rename = "suspect")]
    Suspect,
    #[serde(rename = "dead")]
    Dead,
}
impl ::std::convert::From<&Self> for ClusterNodeViewState {
    fn from(value: &ClusterNodeViewState) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for ClusterNodeViewState {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Alive => f.write_str("alive"),
            Self::Suspect => f.write_str("suspect"),
            Self::Dead => f.write_str("dead"),
        }
    }
}
impl ::std::str::FromStr for ClusterNodeViewState {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "alive" => Ok(Self::Alive),
            "suspect" => Ok(Self::Suspect),
            "dead" => Ok(Self::Dead),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ClusterNodeViewState {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for ClusterNodeViewState {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ClusterNodeViewState {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ClusterShardView`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "id": {
///      "type": "string"
///    },
///    "primary": {
///      "type": "string"
///    },
///    "replicas": {
///      "type": "array",
///      "items": {
///        "type": "string"
///      }
///    },
///    "zone_placement": {
///      "type": "object",
///      "additionalProperties": {
///        "type": "string"
///      }
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ClusterShardView {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub primary: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub replicas: ::std::vec::Vec<::std::string::String>,
    #[serde(
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub zone_placement: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
}
impl ::std::convert::From<&ClusterShardView> for ClusterShardView {
    fn from(value: &ClusterShardView) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for ClusterShardView {
    fn default() -> Self {
        Self {
            id: Default::default(),
            primary: Default::default(),
            replicas: Default::default(),
            zone_placement: Default::default(),
        }
    }
}
///`CompactAllResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "message": {
///      "type": "string"
///    },
///    "queued": {
///      "description": "IDs of indexes newly scheduled by this request.",
///      "type": "array",
///      "items": {
///        "type": "string"
///      }
///    },
///    "queued_count": {
///      "type": "integer"
///    },
///    "skipped": {
///      "description": "Indexes already queued or in flight, skipped rather than re-queued.",
///      "type": "array",
///      "items": {
///        "$ref": "#/definitions/CompactAllSkipped"
///      }
///    },
///    "skipped_count": {
///      "type": "integer"
///    },
///    "tenant_id": {
///      "type": "string"
///    },
///    "total_indexes": {
///      "type": "integer"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CompactAllResponse {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub message: ::std::option::Option<::std::string::String>,
    ///IDs of indexes newly scheduled by this request.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub queued: ::std::vec::Vec<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub queued_count: ::std::option::Option<i64>,
    ///Indexes already queued or in flight, skipped rather than re-queued.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub skipped: ::std::vec::Vec<CompactAllSkipped>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub skipped_count: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub tenant_id: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub total_indexes: ::std::option::Option<i64>,
}
impl ::std::convert::From<&CompactAllResponse> for CompactAllResponse {
    fn from(value: &CompactAllResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for CompactAllResponse {
    fn default() -> Self {
        Self {
            message: Default::default(),
            queued: Default::default(),
            queued_count: Default::default(),
            skipped: Default::default(),
            skipped_count: Default::default(),
            tenant_id: Default::default(),
            total_indexes: Default::default(),
        }
    }
}
///`CompactAllSkipped`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "index_id": {
///      "type": "string"
///    },
///    "reason": {
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CompactAllSkipped {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub index_id: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub reason: ::std::option::Option<::std::string::String>,
}
impl ::std::convert::From<&CompactAllSkipped> for CompactAllSkipped {
    fn from(value: &CompactAllSkipped) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for CompactAllSkipped {
    fn default() -> Self {
        Self {
            index_id: Default::default(),
            reason: Default::default(),
        }
    }
}
///`CompactResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "index_id": {
///      "type": "string"
///    },
///    "message": {
///      "type": "string"
///    },
///    "shards": {
///      "description": "Shard keys (`<index_id>#<seq>`) that this call queued next to the\nindex itself. Absent when this node hosts no sibling shard of\nthe index.\n",
///      "type": "array",
///      "items": {
///        "type": "string"
///      }
///    },
///    "status": {
///      "description": "Always `compacting`, never `compacted`: compaction runs in the\nbackground and nothing has been merged when this returns. Track\ncompletion via GET /v1/jobs.\n",
///      "type": "string",
///      "enum": [
///        "compacting"
///      ]
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CompactResponse {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub index_id: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub message: ::std::option::Option<::std::string::String>,
    /// Shard keys (`<index_id>#<seq>`) that this call queued next to the
    /// index itself. Absent when this node hosts no sibling shard of
    /// the index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub shards: ::std::vec::Vec<::std::string::String>,
    /// Always `compacting`, never `compacted`: compaction runs in the
    /// background and nothing has been merged when this returns. Track
    /// completion via GET /v1/jobs.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<CompactResponseStatus>,
}
impl ::std::convert::From<&CompactResponse> for CompactResponse {
    fn from(value: &CompactResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for CompactResponse {
    fn default() -> Self {
        Self {
            index_id: Default::default(),
            message: Default::default(),
            shards: Default::default(),
            status: Default::default(),
        }
    }
}
/// Always `compacting`, never `compacted`: compaction runs in the
/// background and nothing has been merged when this returns. Track
/// completion via GET /v1/jobs.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "Always `compacting`, never `compacted`: compaction runs in the\nbackground and nothing has been merged when this returns. Track\ncompletion via GET /v1/jobs.\n",
///  "type": "string",
///  "enum": [
///    "compacting"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum CompactResponseStatus {
    #[serde(rename = "compacting")]
    Compacting,
}
impl ::std::convert::From<&Self> for CompactResponseStatus {
    fn from(value: &CompactResponseStatus) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for CompactResponseStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Compacting => f.write_str("compacting"),
        }
    }
}
impl ::std::str::FromStr for CompactResponseStatus {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "compacting" => Ok(Self::Compacting),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CompactResponseStatus {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for CompactResponseStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CompactResponseStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/// On-disk compression mode for index embeddings. Determines how
/// compaction persists per-vector data and consequently the storage
/// footprint and search-time behavior.
///
/// - `scalar`: scalar-quantized codes.
/// - `binary`: binary-quantized codes.
/// - `pq`: product-quantized codes.
/// - `recompute`: recomputes embeddings from stored chunk text.
///
/// The internal legacy `none` mode is not selectable through this API.
///
/// Empty string defers to the server's `--default-compression` flag
/// (default: `recompute`).
///
/// See `docs/COMPRESSION.md` for trade-offs, scale-dependent storage
/// math, and the migration playbook.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "On-disk compression mode for index embeddings. Determines how\ncompaction persists per-vector data and consequently the storage\nfootprint and search-time behavior.\n\n- `scalar`: scalar-quantized codes.\n- `binary`: binary-quantized codes.\n- `pq`: product-quantized codes.\n- `recompute`: recomputes embeddings from stored chunk text.\n\nThe internal legacy `none` mode is not selectable through this API.\n\nEmpty string defers to the server's `--default-compression` flag\n(default: `recompute`).\n\nSee `docs/COMPRESSION.md` for trade-offs, scale-dependent storage\nmath, and the migration playbook.\n",
///  "type": "string",
///  "enum": [
///    "",
///    "scalar",
///    "binary",
///    "pq",
///    "recompute"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum Compression {
    #[serde(rename = "")]
    X,
    #[serde(rename = "scalar")]
    Scalar,
    #[serde(rename = "binary")]
    Binary,
    #[serde(rename = "pq")]
    Pq,
    #[serde(rename = "recompute")]
    Recompute,
}
impl ::std::convert::From<&Self> for Compression {
    fn from(value: &Compression) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for Compression {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::X => f.write_str(""),
            Self::Scalar => f.write_str("scalar"),
            Self::Binary => f.write_str("binary"),
            Self::Pq => f.write_str("pq"),
            Self::Recompute => f.write_str("recompute"),
        }
    }
}
impl ::std::str::FromStr for Compression {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "" => Ok(Self::X),
            "scalar" => Ok(Self::Scalar),
            "binary" => Ok(Self::Binary),
            "pq" => Ok(Self::Pq),
            "recompute" => Ok(Self::Recompute),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for Compression {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for Compression {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for Compression {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/// Returns the passages of the `k`-result pool that fit a token budget.
/// Passages are taken in rank order. A passage that does not fit is
/// skipped and the scan goes on. A passage whose whitespace-normalised
/// text a kept passage already carries is dropped. Each kept passage
/// gains `tokens` and `cite`. The response gains `context`. Needs
/// passage text: it returns 400 with `filter.omit_text`, `group_by` or
/// `related_to`, and on a sharded index. It bypasses the result cache.
/// `k` is the pool size. Unset is the legacy response.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "Returns the passages of the `k`-result pool that fit a token budget.\nPassages are taken in rank order. A passage that does not fit is\nskipped and the scan goes on. A passage whose whitespace-normalised\ntext a kept passage already carries is dropped. Each kept passage\ngains `tokens` and `cite`. The response gains `context`. Needs\npassage text: it returns 400 with `filter.omit_text`, `group_by` or\n`related_to`, and on a sharded index. It bypasses the result cache.\n`k` is the pool size. Unset is the legacy response.\n",
///  "type": "object",
///  "required": [
///    "tokens"
///  ],
///  "properties": {
///    "tokens": {
///      "description": "The token budget.",
///      "type": "integer",
///      "maximum": 32768.0,
///      "minimum": 1.0
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ContextBudget {
    ///The token budget.
    pub tokens: ::std::num::NonZeroU64,
}
impl ::std::convert::From<&ContextBudget> for ContextBudget {
    fn from(value: &ContextBudget) -> Self {
        value.clone()
    }
}
///Set when the request had `context_budget`.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "Set when the request had `context_budget`.",
///  "type": "object",
///  "required": [
///    "budget",
///    "candidates",
///    "dropped_duplicates",
///    "dropped_over_budget",
///    "token_count_source",
///    "tokens_used"
///  ],
///  "properties": {
///    "budget": {
///      "type": "integer"
///    },
///    "candidates": {
///      "description": "Size of the pool the budget was applied to.",
///      "type": "integer"
///    },
///    "dropped_duplicates": {
///      "type": "integer"
///    },
///    "dropped_over_budget": {
///      "description": "Passages skipped because they did not fit the budget left at their turn.",
///      "type": "integer"
///    },
///    "token_count_source": {
///      "description": "`local_tokenizer` counts in the vocabulary of the index's bundled\nembedding model (an index with its own vectors never uses it).\n`byte_bound` uses the text length in bytes, an upper bound for any\ntokenizer that spends at least one byte per token. `mixed` is both.\nA `local_tokenizer` count is not the count of the client's own model.\n",
///      "type": "string",
///      "enum": [
///        "local_tokenizer",
///        "byte_bound",
///        "mixed"
///      ]
///    },
///    "tokens_used": {
///      "description": "Sum of `tokens` over the returned results; at most `budget`.",
///      "type": "integer"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ContextInfo {
    pub budget: i64,
    ///Size of the pool the budget was applied to.
    pub candidates: i64,
    pub dropped_duplicates: i64,
    ///Passages skipped because they did not fit the budget left at their turn.
    pub dropped_over_budget: i64,
    /// `local_tokenizer` counts in the vocabulary of the index's bundled
    /// embedding model (an index with its own vectors never uses it).
    /// `byte_bound` uses the text length in bytes, an upper bound for any
    /// tokenizer that spends at least one byte per token. `mixed` is both.
    /// A `local_tokenizer` count is not the count of the client's own model.
    pub token_count_source: ContextInfoTokenCountSource,
    ///Sum of `tokens` over the returned results; at most `budget`.
    pub tokens_used: i64,
}
impl ::std::convert::From<&ContextInfo> for ContextInfo {
    fn from(value: &ContextInfo) -> Self {
        value.clone()
    }
}
/// `local_tokenizer` counts in the vocabulary of the index's bundled
/// embedding model (an index with its own vectors never uses it).
/// `byte_bound` uses the text length in bytes, an upper bound for any
/// tokenizer that spends at least one byte per token. `mixed` is both.
/// A `local_tokenizer` count is not the count of the client's own model.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "`local_tokenizer` counts in the vocabulary of the index's bundled\nembedding model (an index with its own vectors never uses it).\n`byte_bound` uses the text length in bytes, an upper bound for any\ntokenizer that spends at least one byte per token. `mixed` is both.\nA `local_tokenizer` count is not the count of the client's own model.\n",
///  "type": "string",
///  "enum": [
///    "local_tokenizer",
///    "byte_bound",
///    "mixed"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum ContextInfoTokenCountSource {
    #[serde(rename = "local_tokenizer")]
    LocalTokenizer,
    #[serde(rename = "byte_bound")]
    ByteBound,
    #[serde(rename = "mixed")]
    Mixed,
}
impl ::std::convert::From<&Self> for ContextInfoTokenCountSource {
    fn from(value: &ContextInfoTokenCountSource) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for ContextInfoTokenCountSource {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::LocalTokenizer => f.write_str("local_tokenizer"),
            Self::ByteBound => f.write_str("byte_bound"),
            Self::Mixed => f.write_str("mixed"),
        }
    }
}
impl ::std::str::FromStr for ContextInfoTokenCountSource {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "local_tokenizer" => Ok(Self::LocalTokenizer),
            "byte_bound" => Ok(Self::ByteBound),
            "mixed" => Ok(Self::Mixed),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ContextInfoTokenCountSource {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for ContextInfoTokenCountSource {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ContextInfoTokenCountSource {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`CreateApiKeyRequest`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "required": [
///    "name",
///    "user_id"
///  ],
///  "properties": {
///    "name": {
///      "description": "Human-readable label stored alongside the key.",
///      "type": "string"
///    },
///    "role": {
///      "description": "Role the key carries. Required when `user_id` does not name an\nexisting user. When it names one, the role must equal that\nuser's role. Mint an `admin` key first: once a tenant has a key,\nonly an admin key of that tenant can create or revoke keys.\n",
///      "type": "string",
///      "enum": [
///        "admin",
///        "editor",
///        "viewer"
///      ]
///    },
///    "user_id": {
///      "description": "Owning user ID (`u_` prefix). Without `role`, it must name an\nexisting user inside the tenant. With `role`, it may name a new\nprincipal: the key record stores the role.\n",
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CreateApiKeyRequest {
    ///Human-readable label stored alongside the key.
    pub name: ::std::string::String,
    /// Role the key carries. Required when `user_id` does not name an
    /// existing user. When it names one, the role must equal that
    /// user's role. Mint an `admin` key first: once a tenant has a key,
    /// only an admin key of that tenant can create or revoke keys.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub role: ::std::option::Option<CreateApiKeyRequestRole>,
    /// Owning user ID (`u_` prefix). Without `role`, it must name an
    /// existing user inside the tenant. With `role`, it may name a new
    /// principal: the key record stores the role.
    pub user_id: ::std::string::String,
}
impl ::std::convert::From<&CreateApiKeyRequest> for CreateApiKeyRequest {
    fn from(value: &CreateApiKeyRequest) -> Self {
        value.clone()
    }
}
/// Role the key carries. Required when `user_id` does not name an
/// existing user. When it names one, the role must equal that
/// user's role. Mint an `admin` key first: once a tenant has a key,
/// only an admin key of that tenant can create or revoke keys.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "Role the key carries. Required when `user_id` does not name an\nexisting user. When it names one, the role must equal that\nuser's role. Mint an `admin` key first: once a tenant has a key,\nonly an admin key of that tenant can create or revoke keys.\n",
///  "type": "string",
///  "enum": [
///    "admin",
///    "editor",
///    "viewer"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum CreateApiKeyRequestRole {
    #[serde(rename = "admin")]
    Admin,
    #[serde(rename = "editor")]
    Editor,
    #[serde(rename = "viewer")]
    Viewer,
}
impl ::std::convert::From<&Self> for CreateApiKeyRequestRole {
    fn from(value: &CreateApiKeyRequestRole) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for CreateApiKeyRequestRole {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Admin => f.write_str("admin"),
            Self::Editor => f.write_str("editor"),
            Self::Viewer => f.write_str("viewer"),
        }
    }
}
impl ::std::str::FromStr for CreateApiKeyRequestRole {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "admin" => Ok(Self::Admin),
            "editor" => Ok(Self::Editor),
            "viewer" => Ok(Self::Viewer),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CreateApiKeyRequestRole {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for CreateApiKeyRequestRole {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CreateApiKeyRequestRole {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`CreateApiKeyResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "required": [
///    "created_at",
///    "id",
///    "name",
///    "plaintext",
///    "user_id"
///  ],
///  "properties": {
///    "created_at": {
///      "type": "string",
///      "format": "date-time"
///    },
///    "id": {
///      "description": "Stable key identifier (e.g. `k_abc123`).",
///      "type": "string"
///    },
///    "name": {
///      "type": "string"
///    },
///    "plaintext": {
///      "description": "The plaintext API token. RETURNED EXACTLY ONCE. The server\nstores only the argon2id hash; losing this value requires\nrotating the key.\n",
///      "type": "string"
///    },
///    "user_id": {
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone)]
pub struct CreateApiKeyResponse {
    pub created_at: ::chrono::DateTime<::chrono::offset::Utc>,
    ///Stable key identifier (e.g. `k_abc123`).
    pub id: ::std::string::String,
    pub name: ::std::string::String,
    /// The plaintext API token. RETURNED EXACTLY ONCE. The server
    /// stores only the argon2id hash; losing this value requires
    /// rotating the key.
    pub plaintext: ::std::string::String,
    pub user_id: ::std::string::String,
}
impl ::std::convert::From<&CreateApiKeyResponse> for CreateApiKeyResponse {
    fn from(value: &CreateApiKeyResponse) -> Self {
        value.clone()
    }
}
///`CreateBackupResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "backup_id": {
///      "type": "string"
///    },
///    "manifest": {
///      "$ref": "#/definitions/BackupManifest"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CreateBackupResponse {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub backup_id: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub manifest: ::std::option::Option<BackupManifest>,
}
impl ::std::convert::From<&CreateBackupResponse> for CreateBackupResponse {
    fn from(value: &CreateBackupResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for CreateBackupResponse {
    fn default() -> Self {
        Self {
            backup_id: Default::default(),
            manifest: Default::default(),
        }
    }
}
///`CreateIndexRequest`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "required": [
///    "name"
///  ],
///  "properties": {
///    "approximate": {
///      "description": "If true, skip the exact rerank step during PQ-mode search\n(TwoLevelSearcher.RerankRatio = 0). Recall drops ~1-2%;\nlatency drops 10-50x on the rerank-bound path. No-op for\nnon-PQ compression modes (`recompute`, `none`, `scalar`,\n`binary`) — those have no rerank step to skip. Defaults to\nfalse. See `docs/COMPRESSION.md` § \"Approximate-only mode\".\n",
///      "type": "boolean"
///    },
///    "chunk_overlap": {
///      "description": "Optional per-index override of the server-wide chunker overlap\ndefault (50 bytes). Must be `>= 0` and strictly less than\n`chunk_size`.\n\nValidated here only against `chunk_size`, not against the\nembedding model's token-limited EFFECTIVE chunk size (see\n`chunk_size` above). The chunker separately caps the overlap it\nactually uses to at most a quarter of the effective chunk size,\nso an overlap that looks valid against a large `chunk_size` can\nstill be reduced once the model's token budget shrinks the\neffective size.\n",
///      "type": "integer",
///      "minimum": 0.0
///    },
///    "chunk_size": {
///      "description": "Optional per-index override of the server-wide chunker default\n(512 bytes). Bounded to [64, 8192]; must be supplied together\nwith `chunk_overlap` (both omitted/zero means \"use the server\ndefault\"). Applied the next time this index's LiveIndex is\nopened; does not retroactively rechunk data ingested before the\noverride was set, and survives restarts and compaction.\n\nThe EFFECTIVE chunk size actually used may be smaller than this\nvalue: it is also capped by the configured embedding model's\ntoken limit (for example, a local_onnx model with a short input limit), so no chunk is ever built that the model would silently\ntruncate. This bound is independent of the [64, 8192] range\nchecked here — it depends on which embedding model the index\nuses — so a chunk_size accepted by this validation can still be\nclamped down at chunking time.\n",
///      "type": "integer",
///      "maximum": 8192.0,
///      "minimum": 64.0
///    },
///    "chunker_api_key_env": {
///      "description": "ENV VAR NAME holding the chunker bearer key. Same rules as `reranker_api_key_env`. Requires `chunker_url`.",
///      "type": "string",
///      "pattern": "^[A-Z_][A-Z0-9_]{0,127}$"
///    },
///    "chunker_max_chunks": {
///      "description": "Largest number of chunks one document may yield. More is an error. 0 means 2000. Requires `chunker_url`.",
///      "type": "integer",
///      "maximum": 100000.0,
///      "minimum": 0.0
///    },
///    "chunker_timeout_ms": {
///      "description": "Total timeout of one chunker call in milliseconds. 0 means 10000. Requires `chunker_url`.",
///      "type": "integer",
///      "maximum": 120000.0,
///      "minimum": 0.0
///    },
///    "chunker_url": {
///      "description": "Per-index external chunker. When set, ingest posts each document\nto this URL instead of using the in-process chunker (wire\ncontract: `ExternalChunkerRequest`, `ExternalChunkerResponse`).\nSame URL rules as `reranker_url`. `chunk_size` and\n`chunk_overlap` are sent as hints. A failed call fails the whole\ningest request with `502`; the server never falls back to the\nin-process chunker. Empty (the default) keeps the in-process\nchunker. Not replicated by `--raft`: set it on every node.\n",
///      "type": "string"
///    },
///    "compression": {
///      "description": "Compression mode for the new index. Optional; when omitted the\nserver's `--default-compression` value is used. Once set,\ncontrols the on-disk format produced by every subsequent\ncompaction. To change mode after creation use the offline\n`graphann recompact` CLI tool.\n",
///      "$ref": "#/definitions/Compression"
///    },
///    "description": {
///      "description": "Optional description.",
///      "type": "string"
///    },
///    "id": {
///      "description": "Optional custom index ID for deterministic creation (idempotent).",
///      "type": "string"
///    },
///    "name": {
///      "description": "Human-readable index name.",
///      "type": "string"
///    },
///    "reranker_api_key_env": {
///      "description": "ENV VAR NAME holding the reranker bearer key, sent as\n`Authorization: Bearer <value>`. Never send the key itself. The\nsame name rules and `--embedding-key-env-allowlist` policy as\n`embedding_api_key_env` apply. Requires `reranker_url`. A named\nvariable that is empty at search time counts as a rerank failure.\n",
///      "type": "string",
///      "pattern": "^[A-Z_][A-Z0-9_]{0,127}$"
///    },
///    "reranker_model": {
///      "description": "Model name sent in the reranker request body. Requires `reranker_url`. At most 256 bytes.",
///      "type": "string"
///    },
///    "reranker_url": {
///      "description": "Per-index cross-encoder reranker, a llama.cpp-compatible\n`/v1/rerank` endpoint. When set, searches on this index with\n`rerank=true` use it instead of the server-wide `--reranker-url`.\nMust be an `http` or `https` URL with a host, at most 2048 bytes.\nThe URL is operator-provided and is not restricted to public\naddresses. Logs show it without credentials, query or fragment.\nEmpty (the default) uses the server-wide reranker. Creating or\nchanging it needs the admin role.\n",
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CreateIndexRequest {
    /// If true, skip the exact rerank step during PQ-mode search
    /// (TwoLevelSearcher.RerankRatio = 0). Recall drops ~1-2%;
    /// latency drops 10-50x on the rerank-bound path. No-op for
    /// non-PQ compression modes (`recompute`, `none`, `scalar`,
    /// `binary`) — those have no rerank step to skip. Defaults to
    /// false. See `docs/COMPRESSION.md` § "Approximate-only mode".
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub approximate: ::std::option::Option<bool>,
    /// Optional per-index override of the server-wide chunker overlap
    /// default (50 bytes). Must be `>= 0` and strictly less than
    /// `chunk_size`.
    ///
    /// Validated here only against `chunk_size`, not against the
    /// embedding model's token-limited EFFECTIVE chunk size (see
    /// `chunk_size` above). The chunker separately caps the overlap it
    /// actually uses to at most a quarter of the effective chunk size,
    /// so an overlap that looks valid against a large `chunk_size` can
    /// still be reduced once the model's token budget shrinks the
    /// effective size.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunk_overlap: ::std::option::Option<u64>,
    /// Optional per-index override of the server-wide chunker default
    /// (512 bytes). Bounded to [64, 8192]; must be supplied together
    /// with `chunk_overlap` (both omitted/zero means "use the server
    /// default"). Applied the next time this index's LiveIndex is
    /// opened; does not retroactively rechunk data ingested before the
    /// override was set, and survives restarts and compaction.
    ///
    /// The EFFECTIVE chunk size actually used may be smaller than this
    /// value: it is also capped by the configured embedding model's
    /// token limit (for example, a local_onnx model with a short input limit), so no chunk is ever built that the model would silently
    /// truncate. This bound is independent of the [64, 8192] range
    /// checked here — it depends on which embedding model the index
    /// uses — so a chunk_size accepted by this validation can still be
    /// clamped down at chunking time.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunk_size: ::std::option::Option<i64>,
    ///ENV VAR NAME holding the chunker bearer key. Same rules as `reranker_api_key_env`. Requires `chunker_url`.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunker_api_key_env: ::std::option::Option<CreateIndexRequestChunkerApiKeyEnv>,
    ///Largest number of chunks one document may yield. More is an error. 0 means 2000. Requires `chunker_url`.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunker_max_chunks: ::std::option::Option<i64>,
    ///Total timeout of one chunker call in milliseconds. 0 means 10000. Requires `chunker_url`.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunker_timeout_ms: ::std::option::Option<i64>,
    /// Per-index external chunker. When set, ingest posts each document
    /// to this URL instead of using the in-process chunker (wire
    /// contract: `ExternalChunkerRequest`, `ExternalChunkerResponse`).
    /// Same URL rules as `reranker_url`. `chunk_size` and
    /// `chunk_overlap` are sent as hints. A failed call fails the whole
    /// ingest request with `502`; the server never falls back to the
    /// in-process chunker. Empty (the default) keeps the in-process
    /// chunker. Not replicated by `--raft`: set it on every node.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunker_url: ::std::option::Option<::std::string::String>,
    /// Compression mode for the new index. Optional; when omitted the
    /// server's `--default-compression` value is used. Once set,
    /// controls the on-disk format produced by every subsequent
    /// compaction. To change mode after creation use the offline
    /// `graphann recompact` CLI tool.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub compression: ::std::option::Option<Compression>,
    ///Optional description.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub description: ::std::option::Option<::std::string::String>,
    ///Optional custom index ID for deterministic creation (idempotent).
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    ///Human-readable index name.
    pub name: ::std::string::String,
    /// ENV VAR NAME holding the reranker bearer key, sent as
    /// `Authorization: Bearer <value>`. Never send the key itself. The
    /// same name rules and `--embedding-key-env-allowlist` policy as
    /// `embedding_api_key_env` apply. Requires `reranker_url`. A named
    /// variable that is empty at search time counts as a rerank failure.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub reranker_api_key_env: ::std::option::Option<CreateIndexRequestRerankerApiKeyEnv>,
    ///Model name sent in the reranker request body. Requires `reranker_url`. At most 256 bytes.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub reranker_model: ::std::option::Option<::std::string::String>,
    /// Per-index cross-encoder reranker, a llama.cpp-compatible
    /// `/v1/rerank` endpoint. When set, searches on this index with
    /// `rerank=true` use it instead of the server-wide `--reranker-url`.
    /// Must be an `http` or `https` URL with a host, at most 2048 bytes.
    /// The URL is operator-provided and is not restricted to public
    /// addresses. Logs show it without credentials, query or fragment.
    /// Empty (the default) uses the server-wide reranker. Creating or
    /// changing it needs the admin role.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub reranker_url: ::std::option::Option<::std::string::String>,
}
impl ::std::convert::From<&CreateIndexRequest> for CreateIndexRequest {
    fn from(value: &CreateIndexRequest) -> Self {
        value.clone()
    }
}
///ENV VAR NAME holding the chunker bearer key. Same rules as `reranker_api_key_env`. Requires `chunker_url`.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "ENV VAR NAME holding the chunker bearer key. Same rules as `reranker_api_key_env`. Requires `chunker_url`.",
///  "type": "string",
///  "pattern": "^[A-Z_][A-Z0-9_]{0,127}$"
///}
/// ```
/// </details>
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct CreateIndexRequestChunkerApiKeyEnv(::std::string::String);
impl ::std::ops::Deref for CreateIndexRequestChunkerApiKeyEnv {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<CreateIndexRequestChunkerApiKeyEnv> for ::std::string::String {
    fn from(value: CreateIndexRequestChunkerApiKeyEnv) -> Self {
        value.0
    }
}
impl ::std::convert::From<&CreateIndexRequestChunkerApiKeyEnv>
    for CreateIndexRequestChunkerApiKeyEnv
{
    fn from(value: &CreateIndexRequestChunkerApiKeyEnv) -> Self {
        value.clone()
    }
}
impl ::std::str::FromStr for CreateIndexRequestChunkerApiKeyEnv {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
            ::std::sync::LazyLock::new(|| {
                ::regress::Regex::new("^[A-Z_][A-Z0-9_]{0,127}$").unwrap()
            });
        if PATTERN.find(value).is_none() {
            return Err("doesn't match pattern \"^[A-Z_][A-Z0-9_]{0,127}$\"".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for CreateIndexRequestChunkerApiKeyEnv {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for CreateIndexRequestChunkerApiKeyEnv {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CreateIndexRequestChunkerApiKeyEnv {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for CreateIndexRequestChunkerApiKeyEnv {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
/// ENV VAR NAME holding the reranker bearer key, sent as
/// `Authorization: Bearer <value>`. Never send the key itself. The
/// same name rules and `--embedding-key-env-allowlist` policy as
/// `embedding_api_key_env` apply. Requires `reranker_url`. A named
/// variable that is empty at search time counts as a rerank failure.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "ENV VAR NAME holding the reranker bearer key, sent as\n`Authorization: Bearer <value>`. Never send the key itself. The\nsame name rules and `--embedding-key-env-allowlist` policy as\n`embedding_api_key_env` apply. Requires `reranker_url`. A named\nvariable that is empty at search time counts as a rerank failure.\n",
///  "type": "string",
///  "pattern": "^[A-Z_][A-Z0-9_]{0,127}$"
///}
/// ```
/// </details>
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct CreateIndexRequestRerankerApiKeyEnv(::std::string::String);
impl ::std::ops::Deref for CreateIndexRequestRerankerApiKeyEnv {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<CreateIndexRequestRerankerApiKeyEnv> for ::std::string::String {
    fn from(value: CreateIndexRequestRerankerApiKeyEnv) -> Self {
        value.0
    }
}
impl ::std::convert::From<&CreateIndexRequestRerankerApiKeyEnv>
    for CreateIndexRequestRerankerApiKeyEnv
{
    fn from(value: &CreateIndexRequestRerankerApiKeyEnv) -> Self {
        value.clone()
    }
}
impl ::std::str::FromStr for CreateIndexRequestRerankerApiKeyEnv {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
            ::std::sync::LazyLock::new(|| {
                ::regress::Regex::new("^[A-Z_][A-Z0-9_]{0,127}$").unwrap()
            });
        if PATTERN.find(value).is_none() {
            return Err("doesn't match pattern \"^[A-Z_][A-Z0-9_]{0,127}$\"".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for CreateIndexRequestRerankerApiKeyEnv {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for CreateIndexRequestRerankerApiKeyEnv {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CreateIndexRequestRerankerApiKeyEnv {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for CreateIndexRequestRerankerApiKeyEnv {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`CreateTenantRequest`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "required": [
///    "name"
///  ],
///  "properties": {
///    "id": {
///      "description": "Optional custom tenant ID. An ID that exists gets 409, or the existing tenant when the request carries the node admin token.",
///      "type": "string"
///    },
///    "name": {
///      "description": "Human-readable tenant name.",
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CreateTenantRequest {
    ///Optional custom tenant ID. An ID that exists gets 409, or the existing tenant when the request carries the node admin token.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    ///Human-readable tenant name.
    pub name: ::std::string::String,
}
impl ::std::convert::From<&CreateTenantRequest> for CreateTenantRequest {
    fn from(value: &CreateTenantRequest) -> Self {
        value.clone()
    }
}
///`DeleteBackupResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "status": {
///      "type": "string",
///      "enum": [
///        "deleted"
///      ]
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DeleteBackupResponse {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<DeleteBackupResponseStatus>,
}
impl ::std::convert::From<&DeleteBackupResponse> for DeleteBackupResponse {
    fn from(value: &DeleteBackupResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for DeleteBackupResponse {
    fn default() -> Self {
        Self {
            status: Default::default(),
        }
    }
}
///`DeleteBackupResponseStatus`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "string",
///  "enum": [
///    "deleted"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum DeleteBackupResponseStatus {
    #[serde(rename = "deleted")]
    Deleted,
}
impl ::std::convert::From<&Self> for DeleteBackupResponseStatus {
    fn from(value: &DeleteBackupResponseStatus) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for DeleteBackupResponseStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Deleted => f.write_str("deleted"),
        }
    }
}
impl ::std::str::FromStr for DeleteBackupResponseStatus {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "deleted" => Ok(Self::Deleted),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for DeleteBackupResponseStatus {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for DeleteBackupResponseStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for DeleteBackupResponseStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`DeleteChunksRequest`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "required": [
///    "chunk_ids"
///  ],
///  "properties": {
///    "chunk_ids": {
///      "type": "array",
///      "items": {
///        "type": "integer"
///      },
///      "minItems": 1
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DeleteChunksRequest {
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub chunk_ids: ::std::vec::Vec<i64>,
}
impl ::std::convert::From<&DeleteChunksRequest> for DeleteChunksRequest {
    fn from(value: &DeleteChunksRequest) -> Self {
        value.clone()
    }
}
///`DeleteChunksResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "deleted": {
///      "type": "integer"
///    },
///    "index_id": {
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DeleteChunksResponse {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub deleted: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub index_id: ::std::option::Option<::std::string::String>,
}
impl ::std::convert::From<&DeleteChunksResponse> for DeleteChunksResponse {
    fn from(value: &DeleteChunksResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for DeleteChunksResponse {
    fn default() -> Self {
        Self {
            deleted: Default::default(),
            index_id: Default::default(),
        }
    }
}
///`DeleteDocumentResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "deleted_chunks": {
///      "type": "integer"
///    },
///    "document_id": {
///      "type": "integer"
///    },
///    "index_id": {
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DeleteDocumentResponse {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub deleted_chunks: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub document_id: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub index_id: ::std::option::Option<::std::string::String>,
}
impl ::std::convert::From<&DeleteDocumentResponse> for DeleteDocumentResponse {
    fn from(value: &DeleteDocumentResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for DeleteDocumentResponse {
    fn default() -> Self {
        Self {
            deleted_chunks: Default::default(),
            document_id: Default::default(),
            index_id: Default::default(),
        }
    }
}
///`DeleteTenantResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "deleted": {
///      "type": "boolean",
///      "enum": [
///        true
///      ]
///    },
///    "name": {
///      "type": "string"
///    },
///    "tenant_id": {
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DeleteTenantResponse {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub deleted: ::std::option::Option<bool>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub tenant_id: ::std::option::Option<::std::string::String>,
}
impl ::std::convert::From<&DeleteTenantResponse> for DeleteTenantResponse {
    fn from(value: &DeleteTenantResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for DeleteTenantResponse {
    fn default() -> Self {
        Self {
            deleted: Default::default(),
            name: Default::default(),
            tenant_id: Default::default(),
        }
    }
}
/// A document to add to an index. The text content can be supplied in
/// either `text` or `content` -- `content` is an alias for `text`.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "A document to add to an index. The text content can be supplied in\neither `text` or `content` -- `content` is an alias for `text`.\n",
///  "type": "object",
///  "properties": {
///    "commit_sha": {
///      "description": "Git commit SHA.",
///      "type": "string"
///    },
///    "content": {
///      "description": "Alias for `text`. If both are provided, `text` takes precedence.",
///      "type": "string"
///    },
///    "expires_at": {
///      "description": "Optional RFC3339 timestamp after which this document's\nchunks are hidden from search and eligible for GC. Absent\nmeans never.\n",
///      "type": "string",
///      "format": "date-time"
///    },
///    "file_path": {
///      "description": "File path within the repository.",
///      "type": "string"
///    },
///    "id": {
///      "description": "Your external ID for the document. Set it when you want to replace, read or delete the\ndocument later: it is the only name that all replicas share and that compaction keeps. A\ndocument that you add with a vector and no `id` has no name after compaction, and it can\nthen not be deleted alone.\n",
///      "type": "string"
///    },
///    "metadata": {
///      "description": "Arbitrary metadata attached to the document."
///    },
///    "repo_id": {
///      "description": "Repository ID for RBAC filtering.",
///      "type": "string"
///    },
///    "text": {
///      "description": "Document text content.",
///      "type": "string"
///    },
///    "upsert": {
///      "description": "When true, existing chunks with the same external ID are\ndeleted before this document is queued, making ingest\nidempotent by key. Replaces the semantic\nDeleteByQuery-then-Import pattern for clients that want\nreplace-on-reimport semantics.\n",
///      "type": "boolean"
///    },
///    "vector": {
///      "description": "Optional precomputed embedding. When every document in the\nrequest carries a vector, ingest skips internal embedding\nand inserts the vectors directly.\n",
///      "type": "array",
///      "items": {
///        "type": "number",
///        "format": "float"
///      }
///    },
///    "vector_b64": {
///      "description": "The same embedding as `vector`, base64-encoded little-endian\nfloat32 (numpy `astype('<f4').tobytes()` /\n`binary.LittleEndian`). An alternative to `vector` for bulk\nloads that is cheaper to decode. Set one or the other, never\nboth.\n",
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Document {
    ///Git commit SHA.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub commit_sha: ::std::option::Option<::std::string::String>,
    ///Alias for `text`. If both are provided, `text` takes precedence.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub content: ::std::option::Option<::std::string::String>,
    /// Optional RFC3339 timestamp after which this document's
    /// chunks are hidden from search and eligible for GC. Absent
    /// means never.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub expires_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    ///File path within the repository.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub file_path: ::std::option::Option<::std::string::String>,
    /// Your external ID for the document. Set it when you want to replace, read or delete the
    /// document later: it is the only name that all replicas share and that compaction keeps. A
    /// document that you add with a vector and no `id` has no name after compaction, and it can
    /// then not be deleted alone.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    ///Arbitrary metadata attached to the document.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub metadata: ::std::option::Option<::serde_json::Value>,
    ///Repository ID for RBAC filtering.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub repo_id: ::std::option::Option<::std::string::String>,
    ///Document text content.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub text: ::std::option::Option<::std::string::String>,
    /// When true, existing chunks with the same external ID are
    /// deleted before this document is queued, making ingest
    /// idempotent by key. Replaces the semantic
    /// DeleteByQuery-then-Import pattern for clients that want
    /// replace-on-reimport semantics.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub upsert: ::std::option::Option<bool>,
    /// Optional precomputed embedding. When every document in the
    /// request carries a vector, ingest skips internal embedding
    /// and inserts the vectors directly.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub vector: ::std::vec::Vec<f32>,
    /// The same embedding as `vector`, base64-encoded little-endian
    /// float32 (numpy `astype('<f4').tobytes()` /
    /// `binary.LittleEndian`). An alternative to `vector` for bulk
    /// loads that is cheaper to decode. Set one or the other, never
    /// both.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub vector_b64: ::std::option::Option<::std::string::String>,
}
impl ::std::convert::From<&Document> for Document {
    fn from(value: &Document) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for Document {
    fn default() -> Self {
        Self {
            commit_sha: Default::default(),
            content: Default::default(),
            expires_at: Default::default(),
            file_path: Default::default(),
            id: Default::default(),
            metadata: Default::default(),
            repo_id: Default::default(),
            text: Default::default(),
            upsert: Default::default(),
            vector: Default::default(),
            vector_b64: Default::default(),
        }
    }
}
///`EmbedSpaceAdminResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "counts": {
///      "description": "Count of indexes per state. Always has all seven\nEmbedSpaceState keys present, even at zero, so callers can\ndistinguish \"no indexes in this state\" from \"this state\ndoesn't exist\". sum(counts.values()) == len(indexes).\n",
///      "type": "object",
///      "additionalProperties": {
///        "type": "integer"
///      }
///    },
///    "indexes": {
///      "type": "array",
///      "items": {
///        "$ref": "#/definitions/EmbedSpaceIndexRow"
///      }
///    },
///    "policy": {
///      "description": "Fleet-level mismatch policy resolved from\nGRAPHANN_EMBEDDER_MISMATCH_POLICY. Global only -- per-index\nallow-list overrides are visible on each index's own status\nendpoint, not here.\n",
///      "type": "string",
///      "enum": [
///        "warn",
///        "refuse_search",
///        "refuse_open"
///      ]
///    },
///    "server_dimension": {
///      "type": "integer"
///    },
///    "server_embed_fingerprint": {
///      "type": "string"
///    },
///    "server_model": {
///      "description": "Model name of the process-wide serving embedder.",
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct EmbedSpaceAdminResponse {
    /// Count of indexes per state. Always has all seven
    /// EmbedSpaceState keys present, even at zero, so callers can
    /// distinguish "no indexes in this state" from "this state
    /// doesn't exist". sum(counts.values()) == len(indexes).
    #[serde(
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub counts: ::std::collections::HashMap<::std::string::String, i64>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub indexes: ::std::vec::Vec<EmbedSpaceIndexRow>,
    /// Fleet-level mismatch policy resolved from
    /// GRAPHANN_EMBEDDER_MISMATCH_POLICY. Global only -- per-index
    /// allow-list overrides are visible on each index's own status
    /// endpoint, not here.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub policy: ::std::option::Option<EmbedSpaceAdminResponsePolicy>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub server_dimension: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub server_embed_fingerprint: ::std::option::Option<::std::string::String>,
    ///Model name of the process-wide serving embedder.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub server_model: ::std::option::Option<::std::string::String>,
}
impl ::std::convert::From<&EmbedSpaceAdminResponse> for EmbedSpaceAdminResponse {
    fn from(value: &EmbedSpaceAdminResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for EmbedSpaceAdminResponse {
    fn default() -> Self {
        Self {
            counts: Default::default(),
            indexes: Default::default(),
            policy: Default::default(),
            server_dimension: Default::default(),
            server_embed_fingerprint: Default::default(),
            server_model: Default::default(),
        }
    }
}
/// Fleet-level mismatch policy resolved from
/// GRAPHANN_EMBEDDER_MISMATCH_POLICY. Global only -- per-index
/// allow-list overrides are visible on each index's own status
/// endpoint, not here.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "Fleet-level mismatch policy resolved from\nGRAPHANN_EMBEDDER_MISMATCH_POLICY. Global only -- per-index\nallow-list overrides are visible on each index's own status\nendpoint, not here.\n",
///  "type": "string",
///  "enum": [
///    "warn",
///    "refuse_search",
///    "refuse_open"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum EmbedSpaceAdminResponsePolicy {
    #[serde(rename = "warn")]
    Warn,
    #[serde(rename = "refuse_search")]
    RefuseSearch,
    #[serde(rename = "refuse_open")]
    RefuseOpen,
}
impl ::std::convert::From<&Self> for EmbedSpaceAdminResponsePolicy {
    fn from(value: &EmbedSpaceAdminResponsePolicy) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for EmbedSpaceAdminResponsePolicy {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Warn => f.write_str("warn"),
            Self::RefuseSearch => f.write_str("refuse_search"),
            Self::RefuseOpen => f.write_str("refuse_open"),
        }
    }
}
impl ::std::str::FromStr for EmbedSpaceAdminResponsePolicy {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "warn" => Ok(Self::Warn),
            "refuse_search" => Ok(Self::RefuseSearch),
            "refuse_open" => Ok(Self::RefuseOpen),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for EmbedSpaceAdminResponsePolicy {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for EmbedSpaceAdminResponsePolicy {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for EmbedSpaceAdminResponsePolicy {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`EmbedSpaceIndexRow`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "checked_at": {
///      "description": "When this row's state was last resolved. Absent if never checked.",
///      "type": "string",
///      "format": "date-time"
///    },
///    "detail": {
///      "type": "string"
///    },
///    "embed_fingerprint": {
///      "description": "The index's own stored embedding fingerprint.",
///      "type": "string"
///    },
///    "index_id": {
///      "type": "string"
///    },
///    "loaded": {
///      "description": "Whether this index is currently resident in memory (vs. classified by peeking its on-disk header).",
///      "type": "boolean"
///    },
///    "num_chunks": {
///      "description": "This index's chunk count. 0 is exactly the condition that\nresolves state to \"empty\".\n",
///      "type": "integer"
///    },
///    "state": {
///      "description": "empty means the index holds no vectors (num_chunks == 0), so\nthere is nothing to compare -- not a risk signal. It takes\nprecedence over every other state, including a stamped mismatch\nor an external state.\n",
///      "type": "string",
///      "enum": [
///        "unknown",
///        "verified",
///        "mismatch",
///        "external_unverified",
///        "external_agree",
///        "external_diverged",
///        "empty"
///      ]
///    },
///    "tenant_id": {
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct EmbedSpaceIndexRow {
    ///When this row's state was last resolved. Absent if never checked.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub checked_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub detail: ::std::option::Option<::std::string::String>,
    ///The index's own stored embedding fingerprint.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub embed_fingerprint: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub index_id: ::std::option::Option<::std::string::String>,
    ///Whether this index is currently resident in memory (vs. classified by peeking its on-disk header).
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub loaded: ::std::option::Option<bool>,
    /// This index's chunk count. 0 is exactly the condition that
    /// resolves state to "empty".
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub num_chunks: ::std::option::Option<i64>,
    /// empty means the index holds no vectors (num_chunks == 0), so
    /// there is nothing to compare -- not a risk signal. It takes
    /// precedence over every other state, including a stamped mismatch
    /// or an external state.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub state: ::std::option::Option<EmbedSpaceIndexRowState>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub tenant_id: ::std::option::Option<::std::string::String>,
}
impl ::std::convert::From<&EmbedSpaceIndexRow> for EmbedSpaceIndexRow {
    fn from(value: &EmbedSpaceIndexRow) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for EmbedSpaceIndexRow {
    fn default() -> Self {
        Self {
            checked_at: Default::default(),
            detail: Default::default(),
            embed_fingerprint: Default::default(),
            index_id: Default::default(),
            loaded: Default::default(),
            num_chunks: Default::default(),
            state: Default::default(),
            tenant_id: Default::default(),
        }
    }
}
/// empty means the index holds no vectors (num_chunks == 0), so
/// there is nothing to compare -- not a risk signal. It takes
/// precedence over every other state, including a stamped mismatch
/// or an external state.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "empty means the index holds no vectors (num_chunks == 0), so\nthere is nothing to compare -- not a risk signal. It takes\nprecedence over every other state, including a stamped mismatch\nor an external state.\n",
///  "type": "string",
///  "enum": [
///    "unknown",
///    "verified",
///    "mismatch",
///    "external_unverified",
///    "external_agree",
///    "external_diverged",
///    "empty"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum EmbedSpaceIndexRowState {
    #[serde(rename = "unknown")]
    Unknown,
    #[serde(rename = "verified")]
    Verified,
    #[serde(rename = "mismatch")]
    Mismatch,
    #[serde(rename = "external_unverified")]
    ExternalUnverified,
    #[serde(rename = "external_agree")]
    ExternalAgree,
    #[serde(rename = "external_diverged")]
    ExternalDiverged,
    #[serde(rename = "empty")]
    Empty,
}
impl ::std::convert::From<&Self> for EmbedSpaceIndexRowState {
    fn from(value: &EmbedSpaceIndexRowState) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for EmbedSpaceIndexRowState {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Unknown => f.write_str("unknown"),
            Self::Verified => f.write_str("verified"),
            Self::Mismatch => f.write_str("mismatch"),
            Self::ExternalUnverified => f.write_str("external_unverified"),
            Self::ExternalAgree => f.write_str("external_agree"),
            Self::ExternalDiverged => f.write_str("external_diverged"),
            Self::Empty => f.write_str("empty"),
        }
    }
}
impl ::std::str::FromStr for EmbedSpaceIndexRowState {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "unknown" => Ok(Self::Unknown),
            "verified" => Ok(Self::Verified),
            "mismatch" => Ok(Self::Mismatch),
            "external_unverified" => Ok(Self::ExternalUnverified),
            "external_agree" => Ok(Self::ExternalAgree),
            "external_diverged" => Ok(Self::ExternalDiverged),
            "empty" => Ok(Self::Empty),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for EmbedSpaceIndexRowState {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for EmbedSpaceIndexRowState {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for EmbedSpaceIndexRowState {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ErrorEnvelope`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "required": [
///    "error"
///  ],
///  "properties": {
///    "error": {
///      "$ref": "#/definitions/APIError"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ErrorEnvelope {
    pub error: ApiError,
}
impl ::std::convert::From<&ErrorEnvelope> for ErrorEnvelope {
    fn from(value: &ErrorEnvelope) -> Self {
        value.clone()
    }
}
/// Body that the server POSTs to an index's `chunker_url`, one request per
/// document, with `Content-Type: application/json` and, when
/// `chunker_api_key_env` is set, `Authorization: Bearer <key>`. A document
/// that is empty or only whitespace is not sent.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "Body that the server POSTs to an index's `chunker_url`, one request per\ndocument, with `Content-Type: application/json` and, when\n`chunker_api_key_env` is set, `Authorization: Bearer <key>`. A document\nthat is empty or only whitespace is not sent.\n",
///  "type": "object",
///  "required": [
///    "chunk_overlap",
///    "chunk_size",
///    "text"
///  ],
///  "properties": {
///    "chunk_overlap": {
///      "description": "The index's `chunk_overlap` (hint). 0 when the index sets none.",
///      "type": "integer"
///    },
///    "chunk_size": {
///      "description": "The index's `chunk_size` (hint). 0 when the index sets none.",
///      "type": "integer"
///    },
///    "text": {
///      "description": "The document text.",
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ExternalChunkerRequest {
    ///The index's `chunk_overlap` (hint). 0 when the index sets none.
    pub chunk_overlap: i64,
    ///The index's `chunk_size` (hint). 0 when the index sets none.
    pub chunk_size: i64,
    ///The document text.
    pub text: ::std::string::String,
}
impl ::std::convert::From<&ExternalChunkerRequest> for ExternalChunkerRequest {
    fn from(value: &ExternalChunkerRequest) -> Self {
        value.clone()
    }
}
/// Required answer of a chunker: HTTP `200` with this body, at most 16 MiB.
/// Any other status, a body over the cap, invalid JSON, a redirect to
/// another scheme, no answer within `chunker_timeout_ms`, zero chunks,
/// more than `chunker_max_chunks` chunks, or a chunk whose `text` is empty
/// or whitespace fails the ingest request with `502`. The server stores
/// `text` of each chunk in order.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "Required answer of a chunker: HTTP `200` with this body, at most 16 MiB.\nAny other status, a body over the cap, invalid JSON, a redirect to\nanother scheme, no answer within `chunker_timeout_ms`, zero chunks,\nmore than `chunker_max_chunks` chunks, or a chunk whose `text` is empty\nor whitespace fails the ingest request with `502`. The server stores\n`text` of each chunk in order.\n",
///  "type": "object",
///  "required": [
///    "chunks"
///  ],
///  "properties": {
///    "chunks": {
///      "type": "array",
///      "items": {
///        "type": "object",
///        "required": [
///          "text"
///        ],
///        "properties": {
///          "end": {
///            "description": "Optional end offset in the document. Stored as given, 0 when absent.",
///            "type": "integer"
///          },
///          "start": {
///            "description": "Optional start offset in the document. Stored as given, 0 when absent.",
///            "type": "integer"
///          },
///          "text": {
///            "description": "Chunk text. Must not be empty.",
///            "type": "string"
///          }
///        }
///      }
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ExternalChunkerResponse {
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub chunks: ::std::vec::Vec<ExternalChunkerResponseChunksItem>,
}
impl ::std::convert::From<&ExternalChunkerResponse> for ExternalChunkerResponse {
    fn from(value: &ExternalChunkerResponse) -> Self {
        value.clone()
    }
}
///`ExternalChunkerResponseChunksItem`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "required": [
///    "text"
///  ],
///  "properties": {
///    "end": {
///      "description": "Optional end offset in the document. Stored as given, 0 when absent.",
///      "type": "integer"
///    },
///    "start": {
///      "description": "Optional start offset in the document. Stored as given, 0 when absent.",
///      "type": "integer"
///    },
///    "text": {
///      "description": "Chunk text. Must not be empty.",
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ExternalChunkerResponseChunksItem {
    ///Optional end offset in the document. Stored as given, 0 when absent.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub end: ::std::option::Option<i64>,
    ///Optional start offset in the document. Stored as given, 0 when absent.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub start: ::std::option::Option<i64>,
    ///Chunk text. Must not be empty.
    pub text: ::std::string::String,
}
impl ::std::convert::From<&ExternalChunkerResponseChunksItem>
    for ExternalChunkerResponseChunksItem
{
    fn from(value: &ExternalChunkerResponseChunksItem) -> Self {
        value.clone()
    }
}
///`FlushIndexResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "flushed": {
///      "type": "boolean",
///      "enum": [
///        true
///      ]
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FlushIndexResponse {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub flushed: ::std::option::Option<bool>,
}
impl ::std::convert::From<&FlushIndexResponse> for FlushIndexResponse {
    fn from(value: &FlushIndexResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for FlushIndexResponse {
    fn default() -> Self {
        Self {
            flushed: Default::default(),
        }
    }
}
/// Body of `POST /v1/tenants/{tenantID}/indexes/{indexID}/gc`, written by
/// IncrementalHandlers.RunGC.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "Body of `POST /v1/tenants/{tenantID}/indexes/{indexID}/gc`, written by\nIncrementalHandlers.RunGC.\n",
///  "type": "object",
///  "required": [
///    "deleted_count",
///    "index_id"
///  ],
///  "properties": {
///    "deleted_count": {
///      "description": "Number of expired documents deleted by the sweep.",
///      "type": "integer"
///    },
///    "index_id": {
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GcResponse {
    ///Number of expired documents deleted by the sweep.
    pub deleted_count: i64,
    pub index_id: ::std::string::String,
}
impl ::std::convert::From<&GcResponse> for GcResponse {
    fn from(value: &GcResponse) -> Self {
        value.clone()
    }
}
/// One chunk of a retrieved document. NOT ChunkResponse: this carries
/// `uuid` plus the RBAC/source fields and omits `document_id`, which the
/// enclosing GetDocumentResponse states once.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "One chunk of a retrieved document. NOT ChunkResponse: this carries\n`uuid` plus the RBAC/source fields and omits `document_id`, which the\nenclosing GetDocumentResponse states once.\n",
///  "type": "object",
///  "properties": {
///    "chunk_id": {
///      "description": "For display. The server can give the number to another chunk after a compaction, a delete or a\nrestart, so do not store it and do not use it to delete.\n",
///      "type": "integer"
///    },
///    "chunk_index": {
///      "type": "integer"
///    },
///    "commit_sha": {
///      "type": "string"
///    },
///    "end": {
///      "description": "End byte offset in the original document.",
///      "type": "integer"
///    },
///    "file_path": {
///      "type": "string"
///    },
///    "repo_id": {
///      "type": "string"
///    },
///    "start": {
///      "description": "Start byte offset in the original document.",
///      "type": "integer"
///    },
///    "text": {
///      "type": "string"
///    },
///    "uuid": {
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GetDocumentChunk {
    /// For display. The server can give the number to another chunk after a compaction, a delete or a
    /// restart, so do not store it and do not use it to delete.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunk_id: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunk_index: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub commit_sha: ::std::option::Option<::std::string::String>,
    ///End byte offset in the original document.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub end: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub file_path: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub repo_id: ::std::option::Option<::std::string::String>,
    ///Start byte offset in the original document.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub start: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub text: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub uuid: ::std::option::Option<::std::string::String>,
}
impl ::std::convert::From<&GetDocumentChunk> for GetDocumentChunk {
    fn from(value: &GetDocumentChunk) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for GetDocumentChunk {
    fn default() -> Self {
        Self {
            chunk_id: Default::default(),
            chunk_index: Default::default(),
            commit_sha: Default::default(),
            end: Default::default(),
            file_path: Default::default(),
            repo_id: Default::default(),
            start: Default::default(),
            text: Default::default(),
            uuid: Default::default(),
        }
    }
}
///Every non-deleted chunk of a document, ordered by chunk_index.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "Every non-deleted chunk of a document, ordered by chunk_index.",
///  "type": "object",
///  "properties": {
///    "chunks": {
///      "type": "array",
///      "items": {
///        "$ref": "#/definitions/GetDocumentChunk"
///      }
///    },
///    "document_id": {
///      "type": "integer"
///    },
///    "external_id": {
///      "description": "Taken from the first chunk; every chunk of a document shares it.",
///      "type": "string"
///    },
///    "index_id": {
///      "type": "string"
///    },
///    "total_chunks": {
///      "type": "integer"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GetDocumentResponse {
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub chunks: ::std::vec::Vec<GetDocumentChunk>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub document_id: ::std::option::Option<i64>,
    ///Taken from the first chunk; every chunk of a document shares it.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub external_id: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub index_id: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub total_chunks: ::std::option::Option<i64>,
}
impl ::std::convert::From<&GetDocumentResponse> for GetDocumentResponse {
    fn from(value: &GetDocumentResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for GetDocumentResponse {
    fn default() -> Self {
        Self {
            chunks: Default::default(),
            document_id: Default::default(),
            external_id: Default::default(),
            index_id: Default::default(),
            total_chunks: Default::default(),
        }
    }
}
///`HealthResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "status": {
///      "type": "string",
///      "enum": [
///        "healthy"
///      ]
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct HealthResponse {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<HealthResponseStatus>,
}
impl ::std::convert::From<&HealthResponse> for HealthResponse {
    fn from(value: &HealthResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for HealthResponse {
    fn default() -> Self {
        Self {
            status: Default::default(),
        }
    }
}
///`HealthResponseStatus`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "string",
///  "enum": [
///    "healthy"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum HealthResponseStatus {
    #[serde(rename = "healthy")]
    Healthy,
}
impl ::std::convert::From<&Self> for HealthResponseStatus {
    fn from(value: &HealthResponseStatus) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for HealthResponseStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Healthy => f.write_str("healthy"),
        }
    }
}
impl ::std::str::FromStr for HealthResponseStatus {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "healthy" => Ok(Self::Healthy),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for HealthResponseStatus {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for HealthResponseStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for HealthResponseStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ImportDocumentsRequest`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "required": [
///    "documents"
///  ],
///  "properties": {
///    "documents": {
///      "type": "array",
///      "items": {
///        "$ref": "#/definitions/Document"
///      },
///      "minItems": 1
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ImportDocumentsRequest {
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub documents: ::std::vec::Vec<Document>,
}
impl ::std::convert::From<&ImportDocumentsRequest> for ImportDocumentsRequest {
    fn from(value: &ImportDocumentsRequest) -> Self {
        value.clone()
    }
}
///`ImportDocumentsResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "document_ids": {
///      "description": "Numbers of the import queue, in the order of the request. They are not document IDs of the\nindex, so do not send them to another route. Use `external_ids`.\n",
///      "type": "array",
///      "items": {
///        "type": "integer"
///      }
///    },
///    "external_ids": {
///      "description": "The external ID of each document, in the order of the request. It is the `id` of the\ndocument, or an ID that the server makes. It names the document in\n`DELETE .../documents/by-external-id` and in `GET .../documents`.\n",
///      "type": "array",
///      "items": {
///        "type": "string"
///      }
///    },
///    "imported": {
///      "type": "integer"
///    },
///    "index_id": {
///      "type": "string"
///    },
///    "message": {
///      "type": "string"
///    },
///    "pending_total": {
///      "type": "integer"
///    },
///    "status": {
///      "type": "string",
///      "enum": [
///        "processing"
///      ]
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ImportDocumentsResponse {
    /// Numbers of the import queue, in the order of the request. They are not document IDs of the
    /// index, so do not send them to another route. Use `external_ids`.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub document_ids: ::std::vec::Vec<i64>,
    /// The external ID of each document, in the order of the request. It is the `id` of the
    /// document, or an ID that the server makes. It names the document in
    /// `DELETE .../documents/by-external-id` and in `GET .../documents`.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub external_ids: ::std::vec::Vec<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub imported: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub index_id: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub message: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub pending_total: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<ImportDocumentsResponseStatus>,
}
impl ::std::convert::From<&ImportDocumentsResponse> for ImportDocumentsResponse {
    fn from(value: &ImportDocumentsResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for ImportDocumentsResponse {
    fn default() -> Self {
        Self {
            document_ids: Default::default(),
            external_ids: Default::default(),
            imported: Default::default(),
            index_id: Default::default(),
            message: Default::default(),
            pending_total: Default::default(),
            status: Default::default(),
        }
    }
}
///`ImportDocumentsResponseStatus`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "string",
///  "enum": [
///    "processing"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum ImportDocumentsResponseStatus {
    #[serde(rename = "processing")]
    Processing,
}
impl ::std::convert::From<&Self> for ImportDocumentsResponseStatus {
    fn from(value: &ImportDocumentsResponseStatus) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for ImportDocumentsResponseStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Processing => f.write_str("processing"),
        }
    }
}
impl ::std::str::FromStr for ImportDocumentsResponseStatus {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "processing" => Ok(Self::Processing),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ImportDocumentsResponseStatus {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for ImportDocumentsResponseStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ImportDocumentsResponseStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/// Index metadata as stored by the tenant manager. In the org index lists an index found
/// on disk but not in the tenant's catalog is listed with `id`, `path` and `status` only;
/// its counts, dimension and timestamps are zero.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "Index metadata as stored by the tenant manager. In the org index lists an index found\non disk but not in the tenant's catalog is listed with `id`, `path` and `status` only;\nits counts, dimension and timestamps are zero.\n",
///  "type": "object",
///  "properties": {
///    "approximate": {
///      "description": "True when this index is in approximate-only mode: PQ-mode search\nskips the exact rerank step. See `CreateIndexRequest.approximate`\nfor the full contract. Always false for non-PQ indexes.\n",
///      "type": "boolean"
///    },
///    "chunk_overlap": {
///      "description": "Per-index chunker overlap override, if set via\n`CreateIndexRequest.chunk_overlap`. Absent/zero means the\nserver default (50 bytes) is used. See\n`CreateIndexRequest.chunk_overlap` for how this interacts with\nthe embedding model's token-capped effective chunk size.\n",
///      "type": "integer"
///    },
///    "chunk_size": {
///      "description": "Per-index chunker override, if set via\n`CreateIndexRequest.chunk_size`. Absent/zero means the server\ndefault (512 bytes) is used. This is the REQUESTED size; the\neffective size used at chunking time is also capped by the\nindex's embedding model's token limit (see\n`CreateIndexRequest.chunk_size`) and may be smaller.\n",
///      "type": "integer"
///    },
///    "chunker_api_key_env": {
///      "description": "ENV VAR NAME holding the external chunker key, if set.",
///      "type": "string"
///    },
///    "chunker_max_chunks": {
///      "description": "Largest chunk count per document. Absent means 2000.",
///      "type": "integer"
///    },
///    "chunker_timeout_ms": {
///      "description": "Chunker call timeout in milliseconds. Absent means 10000.",
///      "type": "integer"
///    },
///    "chunker_url": {
///      "description": "Per-index external chunker URL, if set. Absent for an index on the in-process chunker. See `CreateIndexRequest.chunker_url`.",
///      "type": "string"
///    },
///    "cluster": {
///      "$ref": "#/definitions/ClusterIndexCounts"
///    },
///    "compression": {
///      "description": "Currently configured compression mode. Reflects the value set at\ncreation time (or the server default when the request omitted it).\nEmpty string indicates a legacy index that predates this field; it\nwill adopt the server default at the next compaction.\n",
///      "$ref": "#/definitions/Compression"
///    },
///    "created_at": {
///      "type": "string",
///      "format": "date-time"
///    },
///    "created_by": {
///      "description": "User ID of the index's creator, if known.",
///      "type": "string"
///    },
///    "description": {
///      "type": "string"
///    },
///    "dimension": {
///      "type": "integer"
///    },
///    "embedding_api_key_env": {
///      "description": "ENV VAR NAME holding the per-index embedding backend key, if set.",
///      "type": "string"
///    },
///    "embedding_backend": {
///      "description": "Per-index embedding backend override, if configured. Empty\nfor the default (process-wide embedder). See\n`UpdateIndexRequest.embedding_backend`.\n",
///      "type": "string"
///    },
///    "embedding_dimension": {
///      "description": "Expected output dimension for the per-index embedding override, if set.",
///      "type": "integer"
///    },
///    "embedding_endpoint": {
///      "description": "Per-index embedding backend base URL override, if set.",
///      "type": "string"
///    },
///    "embedding_model": {
///      "description": "Per-index embedding model identifier, if `embedding_backend` is set.",
///      "type": "string"
///    },
///    "error": {
///      "type": "string"
///    },
///    "id": {
///      "type": "string"
///    },
///    "last_compacted_at": {
///      "description": "Wall-clock time of the most recent successful compaction. Absent when the index\nwas never compacted (fresh, or compacted before this field existed); callers fall\nback to `created_at` in that case.\n",
///      "type": "string",
///      "format": "date-time"
///    },
///    "metadata": {
///      "description": "Arbitrary operator-set key/value metadata for this index.",
///      "type": "object",
///      "additionalProperties": {
///        "type": "string"
///      }
///    },
///    "name": {
///      "type": "string"
///    },
///    "num_chunks": {
///      "description": "In cluster mode, the cluster total when `cluster.shards_ok` is above zero.",
///      "type": "integer"
///    },
///    "num_docs": {
///      "description": "In cluster mode, the cluster total when `cluster.shards_ok` is above zero.",
///      "type": "integer"
///    },
///    "path": {
///      "description": "On-disk directory the index is stored under.",
///      "type": "string"
///    },
///    "reranker_api_key_env": {
///      "description": "ENV VAR NAME holding the per-index reranker key, if set.",
///      "type": "string"
///    },
///    "reranker_model": {
///      "description": "Per-index reranker model name, if set.",
///      "type": "string"
///    },
///    "reranker_url": {
///      "description": "Per-index reranker URL, if set. Absent for an index on the server-wide reranker. See `CreateIndexRequest.reranker_url`.",
///      "type": "string"
///    },
///    "status": {
///      "type": "string",
///      "enum": [
///        "pending",
///        "building",
///        "ready",
///        "error",
///        "deleted"
///      ]
///    },
///    "tenant_id": {
///      "type": "string"
///    },
///    "updated_at": {
///      "type": "string",
///      "format": "date-time"
///    },
///    "vectors_external": {
///      "description": "True once the index has ingested at least one client-supplied\n(precomputed) vector -- meaning the stored vectors/codes live\nin the CLIENT's embedding space, not the server embedder's.\nOnce set, compacted search paths rank candidates in the\nindex's own code space and never re-embed candidate texts for\nreranking.\n",
///      "type": "boolean"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct IndexInfo {
    /// True when this index is in approximate-only mode: PQ-mode search
    /// skips the exact rerank step. See `CreateIndexRequest.approximate`
    /// for the full contract. Always false for non-PQ indexes.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub approximate: ::std::option::Option<bool>,
    /// Per-index chunker overlap override, if set via
    /// `CreateIndexRequest.chunk_overlap`. Absent/zero means the
    /// server default (50 bytes) is used. See
    /// `CreateIndexRequest.chunk_overlap` for how this interacts with
    /// the embedding model's token-capped effective chunk size.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunk_overlap: ::std::option::Option<i64>,
    /// Per-index chunker override, if set via
    /// `CreateIndexRequest.chunk_size`. Absent/zero means the server
    /// default (512 bytes) is used. This is the REQUESTED size; the
    /// effective size used at chunking time is also capped by the
    /// index's embedding model's token limit (see
    /// `CreateIndexRequest.chunk_size`) and may be smaller.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunk_size: ::std::option::Option<i64>,
    ///ENV VAR NAME holding the external chunker key, if set.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunker_api_key_env: ::std::option::Option<::std::string::String>,
    ///Largest chunk count per document. Absent means 2000.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunker_max_chunks: ::std::option::Option<i64>,
    ///Chunker call timeout in milliseconds. Absent means 10000.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunker_timeout_ms: ::std::option::Option<i64>,
    ///Per-index external chunker URL, if set. Absent for an index on the in-process chunker. See `CreateIndexRequest.chunker_url`.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunker_url: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub cluster: ::std::option::Option<ClusterIndexCounts>,
    /// Currently configured compression mode. Reflects the value set at
    /// creation time (or the server default when the request omitted it).
    /// Empty string indicates a legacy index that predates this field; it
    /// will adopt the server default at the next compaction.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub compression: ::std::option::Option<Compression>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub created_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    ///User ID of the index's creator, if known.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub created_by: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub description: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub dimension: ::std::option::Option<i64>,
    ///ENV VAR NAME holding the per-index embedding backend key, if set.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub embedding_api_key_env: ::std::option::Option<::std::string::String>,
    /// Per-index embedding backend override, if configured. Empty
    /// for the default (process-wide embedder). See
    /// `UpdateIndexRequest.embedding_backend`.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub embedding_backend: ::std::option::Option<::std::string::String>,
    ///Expected output dimension for the per-index embedding override, if set.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub embedding_dimension: ::std::option::Option<i64>,
    ///Per-index embedding backend base URL override, if set.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub embedding_endpoint: ::std::option::Option<::std::string::String>,
    ///Per-index embedding model identifier, if `embedding_backend` is set.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub embedding_model: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    /// Wall-clock time of the most recent successful compaction. Absent when the index
    /// was never compacted (fresh, or compacted before this field existed); callers fall
    /// back to `created_at` in that case.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub last_compacted_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    ///Arbitrary operator-set key/value metadata for this index.
    #[serde(
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub metadata: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    ///In cluster mode, the cluster total when `cluster.shards_ok` is above zero.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub num_chunks: ::std::option::Option<i64>,
    ///In cluster mode, the cluster total when `cluster.shards_ok` is above zero.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub num_docs: ::std::option::Option<i64>,
    ///On-disk directory the index is stored under.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub path: ::std::option::Option<::std::string::String>,
    ///ENV VAR NAME holding the per-index reranker key, if set.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub reranker_api_key_env: ::std::option::Option<::std::string::String>,
    ///Per-index reranker model name, if set.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub reranker_model: ::std::option::Option<::std::string::String>,
    ///Per-index reranker URL, if set. Absent for an index on the server-wide reranker. See `CreateIndexRequest.reranker_url`.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub reranker_url: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<IndexInfoStatus>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub tenant_id: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub updated_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    /// True once the index has ingested at least one client-supplied
    /// (precomputed) vector -- meaning the stored vectors/codes live
    /// in the CLIENT's embedding space, not the server embedder's.
    /// Once set, compacted search paths rank candidates in the
    /// index's own code space and never re-embed candidate texts for
    /// reranking.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub vectors_external: ::std::option::Option<bool>,
}
impl ::std::convert::From<&IndexInfo> for IndexInfo {
    fn from(value: &IndexInfo) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for IndexInfo {
    fn default() -> Self {
        Self {
            approximate: Default::default(),
            chunk_overlap: Default::default(),
            chunk_size: Default::default(),
            chunker_api_key_env: Default::default(),
            chunker_max_chunks: Default::default(),
            chunker_timeout_ms: Default::default(),
            chunker_url: Default::default(),
            cluster: Default::default(),
            compression: Default::default(),
            created_at: Default::default(),
            created_by: Default::default(),
            description: Default::default(),
            dimension: Default::default(),
            embedding_api_key_env: Default::default(),
            embedding_backend: Default::default(),
            embedding_dimension: Default::default(),
            embedding_endpoint: Default::default(),
            embedding_model: Default::default(),
            error: Default::default(),
            id: Default::default(),
            last_compacted_at: Default::default(),
            metadata: Default::default(),
            name: Default::default(),
            num_chunks: Default::default(),
            num_docs: Default::default(),
            path: Default::default(),
            reranker_api_key_env: Default::default(),
            reranker_model: Default::default(),
            reranker_url: Default::default(),
            status: Default::default(),
            tenant_id: Default::default(),
            updated_at: Default::default(),
            vectors_external: Default::default(),
        }
    }
}
///`IndexInfoStatus`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "string",
///  "enum": [
///    "pending",
///    "building",
///    "ready",
///    "error",
///    "deleted"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum IndexInfoStatus {
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "building")]
    Building,
    #[serde(rename = "ready")]
    Ready,
    #[serde(rename = "error")]
    Error,
    #[serde(rename = "deleted")]
    Deleted,
}
impl ::std::convert::From<&Self> for IndexInfoStatus {
    fn from(value: &IndexInfoStatus) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for IndexInfoStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Pending => f.write_str("pending"),
            Self::Building => f.write_str("building"),
            Self::Ready => f.write_str("ready"),
            Self::Error => f.write_str("error"),
            Self::Deleted => f.write_str("deleted"),
        }
    }
}
impl ::std::str::FromStr for IndexInfoStatus {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "pending" => Ok(Self::Pending),
            "building" => Ok(Self::Building),
            "ready" => Ok(Self::Ready),
            "error" => Ok(Self::Error),
            "deleted" => Ok(Self::Deleted),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for IndexInfoStatus {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for IndexInfoStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for IndexInfoStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/// Status of one index, including its embedding-space observability
/// state. The shape is identical whether the index is loaded or cold --
/// a cold answer is peeked from the on-disk header, so a status query
/// never loads an index.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "Status of one index, including its embedding-space observability\nstate. The shape is identical whether the index is loaded or cold --\na cold answer is peeked from the on-disk header, so a status query\nnever loads an index.\n",
///  "type": "object",
///  "properties": {
///    "embed_fingerprint": {
///      "description": "The index's own stored embedding fingerprint.",
///      "type": "string"
///    },
///    "embed_space_checked_at": {
///      "description": "When the state was last resolved. Absent if never checked.",
///      "type": "string",
///      "format": "date-time"
///    },
///    "embed_space_detail": {
///      "description": "Human-readable detail for the state. Empty string when there is none.",
///      "type": "string"
///    },
///    "embed_space_policy": {
///      "description": "Mismatch policy in force for THIS index, i.e. the global policy\nafter any per-index allow-list override.\n",
///      "type": "string",
///      "enum": [
///        "warn",
///        "refuse_search",
///        "refuse_open"
///      ]
///    },
///    "embed_space_state": {
///      "description": "Embedding-space classification of this index. empty means the\nindex holds no vectors (0 chunks), so there is nothing to\ncompare -- not a risk signal. It takes precedence over every\nother state.\n",
///      "type": "string",
///      "enum": [
///        "unknown",
///        "verified",
///        "mismatch",
///        "external_unverified",
///        "external_agree",
///        "external_diverged",
///        "empty"
///      ]
///    },
///    "error": {
///      "type": "string"
///    },
///    "index_id": {
///      "type": "string"
///    },
///    "server_embed_fingerprint": {
///      "description": "Fingerprint of the embedder this server is currently serving with.",
///      "type": "string"
///    },
///    "status": {
///      "type": "string",
///      "enum": [
///        "pending",
///        "building",
///        "ready",
///        "error",
///        "deleted"
///      ]
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct IndexStatusResponse {
    ///The index's own stored embedding fingerprint.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub embed_fingerprint: ::std::option::Option<::std::string::String>,
    ///When the state was last resolved. Absent if never checked.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub embed_space_checked_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    ///Human-readable detail for the state. Empty string when there is none.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub embed_space_detail: ::std::option::Option<::std::string::String>,
    /// Mismatch policy in force for THIS index, i.e. the global policy
    /// after any per-index allow-list override.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub embed_space_policy: ::std::option::Option<IndexStatusResponseEmbedSpacePolicy>,
    /// Embedding-space classification of this index. empty means the
    /// index holds no vectors (0 chunks), so there is nothing to
    /// compare -- not a risk signal. It takes precedence over every
    /// other state.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub embed_space_state: ::std::option::Option<IndexStatusResponseEmbedSpaceState>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub index_id: ::std::option::Option<::std::string::String>,
    ///Fingerprint of the embedder this server is currently serving with.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub server_embed_fingerprint: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<IndexStatusResponseStatus>,
}
impl ::std::convert::From<&IndexStatusResponse> for IndexStatusResponse {
    fn from(value: &IndexStatusResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for IndexStatusResponse {
    fn default() -> Self {
        Self {
            embed_fingerprint: Default::default(),
            embed_space_checked_at: Default::default(),
            embed_space_detail: Default::default(),
            embed_space_policy: Default::default(),
            embed_space_state: Default::default(),
            error: Default::default(),
            index_id: Default::default(),
            server_embed_fingerprint: Default::default(),
            status: Default::default(),
        }
    }
}
/// Mismatch policy in force for THIS index, i.e. the global policy
/// after any per-index allow-list override.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "Mismatch policy in force for THIS index, i.e. the global policy\nafter any per-index allow-list override.\n",
///  "type": "string",
///  "enum": [
///    "warn",
///    "refuse_search",
///    "refuse_open"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum IndexStatusResponseEmbedSpacePolicy {
    #[serde(rename = "warn")]
    Warn,
    #[serde(rename = "refuse_search")]
    RefuseSearch,
    #[serde(rename = "refuse_open")]
    RefuseOpen,
}
impl ::std::convert::From<&Self> for IndexStatusResponseEmbedSpacePolicy {
    fn from(value: &IndexStatusResponseEmbedSpacePolicy) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for IndexStatusResponseEmbedSpacePolicy {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Warn => f.write_str("warn"),
            Self::RefuseSearch => f.write_str("refuse_search"),
            Self::RefuseOpen => f.write_str("refuse_open"),
        }
    }
}
impl ::std::str::FromStr for IndexStatusResponseEmbedSpacePolicy {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "warn" => Ok(Self::Warn),
            "refuse_search" => Ok(Self::RefuseSearch),
            "refuse_open" => Ok(Self::RefuseOpen),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for IndexStatusResponseEmbedSpacePolicy {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for IndexStatusResponseEmbedSpacePolicy {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for IndexStatusResponseEmbedSpacePolicy {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/// Embedding-space classification of this index. empty means the
/// index holds no vectors (0 chunks), so there is nothing to
/// compare -- not a risk signal. It takes precedence over every
/// other state.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "Embedding-space classification of this index. empty means the\nindex holds no vectors (0 chunks), so there is nothing to\ncompare -- not a risk signal. It takes precedence over every\nother state.\n",
///  "type": "string",
///  "enum": [
///    "unknown",
///    "verified",
///    "mismatch",
///    "external_unverified",
///    "external_agree",
///    "external_diverged",
///    "empty"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum IndexStatusResponseEmbedSpaceState {
    #[serde(rename = "unknown")]
    Unknown,
    #[serde(rename = "verified")]
    Verified,
    #[serde(rename = "mismatch")]
    Mismatch,
    #[serde(rename = "external_unverified")]
    ExternalUnverified,
    #[serde(rename = "external_agree")]
    ExternalAgree,
    #[serde(rename = "external_diverged")]
    ExternalDiverged,
    #[serde(rename = "empty")]
    Empty,
}
impl ::std::convert::From<&Self> for IndexStatusResponseEmbedSpaceState {
    fn from(value: &IndexStatusResponseEmbedSpaceState) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for IndexStatusResponseEmbedSpaceState {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Unknown => f.write_str("unknown"),
            Self::Verified => f.write_str("verified"),
            Self::Mismatch => f.write_str("mismatch"),
            Self::ExternalUnverified => f.write_str("external_unverified"),
            Self::ExternalAgree => f.write_str("external_agree"),
            Self::ExternalDiverged => f.write_str("external_diverged"),
            Self::Empty => f.write_str("empty"),
        }
    }
}
impl ::std::str::FromStr for IndexStatusResponseEmbedSpaceState {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "unknown" => Ok(Self::Unknown),
            "verified" => Ok(Self::Verified),
            "mismatch" => Ok(Self::Mismatch),
            "external_unverified" => Ok(Self::ExternalUnverified),
            "external_agree" => Ok(Self::ExternalAgree),
            "external_diverged" => Ok(Self::ExternalDiverged),
            "empty" => Ok(Self::Empty),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for IndexStatusResponseEmbedSpaceState {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for IndexStatusResponseEmbedSpaceState {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for IndexStatusResponseEmbedSpaceState {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`IndexStatusResponseStatus`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "string",
///  "enum": [
///    "pending",
///    "building",
///    "ready",
///    "error",
///    "deleted"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum IndexStatusResponseStatus {
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "building")]
    Building,
    #[serde(rename = "ready")]
    Ready,
    #[serde(rename = "error")]
    Error,
    #[serde(rename = "deleted")]
    Deleted,
}
impl ::std::convert::From<&Self> for IndexStatusResponseStatus {
    fn from(value: &IndexStatusResponseStatus) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for IndexStatusResponseStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Pending => f.write_str("pending"),
            Self::Building => f.write_str("building"),
            Self::Ready => f.write_str("ready"),
            Self::Error => f.write_str("error"),
            Self::Deleted => f.write_str("deleted"),
        }
    }
}
impl ::std::str::FromStr for IndexStatusResponseStatus {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "pending" => Ok(Self::Pending),
            "building" => Ok(Self::Building),
            "ready" => Ok(Self::Ready),
            "error" => Ok(Self::Error),
            "deleted" => Ok(Self::Deleted),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for IndexStatusResponseStatus {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for IndexStatusResponseStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for IndexStatusResponseStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/// Public view of an async job. The internal `Params.APIKey` is
/// never serialized.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "Public view of an async job. The internal `Params.APIKey` is\nnever serialized.\n",
///  "type": "object",
///  "properties": {
///    "completed_at": {
///      "type": "string",
///      "format": "date-time"
///    },
///    "created_at": {
///      "type": "string",
///      "format": "date-time"
///    },
///    "error": {
///      "type": "string"
///    },
///    "index_id": {
///      "type": "string"
///    },
///    "job_id": {
///      "type": "string"
///    },
///    "kind": {
///      "description": "`reembed` is a hot model switch. `compaction`, `backup` and `restore` are records of\nwork the schedulers and handlers run, listed so they show in the job views.\n",
///      "type": "string",
///      "enum": [
///        "reembed",
///        "compaction",
///        "backup",
///        "restore"
///      ]
///    },
///    "progress": {
///      "$ref": "#/definitions/JobProgress"
///    },
///    "started_at": {
///      "type": "string",
///      "format": "date-time"
///    },
///    "status": {
///      "type": "string",
///      "enum": [
///        "queued",
///        "running",
///        "completed",
///        "failed"
///      ]
///    },
///    "tenant_id": {
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Job {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub completed_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub created_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub index_id: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub job_id: ::std::option::Option<::std::string::String>,
    /// `reembed` is a hot model switch. `compaction`, `backup` and `restore` are records of
    /// work the schedulers and handlers run, listed so they show in the job views.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub kind: ::std::option::Option<JobKind>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub progress: ::std::option::Option<JobProgress>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub started_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<JobStatus>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub tenant_id: ::std::option::Option<::std::string::String>,
}
impl ::std::convert::From<&Job> for Job {
    fn from(value: &Job) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for Job {
    fn default() -> Self {
        Self {
            completed_at: Default::default(),
            created_at: Default::default(),
            error: Default::default(),
            index_id: Default::default(),
            job_id: Default::default(),
            kind: Default::default(),
            progress: Default::default(),
            started_at: Default::default(),
            status: Default::default(),
            tenant_id: Default::default(),
        }
    }
}
/// `reembed` is a hot model switch. `compaction`, `backup` and `restore` are records of
/// work the schedulers and handlers run, listed so they show in the job views.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "`reembed` is a hot model switch. `compaction`, `backup` and `restore` are records of\nwork the schedulers and handlers run, listed so they show in the job views.\n",
///  "type": "string",
///  "enum": [
///    "reembed",
///    "compaction",
///    "backup",
///    "restore"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum JobKind {
    #[serde(rename = "reembed")]
    Reembed,
    #[serde(rename = "compaction")]
    Compaction,
    #[serde(rename = "backup")]
    Backup,
    #[serde(rename = "restore")]
    Restore,
}
impl ::std::convert::From<&Self> for JobKind {
    fn from(value: &JobKind) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for JobKind {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Reembed => f.write_str("reembed"),
            Self::Compaction => f.write_str("compaction"),
            Self::Backup => f.write_str("backup"),
            Self::Restore => f.write_str("restore"),
        }
    }
}
impl ::std::str::FromStr for JobKind {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "reembed" => Ok(Self::Reembed),
            "compaction" => Ok(Self::Compaction),
            "backup" => Ok(Self::Backup),
            "restore" => Ok(Self::Restore),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for JobKind {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for JobKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for JobKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`JobListResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "jobs": {
///      "type": "array",
///      "items": {
///        "$ref": "#/definitions/Job"
///      }
///    },
///    "next_cursor": {
///      "description": "Cursor to pass back as `?cursor=` for the next page.",
///      "type": "string"
///    },
///    "total": {
///      "description": "Number of jobs in this page.",
///      "type": "integer"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct JobListResponse {
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub jobs: ::std::vec::Vec<Job>,
    ///Cursor to pass back as `?cursor=` for the next page.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub next_cursor: ::std::option::Option<::std::string::String>,
    ///Number of jobs in this page.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub total: ::std::option::Option<i64>,
}
impl ::std::convert::From<&JobListResponse> for JobListResponse {
    fn from(value: &JobListResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for JobListResponse {
    fn default() -> Self {
        Self {
            jobs: Default::default(),
            next_cursor: Default::default(),
            total: Default::default(),
        }
    }
}
///`JobProgress`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "chunks_done": {
///      "type": "integer"
///    },
///    "chunks_total": {
///      "type": "integer"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct JobProgress {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunks_done: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunks_total: ::std::option::Option<i64>,
}
impl ::std::convert::From<&JobProgress> for JobProgress {
    fn from(value: &JobProgress) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for JobProgress {
    fn default() -> Self {
        Self {
            chunks_done: Default::default(),
            chunks_total: Default::default(),
        }
    }
}
///`JobStatus`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "string",
///  "enum": [
///    "queued",
///    "running",
///    "completed",
///    "failed"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum JobStatus {
    #[serde(rename = "queued")]
    Queued,
    #[serde(rename = "running")]
    Running,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
}
impl ::std::convert::From<&Self> for JobStatus {
    fn from(value: &JobStatus) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for JobStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Queued => f.write_str("queued"),
            Self::Running => f.write_str("running"),
            Self::Completed => f.write_str("completed"),
            Self::Failed => f.write_str("failed"),
        }
    }
}
impl ::std::str::FromStr for JobStatus {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "queued" => Ok(Self::Queued),
            "running" => Ok(Self::Running),
            "completed" => Ok(Self::Completed),
            "failed" => Ok(Self::Failed),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for JobStatus {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for JobStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for JobStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`LicenseAuditEvent`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "detail": {
///      "type": "string"
///    },
///    "state": {
///      "type": "string"
///    },
///    "time": {
///      "type": "string",
///      "format": "date-time"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct LicenseAuditEvent {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub detail: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub state: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub time: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
}
impl ::std::convert::From<&LicenseAuditEvent> for LicenseAuditEvent {
    fn from(value: &LicenseAuditEvent) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for LicenseAuditEvent {
    fn default() -> Self {
        Self {
            detail: Default::default(),
            state: Default::default(),
            time: Default::default(),
        }
    }
}
///`LicenseEntitlements`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "max_cpu": {
///      "type": "integer"
///    },
///    "max_disk_bytes": {
///      "type": "integer",
///      "format": "int64"
///    },
///    "max_memory_bytes": {
///      "type": "integer",
///      "format": "int64"
///    },
///    "max_tenants": {
///      "type": "integer",
///      "format": "int64"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct LicenseEntitlements {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_cpu: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_disk_bytes: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_memory_bytes: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_tenants: ::std::option::Option<i64>,
}
impl ::std::convert::From<&LicenseEntitlements> for LicenseEntitlements {
    fn from(value: &LicenseEntitlements) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for LicenseEntitlements {
    fn default() -> Self {
        Self {
            max_cpu: Default::default(),
            max_disk_bytes: Default::default(),
            max_memory_bytes: Default::default(),
            max_tenants: Default::default(),
        }
    }
}
///Snapshot of this node's current license state.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "Snapshot of this node's current license state.",
///  "type": "object",
///  "properties": {
///    "bound_fingerprint": {
///      "description": "Fingerprint the license is bound to, if activated.",
///      "type": "string"
///    },
///    "current_fingerprint": {
///      "type": "string"
///    },
///    "entitlements": {
///      "$ref": "#/definitions/LicenseEntitlements"
///    },
///    "fingerprint_match": {
///      "type": "boolean"
///    },
///    "grace_deadline": {
///      "description": "Unix timestamp the grace period ends, if in the grace state.",
///      "type": "integer",
///      "format": "int64"
///    },
///    "last_error": {
///      "type": "string"
///    },
///    "license_id": {
///      "type": "string"
///    },
///    "not_after": {
///      "description": "Unix timestamp the license expires, if bound.",
///      "type": "integer",
///      "format": "int64"
///    },
///    "state": {
///      "type": "string",
///      "enum": [
///        "unlicensed",
///        "active",
///        "grace",
///        "expired",
///        "mismatch"
///      ]
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct LicenseStatus {
    ///Fingerprint the license is bound to, if activated.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub bound_fingerprint: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub current_fingerprint: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub entitlements: ::std::option::Option<LicenseEntitlements>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub fingerprint_match: ::std::option::Option<bool>,
    ///Unix timestamp the grace period ends, if in the grace state.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub grace_deadline: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub last_error: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub license_id: ::std::option::Option<::std::string::String>,
    ///Unix timestamp the license expires, if bound.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub not_after: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub state: ::std::option::Option<LicenseStatusState>,
}
impl ::std::convert::From<&LicenseStatus> for LicenseStatus {
    fn from(value: &LicenseStatus) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for LicenseStatus {
    fn default() -> Self {
        Self {
            bound_fingerprint: Default::default(),
            current_fingerprint: Default::default(),
            entitlements: Default::default(),
            fingerprint_match: Default::default(),
            grace_deadline: Default::default(),
            last_error: Default::default(),
            license_id: Default::default(),
            not_after: Default::default(),
            state: Default::default(),
        }
    }
}
///`LicenseStatusState`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "string",
///  "enum": [
///    "unlicensed",
///    "active",
///    "grace",
///    "expired",
///    "mismatch"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum LicenseStatusState {
    #[serde(rename = "unlicensed")]
    Unlicensed,
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "grace")]
    Grace,
    #[serde(rename = "expired")]
    Expired,
    #[serde(rename = "mismatch")]
    Mismatch,
}
impl ::std::convert::From<&Self> for LicenseStatusState {
    fn from(value: &LicenseStatusState) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for LicenseStatusState {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Unlicensed => f.write_str("unlicensed"),
            Self::Active => f.write_str("active"),
            Self::Grace => f.write_str("grace"),
            Self::Expired => f.write_str("expired"),
            Self::Mismatch => f.write_str("mismatch"),
        }
    }
}
impl ::std::str::FromStr for LicenseStatusState {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "unlicensed" => Ok(Self::Unlicensed),
            "active" => Ok(Self::Active),
            "grace" => Ok(Self::Grace),
            "expired" => Ok(Self::Expired),
            "mismatch" => Ok(Self::Mismatch),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for LicenseStatusState {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for LicenseStatusState {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for LicenseStatusState {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ListApiKeysResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "required": [
///    "api_keys"
///  ],
///  "properties": {
///    "api_keys": {
///      "type": "array",
///      "items": {
///        "$ref": "#/definitions/APIKeyListItem"
///      }
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ListApiKeysResponse {
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub api_keys: ::std::vec::Vec<ApiKeyListItem>,
}
impl ::std::convert::From<&ListApiKeysResponse> for ListApiKeysResponse {
    fn from(value: &ListApiKeysResponse) -> Self {
        value.clone()
    }
}
///`ListBackupsResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "backups": {
///      "type": "array",
///      "items": {
///        "$ref": "#/definitions/BackupSummary"
///      }
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ListBackupsResponse {
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub backups: ::std::vec::Vec<BackupSummary>,
}
impl ::std::convert::From<&ListBackupsResponse> for ListBackupsResponse {
    fn from(value: &ListBackupsResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for ListBackupsResponse {
    fn default() -> Self {
        Self {
            backups: Default::default(),
        }
    }
}
///`ListClusterNodesResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "leader": {
///      "type": "string"
///    },
///    "nodes": {
///      "type": "array",
///      "items": {
///        "$ref": "#/definitions/ClusterNodeView"
///      }
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ListClusterNodesResponse {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub leader: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub nodes: ::std::vec::Vec<ClusterNodeView>,
}
impl ::std::convert::From<&ListClusterNodesResponse> for ListClusterNodesResponse {
    fn from(value: &ListClusterNodesResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for ListClusterNodesResponse {
    fn default() -> Self {
        Self {
            leader: Default::default(),
            nodes: Default::default(),
        }
    }
}
///`ListClusterShardsResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "rf": {
///      "description": "Configured replication factor.",
///      "type": "integer"
///    },
///    "shards": {
///      "type": "array",
///      "items": {
///        "$ref": "#/definitions/ClusterShardView"
///      }
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ListClusterShardsResponse {
    ///Configured replication factor.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub rf: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub shards: ::std::vec::Vec<ClusterShardView>,
}
impl ::std::convert::From<&ListClusterShardsResponse> for ListClusterShardsResponse {
    fn from(value: &ListClusterShardsResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for ListClusterShardsResponse {
    fn default() -> Self {
        Self {
            rf: Default::default(),
            shards: Default::default(),
        }
    }
}
///`ListDocumentEntry`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "id": {
///      "description": "The document's external ID.",
///      "type": "string"
///    },
///    "metadata": {
///      "type": "object",
///      "additionalProperties": true
///    },
///    "text": {
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ListDocumentEntry {
    ///The document's external ID.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::serde_json::Map::is_empty")]
    pub metadata: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub text: ::std::option::Option<::std::string::String>,
}
impl ::std::convert::From<&ListDocumentEntry> for ListDocumentEntry {
    fn from(value: &ListDocumentEntry) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for ListDocumentEntry {
    fn default() -> Self {
        Self {
            id: Default::default(),
            metadata: Default::default(),
            text: Default::default(),
        }
    }
}
///`ListDocumentsResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "degraded_shards": {
///      "description": "Identifiers of the shards that did not answer, when present.",
///      "type": "array",
///      "items": {
///        "type": "string"
///      }
///    },
///    "documents": {
///      "type": "array",
///      "items": {
///        "$ref": "#/definitions/ListDocumentEntry"
///      }
///    },
///    "next_cursor": {
///      "description": "Cursor to pass back as `?cursor=` for the next page. Absent on the last page. A\npartial page always carries it.\n",
///      "type": "string"
///    },
///    "partial": {
///      "description": "Whether one or more shards did not answer, so the page can lack their documents.\nSet only for an index with more than one shard, like the three fields below.\n",
///      "type": "boolean"
///    },
///    "shards_ok": {
///      "description": "Shards that answered this page.",
///      "type": "integer"
///    },
///    "shards_total": {
///      "description": "Shards of the index.",
///      "type": "integer"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ListDocumentsResponse {
    ///Identifiers of the shards that did not answer, when present.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub degraded_shards: ::std::vec::Vec<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub documents: ::std::vec::Vec<ListDocumentEntry>,
    /// Cursor to pass back as `?cursor=` for the next page. Absent on the last page. A
    /// partial page always carries it.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub next_cursor: ::std::option::Option<::std::string::String>,
    /// Whether one or more shards did not answer, so the page can lack their documents.
    /// Set only for an index with more than one shard, like the three fields below.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub partial: ::std::option::Option<bool>,
    ///Shards that answered this page.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub shards_ok: ::std::option::Option<i64>,
    ///Shards of the index.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub shards_total: ::std::option::Option<i64>,
}
impl ::std::convert::From<&ListDocumentsResponse> for ListDocumentsResponse {
    fn from(value: &ListDocumentsResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for ListDocumentsResponse {
    fn default() -> Self {
        Self {
            degraded_shards: Default::default(),
            documents: Default::default(),
            next_cursor: Default::default(),
            partial: Default::default(),
            shards_ok: Default::default(),
            shards_total: Default::default(),
        }
    }
}
///`ListIndexesResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "indexes": {
///      "type": "array",
///      "items": {
///        "$ref": "#/definitions/IndexInfo"
///      }
///    },
///    "total": {
///      "type": "integer"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ListIndexesResponse {
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub indexes: ::std::vec::Vec<IndexInfo>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub total: ::std::option::Option<i64>,
}
impl ::std::convert::From<&ListIndexesResponse> for ListIndexesResponse {
    fn from(value: &ListIndexesResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for ListIndexesResponse {
    fn default() -> Self {
        Self {
            indexes: Default::default(),
            total: Default::default(),
        }
    }
}
///How many shards answered a listing. `error.details` of a `503` listing answer.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "How many shards answered a listing. `error.details` of a `503` listing answer.",
///  "type": "object",
///  "required": [
///    "partial",
///    "shards_ok",
///    "shards_total"
///  ],
///  "properties": {
///    "degraded_shards": {
///      "type": "array",
///      "items": {
///        "type": "string"
///      }
///    },
///    "partial": {
///      "type": "boolean"
///    },
///    "shards_ok": {
///      "type": "integer"
///    },
///    "shards_total": {
///      "type": "integer"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ListShardStatus {
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub degraded_shards: ::std::vec::Vec<::std::string::String>,
    pub partial: bool,
    pub shards_ok: i64,
    pub shards_total: i64,
}
impl ::std::convert::From<&ListShardStatus> for ListShardStatus {
    fn from(value: &ListShardStatus) -> Self {
        value.clone()
    }
}
///`ListTenantsResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "tenants": {
///      "type": "array",
///      "items": {
///        "$ref": "#/definitions/TenantListEntry"
///      }
///    },
///    "total": {
///      "type": "integer"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ListTenantsResponse {
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub tenants: ::std::vec::Vec<TenantListEntry>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub total: ::std::option::Option<i64>,
}
impl ::std::convert::From<&ListTenantsResponse> for ListTenantsResponse {
    fn from(value: &ListTenantsResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for ListTenantsResponse {
    fn default() -> Self {
        Self {
            tenants: Default::default(),
            total: Default::default(),
        }
    }
}
/// When `is_live` is true, detailed live index stats are returned.
/// When false, only basic metadata from disk is included.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "When `is_live` is true, detailed live index stats are returned.\nWhen false, only basic metadata from disk is included.\n",
///  "type": "object",
///  "properties": {
///    "base_bytes": {
///      "description": "On-disk size of the compacted base index directory.",
///      "type": "integer",
///      "format": "int64"
///    },
///    "base_chunks": {
///      "description": "Number of chunks in the compacted base graph.",
///      "type": "integer"
///    },
///    "base_deleted_chunks": {
///      "description": "Rebuild advisory (live responses only): number of tombstoned chunks in the compacted base. Always 0 in the not-loaded fallback.",
///      "type": "integer"
///    },
///    "base_deleted_fraction": {
///      "description": "Rebuild advisory: fraction of the compacted base that is tombstoned (base_deleted_chunks / base size). Always 0 in the not-loaded fallback.",
///      "type": "number",
///      "format": "double"
///    },
///    "compression_ratio": {
///      "description": "raw_bytes / index_size_bytes (how many times smaller the index is than the raw float32 vectors). 0 before anything is persisted.",
///      "type": "number",
///      "format": "double"
///    },
///    "deleted_chunks": {
///      "description": "Number of deleted chunks.",
///      "type": "integer"
///    },
///    "delta_bytes": {
///      "description": "On-disk size of the uncompacted delta layer files.",
///      "type": "integer",
///      "format": "int64"
///    },
///    "delta_chunks": {
///      "description": "Number of chunks in the uncompacted delta layer.",
///      "type": "integer"
///    },
///    "dimension": {
///      "description": "Embedding dimension (present in both live and non-live responses).",
///      "type": "integer"
///    },
///    "documents": {
///      "description": "Number of documents.",
///      "type": "integer"
///    },
///    "embedding_sidecar_bytes": {
///      "description": "On-disk size of embedding-derived files kept in the index (quantized codes/models, PCA, hub cache).",
///      "type": "integer",
///      "format": "int64"
///    },
///    "frozen_chunks": {
///      "description": "Chunks rotated out of the active delta and not yet folded into the new base by an in-flight compaction (delta-A). Already counted in total_chunks/live_chunks so those totals don't visibly drop during a compaction window; reported separately so delta_chunks keeps its established meaning (active delta-B only). Always 0 in the not-loaded fallback.",
///      "type": "integer"
///    },
///    "index_id": {
///      "type": "string"
///    },
///    "index_size_bytes": {
///      "description": "Persisted on-disk index size (base_bytes + delta_bytes). 0 in the not-loaded fallback where a disk walk isn't performed.",
///      "type": "integer",
///      "format": "int64"
///    },
///    "is_dirty": {
///      "description": "Whether the delta layer has uncompacted changes.",
///      "type": "boolean"
///    },
///    "is_live": {
///      "description": "Whether the index is currently loaded in memory.",
///      "type": "boolean"
///    },
///    "live_chunks": {
///      "description": "Active chunks (total - deleted).",
///      "type": "integer"
///    },
///    "num_chunks": {
///      "description": "Chunk count: the live chunk count of a loaded index, or the stored count from\nmetadata in the fallback.\n",
///      "type": "integer"
///    },
///    "num_docs": {
///      "description": "Document count: the live document count of a loaded index, or the stored count\nfrom metadata in the fallback.\n",
///      "type": "integer"
///    },
///    "raw_bytes": {
///      "description": "Uncompressed baseline: what the live chunks' embeddings would weigh as full float32 (live_chunks * dimension * 4). Pair with index_size_bytes for the storage-savings ratio.",
///      "type": "integer",
///      "format": "int64"
///    },
///    "rebuild_recommended": {
///      "description": "Rebuild advisory: true when base_deleted_fraction exceeds the ~5% threshold. Advisory only -- the server never auto-compacts on it. Always false in the not-loaded fallback.",
///      "type": "boolean"
///    },
///    "total_chunks": {
///      "description": "Total chunks (base + delta).",
///      "type": "integer"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct LiveStatsResponse {
    ///On-disk size of the compacted base index directory.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub base_bytes: ::std::option::Option<i64>,
    ///Number of chunks in the compacted base graph.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub base_chunks: ::std::option::Option<i64>,
    ///Rebuild advisory (live responses only): number of tombstoned chunks in the compacted base. Always 0 in the not-loaded fallback.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub base_deleted_chunks: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub base_deleted_fraction: ::std::option::Option<f64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub compression_ratio: ::std::option::Option<f64>,
    ///Number of deleted chunks.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub deleted_chunks: ::std::option::Option<i64>,
    ///On-disk size of the uncompacted delta layer files.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub delta_bytes: ::std::option::Option<i64>,
    ///Number of chunks in the uncompacted delta layer.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub delta_chunks: ::std::option::Option<i64>,
    ///Embedding dimension (present in both live and non-live responses).
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub dimension: ::std::option::Option<i64>,
    ///Number of documents.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub documents: ::std::option::Option<i64>,
    ///On-disk size of embedding-derived files kept in the index (quantized codes/models, PCA, hub cache).
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub embedding_sidecar_bytes: ::std::option::Option<i64>,
    ///Chunks rotated out of the active delta and not yet folded into the new base by an in-flight compaction (delta-A). Already counted in total_chunks/live_chunks so those totals don't visibly drop during a compaction window; reported separately so delta_chunks keeps its established meaning (active delta-B only). Always 0 in the not-loaded fallback.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub frozen_chunks: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub index_id: ::std::option::Option<::std::string::String>,
    ///Persisted on-disk index size (base_bytes + delta_bytes). 0 in the not-loaded fallback where a disk walk isn't performed.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub index_size_bytes: ::std::option::Option<i64>,
    ///Whether the delta layer has uncompacted changes.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub is_dirty: ::std::option::Option<bool>,
    ///Whether the index is currently loaded in memory.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub is_live: ::std::option::Option<bool>,
    ///Active chunks (total - deleted).
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub live_chunks: ::std::option::Option<i64>,
    /// Chunk count: the live chunk count of a loaded index, or the stored count from
    /// metadata in the fallback.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub num_chunks: ::std::option::Option<i64>,
    /// Document count: the live document count of a loaded index, or the stored count
    /// from metadata in the fallback.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub num_docs: ::std::option::Option<i64>,
    ///Uncompressed baseline: what the live chunks' embeddings would weigh as full float32 (live_chunks * dimension * 4). Pair with index_size_bytes for the storage-savings ratio.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub raw_bytes: ::std::option::Option<i64>,
    ///Rebuild advisory: true when base_deleted_fraction exceeds the ~5% threshold. Advisory only -- the server never auto-compacts on it. Always false in the not-loaded fallback.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub rebuild_recommended: ::std::option::Option<bool>,
    ///Total chunks (base + delta).
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub total_chunks: ::std::option::Option<i64>,
}
impl ::std::convert::From<&LiveStatsResponse> for LiveStatsResponse {
    fn from(value: &LiveStatsResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for LiveStatsResponse {
    fn default() -> Self {
        Self {
            base_bytes: Default::default(),
            base_chunks: Default::default(),
            base_deleted_chunks: Default::default(),
            base_deleted_fraction: Default::default(),
            compression_ratio: Default::default(),
            deleted_chunks: Default::default(),
            delta_bytes: Default::default(),
            delta_chunks: Default::default(),
            dimension: Default::default(),
            documents: Default::default(),
            embedding_sidecar_bytes: Default::default(),
            frozen_chunks: Default::default(),
            index_id: Default::default(),
            index_size_bytes: Default::default(),
            is_dirty: Default::default(),
            is_live: Default::default(),
            live_chunks: Default::default(),
            num_chunks: Default::default(),
            num_docs: Default::default(),
            raw_bytes: Default::default(),
            rebuild_recommended: Default::default(),
            total_chunks: Default::default(),
        }
    }
}
///`LlmSettings`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "api_key": {
///      "description": "On read this field is masked (`***` + last four characters).\nOn write a masked sentinel preserves the existing key.\n",
///      "type": "string"
///    },
///    "base_url": {
///      "description": "Optional base URL override. SSRF-validated server-side: only\npublic http and https hosts are accepted, whatever the\nembedding-endpoint switches say.\n",
///      "type": "string"
///    },
///    "max_tokens": {
///      "type": "integer"
///    },
///    "model": {
///      "type": "string"
///    },
///    "provider": {
///      "type": "string",
///      "enum": [
///        "openai",
///        "ollama",
///        "anthropic"
///      ]
///    },
///    "temperature": {
///      "type": "number",
///      "format": "double"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone)]
pub struct LlmSettings {
    /// On read this field is masked (`***` + last four characters).
    /// On write a masked sentinel preserves the existing key.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub api_key: ::std::option::Option<::std::string::String>,
    /// Optional base URL override. SSRF-validated server-side: only
    /// public http and https hosts are accepted, whatever the
    /// embedding-endpoint switches say.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub base_url: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_tokens: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub model: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub provider: ::std::option::Option<LlmSettingsProvider>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub temperature: ::std::option::Option<f64>,
}
impl ::std::convert::From<&LlmSettings> for LlmSettings {
    fn from(value: &LlmSettings) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for LlmSettings {
    fn default() -> Self {
        Self {
            api_key: Default::default(),
            base_url: Default::default(),
            max_tokens: Default::default(),
            model: Default::default(),
            provider: Default::default(),
            temperature: Default::default(),
        }
    }
}
/// Partial update body. Only the fields present here are applied;
/// absent fields keep their previous values. Echoing the masked
/// `api_key` value preserves the stored secret.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "Partial update body. Only the fields present here are applied;\nabsent fields keep their previous values. Echoing the masked\n`api_key` value preserves the stored secret.\n",
///  "type": "object",
///  "properties": {
///    "api_key": {
///      "type": "string"
///    },
///    "base_url": {
///      "type": "string"
///    },
///    "max_tokens": {
///      "type": "integer"
///    },
///    "model": {
///      "type": "string"
///    },
///    "provider": {
///      "type": "string",
///      "enum": [
///        "openai",
///        "ollama",
///        "anthropic"
///      ]
///    },
///    "temperature": {
///      "type": "number",
///      "format": "double"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone)]
pub struct LlmSettingsPatch {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub api_key: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub base_url: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_tokens: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub model: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub provider: ::std::option::Option<LlmSettingsPatchProvider>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub temperature: ::std::option::Option<f64>,
}
impl ::std::convert::From<&LlmSettingsPatch> for LlmSettingsPatch {
    fn from(value: &LlmSettingsPatch) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for LlmSettingsPatch {
    fn default() -> Self {
        Self {
            api_key: Default::default(),
            base_url: Default::default(),
            max_tokens: Default::default(),
            model: Default::default(),
            provider: Default::default(),
            temperature: Default::default(),
        }
    }
}
///`LlmSettingsPatchProvider`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "string",
///  "enum": [
///    "openai",
///    "ollama",
///    "anthropic"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum LlmSettingsPatchProvider {
    #[serde(rename = "openai")]
    Openai,
    #[serde(rename = "ollama")]
    Ollama,
    #[serde(rename = "anthropic")]
    Anthropic,
}
impl ::std::convert::From<&Self> for LlmSettingsPatchProvider {
    fn from(value: &LlmSettingsPatchProvider) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for LlmSettingsPatchProvider {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Openai => f.write_str("openai"),
            Self::Ollama => f.write_str("ollama"),
            Self::Anthropic => f.write_str("anthropic"),
        }
    }
}
impl ::std::str::FromStr for LlmSettingsPatchProvider {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "openai" => Ok(Self::Openai),
            "ollama" => Ok(Self::Ollama),
            "anthropic" => Ok(Self::Anthropic),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for LlmSettingsPatchProvider {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for LlmSettingsPatchProvider {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for LlmSettingsPatchProvider {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`LlmSettingsProvider`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "string",
///  "enum": [
///    "openai",
///    "ollama",
///    "anthropic"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum LlmSettingsProvider {
    #[serde(rename = "openai")]
    Openai,
    #[serde(rename = "ollama")]
    Ollama,
    #[serde(rename = "anthropic")]
    Anthropic,
}
impl ::std::convert::From<&Self> for LlmSettingsProvider {
    fn from(value: &LlmSettingsProvider) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for LlmSettingsProvider {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Openai => f.write_str("openai"),
            Self::Ollama => f.write_str("ollama"),
            Self::Anthropic => f.write_str("anthropic"),
        }
    }
}
impl ::std::str::FromStr for LlmSettingsProvider {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "openai" => Ok(Self::Openai),
            "ollama" => Ok(Self::Ollama),
            "anthropic" => Ok(Self::Anthropic),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for LlmSettingsProvider {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for LlmSettingsProvider {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for LlmSettingsProvider {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`MultiSearchRequest`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "required": [
///    "query"
///  ],
///  "properties": {
///    "distance_threshold": {
///      "description": "Maximum cosine distance for results. Lower values mean stricter\nmatching (0 = perfect match, 1 = orthogonal). Values less than or\nequal to zero are treated as the default (0.5).\n",
///      "default": 0.5,
///      "type": "number",
///      "format": "float"
///    },
///    "ef_search": {
///      "description": "Search expansion factor for HNSW traversal. 0 or a negative value means 500; above 2000 is clamped to 2000.",
///      "default": 500,
///      "type": "integer",
///      "maximum": 2000.0
///    },
///    "end_time": {
///      "description": "Unix timestamp -- only return results created before this time.",
///      "type": "integer",
///      "format": "int64"
///    },
///    "include_text": {
///      "description": "Include chunk text content in results.",
///      "default": false,
///      "type": "boolean"
///    },
///    "k": {
///      "description": "Maximum results. 0 (default), a negative value or a value above 10000 means 10000.\n",
///      "default": 0,
///      "type": "integer"
///    },
///    "max_results": {
///      "description": "Deprecated: use `k` instead.",
///      "deprecated": true,
///      "type": "integer"
///    },
///    "query": {
///      "description": "Text query for semantic search.",
///      "type": "string"
///    },
///    "sources": {
///      "description": "Filter by source types (e.g. `[\"github\", \"slack\"]`). Empty\nsearches all discovered sources.\n",
///      "type": "array",
///      "items": {
///        "type": "string"
///      }
///    },
///    "start_time": {
///      "description": "Unix timestamp -- only return results created after this time.",
///      "type": "integer",
///      "format": "int64"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct MultiSearchRequest {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub distance_threshold: ::std::option::Option<f32>,
    ///Search expansion factor for HNSW traversal. 0 or a negative value means 500; above 2000 is clamped to 2000.
    #[serde(default = "defaults::default_u64::<i64, 500>")]
    pub ef_search: i64,
    ///Unix timestamp -- only return results created before this time.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub end_time: ::std::option::Option<i64>,
    ///Include chunk text content in results.
    #[serde(default)]
    pub include_text: bool,
    /// Maximum results. 0 (default), a negative value or a value above 10000 means 10000.
    #[serde(default)]
    pub k: i64,
    ///Deprecated: use `k` instead.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_results: ::std::option::Option<i64>,
    ///Text query for semantic search.
    pub query: ::std::string::String,
    /// Filter by source types (e.g. `["github", "slack"]`). Empty
    /// searches all discovered sources.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub sources: ::std::vec::Vec<::std::string::String>,
    ///Unix timestamp -- only return results created after this time.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub start_time: ::std::option::Option<i64>,
}
impl ::std::convert::From<&MultiSearchRequest> for MultiSearchRequest {
    fn from(value: &MultiSearchRequest) -> Self {
        value.clone()
    }
}
///`MultiSearchResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "org_id": {
///      "type": "string"
///    },
///    "query": {
///      "type": "string"
///    },
///    "results": {
///      "type": "array",
///      "items": {
///        "$ref": "#/definitions/MultiSearchResult"
///      }
///    },
///    "total": {
///      "type": "integer"
///    },
///    "user_id": {
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct MultiSearchResponse {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub org_id: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub query: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub results: ::std::vec::Vec<MultiSearchResult>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub total: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub user_id: ::std::option::Option<::std::string::String>,
}
impl ::std::convert::From<&MultiSearchResponse> for MultiSearchResponse {
    fn from(value: &MultiSearchResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for MultiSearchResponse {
    fn default() -> Self {
        Self {
            org_id: Default::default(),
            query: Default::default(),
            results: Default::default(),
            total: Default::default(),
            user_id: Default::default(),
        }
    }
}
///`MultiSearchResult`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "chunk_id": {
///      "type": "integer"
///    },
///    "created_at": {
///      "description": "Unix timestamp when the content was created.",
///      "type": "integer",
///      "format": "int64"
///    },
///    "distance": {
///      "description": "Cosine distance from query (lower is better).",
///      "type": "number",
///      "format": "float"
///    },
///    "metadata": {
///      "description": "Metadata fields such as `file_path`, `commit_sha`, `title`,\n`url`, `author_name`, `author_email`, `source_id`,\n`source_name`, `connector_id`, `content_id`, `content_type`,\n`thread_id`, `resource_id`, `owner_user_id`.\n",
///      "type": "object",
///      "additionalProperties": true
///    },
///    "repo_id": {
///      "type": "string"
///    },
///    "shared": {
///      "description": "Whether this result is from a shared index.",
///      "type": "boolean"
///    },
///    "source_type": {
///      "type": "string"
///    },
///    "text": {
///      "description": "Chunk text (only when `include_text` is true).",
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct MultiSearchResult {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunk_id: ::std::option::Option<i64>,
    ///Unix timestamp when the content was created.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub created_at: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub distance: ::std::option::Option<f32>,
    /// Metadata fields such as `file_path`, `commit_sha`, `title`,
    /// `url`, `author_name`, `author_email`, `source_id`,
    /// `source_name`, `connector_id`, `content_id`, `content_type`,
    /// `thread_id`, `resource_id`, `owner_user_id`.
    #[serde(default, skip_serializing_if = "::serde_json::Map::is_empty")]
    pub metadata: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub repo_id: ::std::option::Option<::std::string::String>,
    ///Whether this result is from a shared index.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub shared: ::std::option::Option<bool>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub source_type: ::std::option::Option<::std::string::String>,
    ///Chunk text (only when `include_text` is true).
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub text: ::std::option::Option<::std::string::String>,
}
impl ::std::convert::From<&MultiSearchResult> for MultiSearchResult {
    fn from(value: &MultiSearchResult) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for MultiSearchResult {
    fn default() -> Self {
        Self {
            chunk_id: Default::default(),
            created_at: Default::default(),
            distance: Default::default(),
            metadata: Default::default(),
            repo_id: Default::default(),
            shared: Default::default(),
            source_type: Default::default(),
            text: Default::default(),
        }
    }
}
///`OrgIndexListResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "indexes": {
///      "type": "array",
///      "items": {
///        "$ref": "#/definitions/IndexInfo"
///      }
///    },
///    "org_id": {
///      "type": "string"
///    },
///    "total": {
///      "type": "integer"
///    },
///    "user_id": {
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct OrgIndexListResponse {
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub indexes: ::std::vec::Vec<IndexInfo>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub org_id: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub total: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub user_id: ::std::option::Option<::std::string::String>,
}
impl ::std::convert::From<&OrgIndexListResponse> for OrgIndexListResponse {
    fn from(value: &OrgIndexListResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for OrgIndexListResponse {
    fn default() -> Self {
        Self {
            indexes: Default::default(),
            org_id: Default::default(),
            total: Default::default(),
            user_id: Default::default(),
        }
    }
}
///`PendingStatusResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "index_id": {
///      "type": "string"
///    },
///    "pending_count": {
///      "type": "integer"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PendingStatusResponse {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub index_id: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub pending_count: ::std::option::Option<i64>,
}
impl ::std::convert::From<&PendingStatusResponse> for PendingStatusResponse {
    fn from(value: &PendingStatusResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for PendingStatusResponse {
    fn default() -> Self {
        Self {
            index_id: Default::default(),
            pending_count: Default::default(),
        }
    }
}
///`ProcessPendingResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "chunk_ids": {
///      "description": "store.ChunkID values -- strings, as in AddDocumentsResponse.",
///      "type": "array",
///      "items": {
///        "type": "string"
///      }
///    },
///    "chunks_created": {
///      "type": "integer"
///    },
///    "index_id": {
///      "type": "string"
///    },
///    "processed": {
///      "type": "integer"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProcessPendingResponse {
    ///store.ChunkID values -- strings, as in AddDocumentsResponse.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub chunk_ids: ::std::vec::Vec<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunks_created: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub index_id: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub processed: ::std::option::Option<i64>,
}
impl ::std::convert::From<&ProcessPendingResponse> for ProcessPendingResponse {
    fn from(value: &ProcessPendingResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for ProcessPendingResponse {
    fn default() -> Self {
        Self {
            chunk_ids: Default::default(),
            chunks_created: Default::default(),
            index_id: Default::default(),
            processed: Default::default(),
        }
    }
}
///`ReadyResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "reason": {
///      "description": "Reason when not ready.",
///      "type": "string"
///    },
///    "status": {
///      "type": "string",
///      "enum": [
///        "ready",
///        "not ready"
///      ]
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ReadyResponse {
    ///Reason when not ready.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub reason: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<ReadyResponseStatus>,
}
impl ::std::convert::From<&ReadyResponse> for ReadyResponse {
    fn from(value: &ReadyResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for ReadyResponse {
    fn default() -> Self {
        Self {
            reason: Default::default(),
            status: Default::default(),
        }
    }
}
///`ReadyResponseStatus`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "string",
///  "enum": [
///    "ready",
///    "not ready"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum ReadyResponseStatus {
    #[serde(rename = "ready")]
    Ready,
    #[serde(rename = "not ready")]
    NotReady,
}
impl ::std::convert::From<&Self> for ReadyResponseStatus {
    fn from(value: &ReadyResponseStatus) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for ReadyResponseStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Ready => f.write_str("ready"),
            Self::NotReady => f.write_str("not ready"),
        }
    }
}
impl ::std::str::FromStr for ReadyResponseStatus {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "ready" => Ok(Self::Ready),
            "not ready" => Ok(Self::NotReady),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ReadyResponseStatus {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for ReadyResponseStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ReadyResponseStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`RebuildGraphResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "chunks": {
///      "description": "Number of chunks the delta graph was rebuilt from.",
///      "type": "integer"
///    },
///    "rebuilt": {
///      "type": "boolean",
///      "enum": [
///        true
///      ]
///    },
///    "wall_ms": {
///      "description": "Wall-clock rebuild time in milliseconds.",
///      "type": "integer",
///      "format": "int64"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RebuildGraphResponse {
    ///Number of chunks the delta graph was rebuilt from.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunks: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub rebuilt: ::std::option::Option<bool>,
    ///Wall-clock rebuild time in milliseconds.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub wall_ms: ::std::option::Option<i64>,
}
impl ::std::convert::From<&RebuildGraphResponse> for RebuildGraphResponse {
    fn from(value: &RebuildGraphResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for RebuildGraphResponse {
    fn default() -> Self {
        Self {
            chunks: Default::default(),
            rebuilt: Default::default(),
            wall_ms: Default::default(),
        }
    }
}
/// A freshness boost added to the reranked pool before the cut to `k`.
/// The boost `weight * 2^(-age/half_life)` goes on the score that orders
/// the results: `rerank_score` when the reranker ran, `score` otherwise.
/// `weight` is in the units of that score. `age` is the time since the
/// RFC3339 string in the sidecar field, clamped at zero. A row whose field
/// is missing or not RFC3339 keeps its score. With `rerank`, the rerank
/// pool stays the one `candidate_k` and `k` give without `recency`. The
/// boost reorders the top `3*k` rows and never adds a row from outside
/// that pool. The response sets `recency_applied`. A request with
/// `recency` skips the result cache and returns 400 on a sharded index, in
/// related mode and in `search/batch`.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "A freshness boost added to the reranked pool before the cut to `k`.\nThe boost `weight * 2^(-age/half_life)` goes on the score that orders\nthe results: `rerank_score` when the reranker ran, `score` otherwise.\n`weight` is in the units of that score. `age` is the time since the\nRFC3339 string in the sidecar field, clamped at zero. A row whose field\nis missing or not RFC3339 keeps its score. With `rerank`, the rerank\npool stays the one `candidate_k` and `k` give without `recency`. The\nboost reorders the top `3*k` rows and never adds a row from outside\nthat pool. The response sets `recency_applied`. A request with\n`recency` skips the result cache and returns 400 on a sharded index, in\nrelated mode and in `search/batch`.\n",
///  "type": "object",
///  "required": [
///    "field",
///    "half_life",
///    "weight"
///  ],
///  "properties": {
///    "field": {
///      "description": "Sidecar metadata key that holds an RFC3339 timestamp.",
///      "type": "string"
///    },
///    "half_life": {
///      "description": "A Go duration such as `24h`. It must be positive.",
///      "type": "string",
///      "example": "24h"
///    },
///    "weight": {
///      "description": "The boost for a row of age zero, in score units. It must be positive and finite.",
///      "type": "number",
///      "format": "double"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RecencyBoost {
    ///Sidecar metadata key that holds an RFC3339 timestamp.
    pub field: ::std::string::String,
    ///A Go duration such as `24h`. It must be positive.
    pub half_life: ::std::string::String,
    pub weight: f64,
}
impl ::std::convert::From<&RecencyBoost> for RecencyBoost {
    fn from(value: &RecencyBoost) -> Self {
        value.clone()
    }
}
///`RelatedHop`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "id": {
///      "description": "External ID of the document this hop reached.",
///      "type": "string"
///    },
///    "score": {
///      "description": "Similarity of the hop, as a related search scores it.",
///      "type": "number",
///      "format": "float"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RelatedHop {
    ///External ID of the document this hop reached.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub score: ::std::option::Option<f32>,
}
impl ::std::convert::From<&RelatedHop> for RelatedHop {
    fn from(value: &RelatedHop) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for RelatedHop {
    fn default() -> Self {
        Self {
            id: Default::default(),
            score: Default::default(),
        }
    }
}
///`RestoreBackupRequest`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "required": [
///    "dest_index"
///  ],
///  "properties": {
///    "apply_later_deletes": {
///      "description": "Also remove from the restored index the document IDs that the source index no longer holds.\nThe server cannot do this when the source index is gone, was created after the backup, or\nwhen it runs with --raft. The restore still succeeds and `later_deletes` is `not_applied`.\n",
///      "type": "boolean"
///    },
///    "dest_index": {
///      "description": "Must be a new, unused index id -- restore creates it and refuses to overwrite an existing index (index ids are global across tenants).",
///      "type": "string"
///    },
///    "name": {
///      "description": "Display name for the restored index. Defaults to \"<source name> (restored)\" when omitted.",
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RestoreBackupRequest {
    /// Also remove from the restored index the document IDs that the source index no longer holds.
    /// The server cannot do this when the source index is gone, was created after the backup, or
    /// when it runs with --raft. The restore still succeeds and `later_deletes` is `not_applied`.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub apply_later_deletes: ::std::option::Option<bool>,
    ///Must be a new, unused index id -- restore creates it and refuses to overwrite an existing index (index ids are global across tenants).
    pub dest_index: ::std::string::String,
    ///Display name for the restored index. Defaults to "<source name> (restored)" when omitted.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
}
impl ::std::convert::From<&RestoreBackupRequest> for RestoreBackupRequest {
    fn from(value: &RestoreBackupRequest) -> Self {
        value.clone()
    }
}
///`RestoreBackupResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "deleted_ids": {
///      "description": "Number of document IDs removed by apply_later_deletes.",
///      "type": "integer"
///    },
///    "index_id": {
///      "type": "string"
///    },
///    "later_deletes": {
///      "type": "string",
///      "enum": [
///        "applied",
///        "not_applied"
///      ]
///    },
///    "status": {
///      "type": "string",
///      "enum": [
///        "restored"
///      ]
///    },
///    "warning": {
///      "description": "Always set. States what the restored index can hold that was deleted or changed after the backup.",
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RestoreBackupResponse {
    ///Number of document IDs removed by apply_later_deletes.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub deleted_ids: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub index_id: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub later_deletes: ::std::option::Option<RestoreBackupResponseLaterDeletes>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<RestoreBackupResponseStatus>,
    ///Always set. States what the restored index can hold that was deleted or changed after the backup.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub warning: ::std::option::Option<::std::string::String>,
}
impl ::std::convert::From<&RestoreBackupResponse> for RestoreBackupResponse {
    fn from(value: &RestoreBackupResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for RestoreBackupResponse {
    fn default() -> Self {
        Self {
            deleted_ids: Default::default(),
            index_id: Default::default(),
            later_deletes: Default::default(),
            status: Default::default(),
            warning: Default::default(),
        }
    }
}
///`RestoreBackupResponseLaterDeletes`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "string",
///  "enum": [
///    "applied",
///    "not_applied"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum RestoreBackupResponseLaterDeletes {
    #[serde(rename = "applied")]
    Applied,
    #[serde(rename = "not_applied")]
    NotApplied,
}
impl ::std::convert::From<&Self> for RestoreBackupResponseLaterDeletes {
    fn from(value: &RestoreBackupResponseLaterDeletes) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for RestoreBackupResponseLaterDeletes {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Applied => f.write_str("applied"),
            Self::NotApplied => f.write_str("not_applied"),
        }
    }
}
impl ::std::str::FromStr for RestoreBackupResponseLaterDeletes {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "applied" => Ok(Self::Applied),
            "not_applied" => Ok(Self::NotApplied),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for RestoreBackupResponseLaterDeletes {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for RestoreBackupResponseLaterDeletes {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for RestoreBackupResponseLaterDeletes {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`RestoreBackupResponseStatus`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "string",
///  "enum": [
///    "restored"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum RestoreBackupResponseStatus {
    #[serde(rename = "restored")]
    Restored,
}
impl ::std::convert::From<&Self> for RestoreBackupResponseStatus {
    fn from(value: &RestoreBackupResponseStatus) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for RestoreBackupResponseStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Restored => f.write_str("restored"),
        }
    }
}
impl ::std::str::FromStr for RestoreBackupResponseStatus {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "restored" => Ok(Self::Restored),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for RestoreBackupResponseStatus {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for RestoreBackupResponseStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for RestoreBackupResponseStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`SearchFilter`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "equals": {
///      "description": "Generic field-equality filter over ChunkMetadata fields. Every\nentry must match for a chunk to pass (AND semantics). An empty\nor absent map matches all chunks. An unknown key excludes all\nchunks (defensive default).\n\nSupported keys: author, author_email, title, url, content_type,\ncontent_id, thread_id, source_type, source_id, source_name,\nconnector_id, repo_id, file_path, commit_sha, owner_user_id,\nresource_id, external_id, shared (\"true\"/\"false\"),\ndocument_id (decimal string).\n",
///      "type": "object",
///      "additionalProperties": {
///        "type": "string"
///      },
///      "example": {
///        "author": "alice",
///        "content_type": "email"
///      }
///    },
///    "exclude_external_ids": {
///      "description": "Removes chunks whose external ID is in this list. Use case:\nstrip well-known synthetic docs (e.g. \"__seed__\") from\nresults.\n",
///      "type": "array",
///      "items": {
///        "type": "string"
///      }
///    },
///    "metadata_filter": {
///      "description": "Requires each key to match the chunk's sidecar metadata.\nKeys absent from the chunk's sidecar fail the filter, except\nunder `$exists: false` and `$nin`. Empty/absent map disables\nthis filter. All keys, and all operators of one key, AND.\n\nA value is an exact match unless it is an object whose keys\nall start with `$`. That object is an operator object with\nthe operators `$eq`, `$ne`, `$gt`, `$gte`, `$lt`, `$lte`,\n`$in`, `$nin` and `$exists`. Example:\n`{\"at\": {\"$gte\": \"2026-11-03T00:00:00Z\"}, \"severity\": {\"$in\": [3, 4]}}`.\n\nComparison is type strict, with no coercion between numbers\nand strings. A number operand matches numbers only. A string\noperand that parses as RFC3339 matches stored strings that\nparse as RFC3339, as instants, so offsets and fractions\ncompare correctly. Any other string operand compares bytes\nagainst stored strings. `$in` and `$nin` take up to 64\nscalars and match scalar stored values only. `$ne` needs the\nkey to be present. `$eq` and `$ne` accept any JSON value.\n\nAn invalid operator returns 400: an unknown `$` name, an\nobject that mixes `$` keys with other keys, a bool, null,\nlist or object operand to an ordered operator, a non-list\n`$in`, a list over 64 entries, or a non-bool `$exists`. A\nliteral object value whose keys all start with `$` cannot be\nmatched exactly. Requests without operator objects behave as\nbefore. On a sharded index an operator filter needs every data\nnode at filter revision 2. The coordinator discards the rows\nof a node without it.\n",
///      "type": "object",
///      "additionalProperties": true
///    },
///    "omit_metadata": {
///      "description": "Drops the `metadata` field from every result: the document's\nsidecar metadata and the chunk fields. Off by default, so an\nexisting client sees exactly what it saw before. Ids, scores,\norder and count equal those of the same request without it;\n`expires_at` expiry, `metadata_filter` and `exclude_external_ids`\nstill decide which rows are returned. Worth setting for a caller\nthat reads only `id` and `score`: a base row then reads no\nmetadata block, unless the block table shows an expiring entry\nin reach or the request carries a `metadata_filter`. Refused\nwith 400 when combined with `group_by` (`chunk_count` is\nreported in the metadata) or `recency` (it reads a sidecar\nfield). On a sharded index the shards build full rows and the\ncoordinator drops the metadata.\n",
///      "default": false,
///      "type": "boolean"
///    },
///    "omit_text": {
///      "description": "Drops the chunk text from every result. Off by default, so\nan existing client sees exactly what it saw before. Worth\nsetting for a caller that already holds the text -- a RAG\npipeline reading from its own store, or a reranking stage\nkeyed on ids. At k=10, text is 75% of the response body;\nskipping it also skips the per-result zstd decompression of\nthe chunk text store, not just the bytes on the wire.\n",
///      "default": false,
///      "type": "boolean"
///    },
///    "repo_ids": {
///      "description": "Filter results to only include chunks from these repository IDs.\nIf empty, no filtering is applied.\n",
///      "type": "array",
///      "items": {
///        "type": "string"
///      }
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SearchFilter {
    /// Generic field-equality filter over ChunkMetadata fields. Every
    /// entry must match for a chunk to pass (AND semantics). An empty
    /// or absent map matches all chunks. An unknown key excludes all
    /// chunks (defensive default).
    ///
    /// Supported keys: author, author_email, title, url, content_type,
    /// content_id, thread_id, source_type, source_id, source_name,
    /// connector_id, repo_id, file_path, commit_sha, owner_user_id,
    /// resource_id, external_id, shared ("true"/"false"),
    /// document_id (decimal string).
    #[serde(
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub equals: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    /// Removes chunks whose external ID is in this list. Use case:
    /// strip well-known synthetic docs (e.g. "__seed__") from
    /// results.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub exclude_external_ids: ::std::vec::Vec<::std::string::String>,
    /// Requires each key to match the chunk's sidecar metadata.
    /// Keys absent from the chunk's sidecar fail the filter, except
    /// under `$exists: false` and `$nin`. Empty/absent map disables
    /// this filter. All keys, and all operators of one key, AND.
    ///
    /// A value is an exact match unless it is an object whose keys
    /// all start with `$`. That object is an operator object with
    /// the operators `$eq`, `$ne`, `$gt`, `$gte`, `$lt`, `$lte`,
    /// `$in`, `$nin` and `$exists`. Example:
    /// `{"at": {"$gte": "2026-11-03T00:00:00Z"}, "severity": {"$in": [3, 4]}}`.
    ///
    /// Comparison is type strict, with no coercion between numbers
    /// and strings. A number operand matches numbers only. A string
    /// operand that parses as RFC3339 matches stored strings that
    /// parse as RFC3339, as instants, so offsets and fractions
    /// compare correctly. Any other string operand compares bytes
    /// against stored strings. `$in` and `$nin` take up to 64
    /// scalars and match scalar stored values only. `$ne` needs the
    /// key to be present. `$eq` and `$ne` accept any JSON value.
    ///
    /// An invalid operator returns 400: an unknown `$` name, an
    /// object that mixes `$` keys with other keys, a bool, null,
    /// list or object operand to an ordered operator, a non-list
    /// `$in`, a list over 64 entries, or a non-bool `$exists`. A
    /// literal object value whose keys all start with `$` cannot be
    /// matched exactly. Requests without operator objects behave as
    /// before. On a sharded index an operator filter needs every data
    /// node at filter revision 2. The coordinator discards the rows
    /// of a node without it.
    #[serde(default, skip_serializing_if = "::serde_json::Map::is_empty")]
    pub metadata_filter: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    /// Drops the `metadata` field from every result: the document's
    /// sidecar metadata and the chunk fields. Off by default, so an
    /// existing client sees exactly what it saw before. Ids, scores,
    /// order and count equal those of the same request without it;
    /// `expires_at` expiry, `metadata_filter` and `exclude_external_ids`
    /// still decide which rows are returned. Worth setting for a caller
    /// that reads only `id` and `score`: a base row then reads no
    /// metadata block, unless the block table shows an expiring entry
    /// in reach or the request carries a `metadata_filter`. Refused
    /// with 400 when combined with `group_by` (`chunk_count` is
    /// reported in the metadata) or `recency` (it reads a sidecar
    /// field). On a sharded index the shards build full rows and the
    /// coordinator drops the metadata.
    #[serde(default)]
    pub omit_metadata: bool,
    /// Drops the chunk text from every result. Off by default, so
    /// an existing client sees exactly what it saw before. Worth
    /// setting for a caller that already holds the text -- a RAG
    /// pipeline reading from its own store, or a reranking stage
    /// keyed on ids. At k=10, text is 75% of the response body;
    /// skipping it also skips the per-result zstd decompression of
    /// the chunk text store, not just the bytes on the wire.
    #[serde(default)]
    pub omit_text: bool,
    /// Filter results to only include chunks from these repository IDs.
    /// If empty, no filtering is applied.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub repo_ids: ::std::vec::Vec<::std::string::String>,
}
impl ::std::convert::From<&SearchFilter> for SearchFilter {
    fn from(value: &SearchFilter) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for SearchFilter {
    fn default() -> Self {
        Self {
            equals: Default::default(),
            exclude_external_ids: Default::default(),
            metadata_filter: Default::default(),
            omit_metadata: Default::default(),
            omit_text: Default::default(),
            repo_ids: Default::default(),
        }
    }
}
///`SearchRequest`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "candidate_k": {
///      "description": "Size of the first-stage candidate pool fed to the reranker. Effective\nonly when `rerank=true`. Defaults to `max(4*k, 50)`. Server clamps to\n`[k, 1000]`.\n",
///      "type": "integer",
///      "maximum": 1000.0
///    },
///    "context_budget": {
///      "$ref": "#/definitions/ContextBudget"
///    },
///    "diversity": {
///      "description": "Weight of the diverse frontier pick of a walk. Each hop expands\nthe documents with the best path score minus `diversity` times\ntheir largest similarity to the documents it already picked, so\na near-duplicate or a same-template sibling of a picked document\nloses to a distinct one. 0 expands the `fanout` best paths. Needs\n`hops` of 2 or 3.\n",
///      "default": 0,
///      "type": "number",
///      "format": "float",
///      "maximum": 1.0,
///      "minimum": 0.0
///    },
///    "ef_search": {
///      "description": "Per-query HNSW search breadth (candidate list size). 0 (the\ndefault) uses the server default. Clamped to a maximum of\n2000.\n",
///      "type": "integer",
///      "maximum": 2000.0,
///      "minimum": 0.0
///    },
///    "fanout": {
///      "description": "Documents each hop of a walk expands, and the length of each hop's\nlist. Needs `hops` of 2 or 3.\n",
///      "type": "integer",
///      "maximum": 50.0,
///      "minimum": 1.0
///    },
///    "filter": {
///      "$ref": "#/definitions/SearchFilter"
///    },
///    "group_by": {
///      "description": "Collapses results so no more than `max_per_doc` chunks from\nthe same source document appear in the response -- a\ndocument chunked into many pieces can otherwise flood top-k\nwith near-duplicate chunks and crowd out other relevant\ndocuments. Grouped by each result's own `id` (the document's\nclient-provided external ID, shared by every chunk of one\ndocument on every ingest path), not by the internal\n`document_id` in `metadata`. Only `\"document\"` is supported.\nUnset (the default) is dense-only, byte-identical to the\npre-`group_by` behavior. Requires `max_per_doc` to also be\nset. Not currently supported on a sharded index -- returns\n400. With `rerank`, `candidate_k` bounds the rerank pool\non an index with one chunk per document.\n",
///      "type": "string",
///      "enum": [
///        "document"
///      ]
///    },
///    "hops": {
///      "description": "Length of a related walk; needs `related_to`. 1 (the default) is\nthe direct related search. With 2 or 3 the server expands the\n`fanout` best documents of each hop, ranks each hop by codes only,\nand scores a path as the product of its hop scores, each clamped\nto [0, 1]. Results are the documents reached at hop 2 or later,\nranked by their best path, with `path`, `support` and\n`direct_score` set, and the response sets `exhaustive`. A walk of\n2 hops runs 1 + `fanout` related searches; one of 3 runs\n1 + 2 * `fanout`. On an index too small for the walk to reach `k`\ndocuments, the result is filled with the source's direct related\ndocuments, each with a one-hop `path`.\n",
///      "type": "integer",
///      "maximum": 3.0,
///      "minimum": 1.0
///    },
///    "hybrid": {
///      "description": "Fuses the dense (semantic) results with a BM25 lexical\nranking via Reciprocal Rank Fusion (RRF), so rare-token /\nkeyword matches surface alongside semantic ones. Applies to\ntext `query` searches only -- ignored for vector-only\nrequests. Default false = dense-only. Safe to flip: falls\nback to dense-only results if the lexical index can't be\nbuilt.\n",
///      "default": false,
///      "type": "boolean"
///    },
///    "k": {
///      "description": "Maximum number of results to return. 0 or a negative value means 10; above 10000 returns 400.",
///      "default": 10,
///      "type": "integer",
///      "maximum": 10000.0
///    },
///    "max_per_doc": {
///      "description": "Maximum chunks from the same document allowed in the\nresults. Required (>= 1) when `group_by` is set; an error if\n`group_by` is set and this is unset or less than 1. Ignored\n(no effect, no validation) when `group_by` is unset.\n",
///      "type": "integer",
///      "minimum": 1.0
///    },
///    "min_score": {
///      "description": "Drop results whose `min_score_on` score is below this value, and\nadd `answerable` and `min_score_applied` to the response. Absent\nleaves the response unchanged. The threshold runs on the final\nlist, after rerank and `group_by`, so it never changes which\ncandidates the reranker sees. Needs `min_score_on`. Refused with\n`related_to`. Applies to `/search` and `/search/batch` only; gRPC\nand org search ignore it.\n\nScores are comparable within one embedding model, one index and\none reranker. A cosine threshold tuned on one index does not carry\nto another, and a threshold stays in force after an embedding or\nreranker change, so retune it then.\n",
///      "type": "number",
///      "format": "float"
///    },
///    "min_score_on": {
///      "description": "The score `min_score` compares. Required with `min_score`, with\nno default. `rerank_score` needs `rerank: true`; if the reranker\ndid not run (none configured, a failed call, or a vector-only\nquery) the results come back unfiltered and `min_score_applied`\nis false. `score` is refused with `hybrid: true`, because the\nhybrid order is RRF and not the order of `score`.\n",
///      "type": "string",
///      "enum": [
///        "score",
///        "rerank_score"
///      ]
///    },
///    "novel_only": {
///      "description": "Drop walk results that the source's own related list of its 50\nnearest documents already holds, so only documents reached through\nother documents remain. On an index too small to hold `k` documents\npast that list, the list is shortened so that `k` can remain. Needs\n`hops` of 2 or 3.\n",
///      "type": "boolean"
///    },
///    "query": {
///      "description": "Text query for semantic search.",
///      "type": "string"
///    },
///    "recency": {
///      "$ref": "#/definitions/RecencyBoost"
///    },
///    "related_to": {
///      "description": "The external ID of a stored document. When set, the request is a\nrelated search from that document instead of a query: the server\nsums the vectors it holds for the document's live chunks (stored\nvectors for recent writes, decoded codes for compacted rows),\nnormalises the sum and searches from it. Results hold one entry\nper document and never the source itself, whatever its number of\nchunks. No text is embedded. Must not be combined with `query`,\n`vector`, `hybrid`, `rerank` or `group_by` (400); `k` is at most\n100. `filter` and `ef_search` apply as usual, and `filter` applies\nto every hop of a walk. Unknown or deleted document: 404. Not\nsupported on a sharded index (400). Empty (the default) leaves the\nsearch unchanged. The result cache does not apply.\n",
///      "type": "string"
///    },
///    "rerank": {
///      "description": "When true, rescore the top-`candidate_k` HNSW candidates with the\nserver-configured cross-encoder reranker and return the top-`rerank_k`\n(or top-`k` if `rerank_k` is unset) by reranker score. Silently no-op\nwhen the server has no reranker configured (none of `--reranker-url`, `--reranker-builtin` or\n`--reranker-onnx-model` set),\nso flipping this on a non-rerank-aware deployment is safe.\n\nReranking only applies to the text-`query` path. Vector-only\nrequests ignore this flag (no text query to feed the cross-encoder).\n",
///      "default": false,
///      "type": "boolean"
///    },
///    "rerank_k": {
///      "description": "Number of results to return AFTER reranking. Effective only when\n`rerank=true`. Defaults to `k`.\n",
///      "type": "integer"
///    },
///    "vector": {
///      "description": "Raw embedding vector for nearest-neighbor search. Mutually\nexclusive with `vector_b64` -- set one or the other, never\nboth.\n",
///      "type": "array",
///      "items": {
///        "type": "number",
///        "format": "float"
///      }
///    },
///    "vector_b64": {
///      "description": "The query vector as base64-encoded little-endian float32,\nthe same encoding accepted on ingest -- an alternative to\n`vector` that is cheaper to decode (query JSON decoding\nmeasured at 17.5% of server CPU under load). Mutually\nexclusive with `vector` -- set one or the other, never both.\n",
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SearchRequest {
    /// Size of the first-stage candidate pool fed to the reranker. Effective
    /// only when `rerank=true`. Defaults to `max(4*k, 50)`. Server clamps to
    /// `[k, 1000]`.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub candidate_k: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub context_budget: ::std::option::Option<ContextBudget>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub diversity: ::std::option::Option<f32>,
    /// Per-query HNSW search breadth (candidate list size). 0 (the
    /// default) uses the server default. Clamped to a maximum of
    /// 2000.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub ef_search: ::std::option::Option<i64>,
    /// Documents each hop of a walk expands, and the length of each hop's
    /// list. Needs `hops` of 2 or 3.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub fanout: ::std::option::Option<::std::num::NonZeroU64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub filter: ::std::option::Option<SearchFilter>,
    /// Collapses results so no more than `max_per_doc` chunks from
    /// the same source document appear in the response -- a
    /// document chunked into many pieces can otherwise flood top-k
    /// with near-duplicate chunks and crowd out other relevant
    /// documents. Grouped by each result's own `id` (the document's
    /// client-provided external ID, shared by every chunk of one
    /// document on every ingest path), not by the internal
    /// `document_id` in `metadata`. Only `"document"` is supported.
    /// Unset (the default) is dense-only, byte-identical to the
    /// pre-`group_by` behavior. Requires `max_per_doc` to also be
    /// set. Not currently supported on a sharded index -- returns
    /// 400. With `rerank`, `candidate_k` bounds the rerank pool
    /// on an index with one chunk per document.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub group_by: ::std::option::Option<SearchRequestGroupBy>,
    /// Length of a related walk; needs `related_to`. 1 (the default) is
    /// the direct related search. With 2 or 3 the server expands the
    /// `fanout` best documents of each hop, ranks each hop by codes only,
    /// and scores a path as the product of its hop scores, each clamped
    /// to [0, 1]. Results are the documents reached at hop 2 or later,
    /// ranked by their best path, with `path`, `support` and
    /// `direct_score` set, and the response sets `exhaustive`. A walk of
    /// 2 hops runs 1 + `fanout` related searches; one of 3 runs
    /// 1 + 2 * `fanout`. On an index too small for the walk to reach `k`
    /// documents, the result is filled with the source's direct related
    /// documents, each with a one-hop `path`.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub hops: ::std::option::Option<::std::num::NonZeroU64>,
    /// Fuses the dense (semantic) results with a BM25 lexical
    /// ranking via Reciprocal Rank Fusion (RRF), so rare-token /
    /// keyword matches surface alongside semantic ones. Applies to
    /// text `query` searches only -- ignored for vector-only
    /// requests. Default false = dense-only. Safe to flip: falls
    /// back to dense-only results if the lexical index can't be
    /// built.
    #[serde(default)]
    pub hybrid: bool,
    ///Maximum number of results to return. 0 or a negative value means 10; above 10000 returns 400.
    #[serde(default = "defaults::default_u64::<i64, 10>")]
    pub k: i64,
    /// Maximum chunks from the same document allowed in the
    /// results. Required (>= 1) when `group_by` is set; an error if
    /// `group_by` is set and this is unset or less than 1. Ignored
    /// (no effect, no validation) when `group_by` is unset.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_per_doc: ::std::option::Option<::std::num::NonZeroU64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub min_score: ::std::option::Option<f32>,
    /// The score `min_score` compares. Required with `min_score`, with
    /// no default. `rerank_score` needs `rerank: true`; if the reranker
    /// did not run (none configured, a failed call, or a vector-only
    /// query) the results come back unfiltered and `min_score_applied`
    /// is false. `score` is refused with `hybrid: true`, because the
    /// hybrid order is RRF and not the order of `score`.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub min_score_on: ::std::option::Option<SearchRequestMinScoreOn>,
    /// Drop walk results that the source's own related list of its 50
    /// nearest documents already holds, so only documents reached through
    /// other documents remain. On an index too small to hold `k` documents
    /// past that list, the list is shortened so that `k` can remain. Needs
    /// `hops` of 2 or 3.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub novel_only: ::std::option::Option<bool>,
    ///Text query for semantic search.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub query: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub recency: ::std::option::Option<RecencyBoost>,
    /// The external ID of a stored document. When set, the request is a
    /// related search from that document instead of a query: the server
    /// sums the vectors it holds for the document's live chunks (stored
    /// vectors for recent writes, decoded codes for compacted rows),
    /// normalises the sum and searches from it. Results hold one entry
    /// per document and never the source itself, whatever its number of
    /// chunks. No text is embedded. Must not be combined with `query`,
    /// `vector`, `hybrid`, `rerank` or `group_by` (400); `k` is at most
    /// 100. `filter` and `ef_search` apply as usual, and `filter` applies
    /// to every hop of a walk. Unknown or deleted document: 404. Not
    /// supported on a sharded index (400). Empty (the default) leaves the
    /// search unchanged. The result cache does not apply.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub related_to: ::std::option::Option<::std::string::String>,
    /// When true, rescore the top-`candidate_k` HNSW candidates with the
    /// server-configured cross-encoder reranker and return the top-`rerank_k`
    /// (or top-`k` if `rerank_k` is unset) by reranker score. Silently no-op
    /// when the server has no reranker configured (none of `--reranker-url`, `--reranker-builtin` or
    /// `--reranker-onnx-model` set),
    /// so flipping this on a non-rerank-aware deployment is safe.
    ///
    /// Reranking only applies to the text-`query` path. Vector-only
    /// requests ignore this flag (no text query to feed the cross-encoder).
    #[serde(default)]
    pub rerank: bool,
    /// Number of results to return AFTER reranking. Effective only when
    /// `rerank=true`. Defaults to `k`.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub rerank_k: ::std::option::Option<i64>,
    /// Raw embedding vector for nearest-neighbor search. Mutually
    /// exclusive with `vector_b64` -- set one or the other, never
    /// both.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub vector: ::std::vec::Vec<f32>,
    /// The query vector as base64-encoded little-endian float32,
    /// the same encoding accepted on ingest -- an alternative to
    /// `vector` that is cheaper to decode (query JSON decoding
    /// measured at 17.5% of server CPU under load). Mutually
    /// exclusive with `vector` -- set one or the other, never both.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub vector_b64: ::std::option::Option<::std::string::String>,
}
impl ::std::convert::From<&SearchRequest> for SearchRequest {
    fn from(value: &SearchRequest) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for SearchRequest {
    fn default() -> Self {
        Self {
            candidate_k: Default::default(),
            context_budget: Default::default(),
            diversity: Default::default(),
            ef_search: Default::default(),
            fanout: Default::default(),
            filter: Default::default(),
            group_by: Default::default(),
            hops: Default::default(),
            hybrid: Default::default(),
            k: defaults::default_u64::<i64, 10>(),
            max_per_doc: Default::default(),
            min_score: Default::default(),
            min_score_on: Default::default(),
            novel_only: Default::default(),
            query: Default::default(),
            recency: Default::default(),
            related_to: Default::default(),
            rerank: Default::default(),
            rerank_k: Default::default(),
            vector: Default::default(),
            vector_b64: Default::default(),
        }
    }
}
/// Collapses results so no more than `max_per_doc` chunks from
/// the same source document appear in the response -- a
/// document chunked into many pieces can otherwise flood top-k
/// with near-duplicate chunks and crowd out other relevant
/// documents. Grouped by each result's own `id` (the document's
/// client-provided external ID, shared by every chunk of one
/// document on every ingest path), not by the internal
/// `document_id` in `metadata`. Only `"document"` is supported.
/// Unset (the default) is dense-only, byte-identical to the
/// pre-`group_by` behavior. Requires `max_per_doc` to also be
/// set. Not currently supported on a sharded index -- returns
/// 400. With `rerank`, `candidate_k` bounds the rerank pool
/// on an index with one chunk per document.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "Collapses results so no more than `max_per_doc` chunks from\nthe same source document appear in the response -- a\ndocument chunked into many pieces can otherwise flood top-k\nwith near-duplicate chunks and crowd out other relevant\ndocuments. Grouped by each result's own `id` (the document's\nclient-provided external ID, shared by every chunk of one\ndocument on every ingest path), not by the internal\n`document_id` in `metadata`. Only `\"document\"` is supported.\nUnset (the default) is dense-only, byte-identical to the\npre-`group_by` behavior. Requires `max_per_doc` to also be\nset. Not currently supported on a sharded index -- returns\n400. With `rerank`, `candidate_k` bounds the rerank pool\non an index with one chunk per document.\n",
///  "type": "string",
///  "enum": [
///    "document"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum SearchRequestGroupBy {
    #[serde(rename = "document")]
    Document,
}
impl ::std::convert::From<&Self> for SearchRequestGroupBy {
    fn from(value: &SearchRequestGroupBy) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for SearchRequestGroupBy {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Document => f.write_str("document"),
        }
    }
}
impl ::std::str::FromStr for SearchRequestGroupBy {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "document" => Ok(Self::Document),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for SearchRequestGroupBy {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for SearchRequestGroupBy {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for SearchRequestGroupBy {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/// The score `min_score` compares. Required with `min_score`, with
/// no default. `rerank_score` needs `rerank: true`; if the reranker
/// did not run (none configured, a failed call, or a vector-only
/// query) the results come back unfiltered and `min_score_applied`
/// is false. `score` is refused with `hybrid: true`, because the
/// hybrid order is RRF and not the order of `score`.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "The score `min_score` compares. Required with `min_score`, with\nno default. `rerank_score` needs `rerank: true`; if the reranker\ndid not run (none configured, a failed call, or a vector-only\nquery) the results come back unfiltered and `min_score_applied`\nis false. `score` is refused with `hybrid: true`, because the\nhybrid order is RRF and not the order of `score`.\n",
///  "type": "string",
///  "enum": [
///    "score",
///    "rerank_score"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum SearchRequestMinScoreOn {
    #[serde(rename = "score")]
    Score,
    #[serde(rename = "rerank_score")]
    RerankScore,
}
impl ::std::convert::From<&Self> for SearchRequestMinScoreOn {
    fn from(value: &SearchRequestMinScoreOn) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for SearchRequestMinScoreOn {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Score => f.write_str("score"),
            Self::RerankScore => f.write_str("rerank_score"),
        }
    }
}
impl ::std::str::FromStr for SearchRequestMinScoreOn {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "score" => Ok(Self::Score),
            "rerank_score" => Ok(Self::RerankScore),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for SearchRequestMinScoreOn {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for SearchRequestMinScoreOn {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for SearchRequestMinScoreOn {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`SearchResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "answerable": {
///      "description": "Set only when the request carries `min_score` and it was applied.\nFalse when no result reached the threshold, so the index holds\nnothing relevant by that measure.\n",
///      "type": "boolean"
///    },
///    "context": {
///      "$ref": "#/definitions/ContextInfo"
///    },
///    "degraded_shards": {
///      "description": "Identifiers of degraded shards, when present.",
///      "type": "array",
///      "items": {
///        "type": "string"
///      }
///    },
///    "exhaustive": {
///      "description": "Set by a related walk: true when no path the walk left unexplored\ncan score above its k-th result, so the top k are the best paths\nof the whole walk; false when pruning may have hidden a better\npath.\n",
///      "type": "boolean"
///    },
///    "min_score_applied": {
///      "description": "Set only when the request carries `min_score`. False when\n`min_score_on` is `rerank_score` and the reranker did not run; the\nresults are then unfiltered and `answerable` is absent.\n",
///      "type": "boolean"
///    },
///    "partial": {
///      "description": "Whether one or more shards did not return complete results.",
///      "type": "boolean"
///    },
///    "recency_applied": {
///      "description": "Set to true when the request carried a `recency` boost.",
///      "type": "boolean"
///    },
///    "rerank_applied": {
///      "description": "Whether the server applied reranking. Absent when reranking was not\nrequested. On a single-node response it is set only for an index with\nits own `reranker_url`: `false` means that reranker failed (or no\nresult had text) and the rows are first-stage. A sharded response always\nsets it when `rerank` was requested.\n",
///      "type": "boolean"
///    },
///    "results": {
///      "type": "array",
///      "items": {
///        "$ref": "#/definitions/SearchResult"
///      }
///    },
///    "shards_ok": {
///      "description": "Shards that returned complete results.",
///      "type": "integer"
///    },
///    "shards_probed": {
///      "description": "Shards the query visited. Lower than shards_total when content routing pruned shards that cannot hold a closer result.",
///      "type": "integer"
///    },
///    "shards_total": {
///      "description": "Total shards targeted by a sharded search.",
///      "type": "integer"
///    },
///    "total": {
///      "description": "Number of results returned, after any `min_score` threshold.",
///      "type": "integer"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SearchResponse {
    /// Set only when the request carries `min_score` and it was applied.
    /// False when no result reached the threshold, so the index holds
    /// nothing relevant by that measure.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub answerable: ::std::option::Option<bool>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub context: ::std::option::Option<ContextInfo>,
    ///Identifiers of degraded shards, when present.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub degraded_shards: ::std::vec::Vec<::std::string::String>,
    /// Set by a related walk: true when no path the walk left unexplored
    /// can score above its k-th result, so the top k are the best paths
    /// of the whole walk; false when pruning may have hidden a better
    /// path.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub exhaustive: ::std::option::Option<bool>,
    /// Set only when the request carries `min_score`. False when
    /// `min_score_on` is `rerank_score` and the reranker did not run; the
    /// results are then unfiltered and `answerable` is absent.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub min_score_applied: ::std::option::Option<bool>,
    ///Whether one or more shards did not return complete results.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub partial: ::std::option::Option<bool>,
    ///Set to true when the request carried a `recency` boost.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub recency_applied: ::std::option::Option<bool>,
    /// Whether the server applied reranking. Absent when reranking was not
    /// requested. On a single-node response it is set only for an index with
    /// its own `reranker_url`: `false` means that reranker failed (or no
    /// result had text) and the rows are first-stage. A sharded response always
    /// sets it when `rerank` was requested.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub rerank_applied: ::std::option::Option<bool>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub results: ::std::vec::Vec<SearchResult>,
    ///Shards that returned complete results.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub shards_ok: ::std::option::Option<i64>,
    ///Shards the query visited. Lower than shards_total when content routing pruned shards that cannot hold a closer result.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub shards_probed: ::std::option::Option<i64>,
    ///Total shards targeted by a sharded search.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub shards_total: ::std::option::Option<i64>,
    ///Number of results returned, after any `min_score` threshold.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub total: ::std::option::Option<i64>,
}
impl ::std::convert::From<&SearchResponse> for SearchResponse {
    fn from(value: &SearchResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for SearchResponse {
    fn default() -> Self {
        Self {
            answerable: Default::default(),
            context: Default::default(),
            degraded_shards: Default::default(),
            exhaustive: Default::default(),
            min_score_applied: Default::default(),
            partial: Default::default(),
            recency_applied: Default::default(),
            rerank_applied: Default::default(),
            results: Default::default(),
            shards_ok: Default::default(),
            shards_probed: Default::default(),
            shards_total: Default::default(),
            total: Default::default(),
        }
    }
}
///`SearchResult`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "cite": {
///      "description": "Set with `context_budget` on a text query; up to 2 sentences of\n`text` that best match the query, in text order. Absent for a\nvector query or when no sentence shares a query term.\n",
///      "type": "array",
///      "items": {
///        "$ref": "#/definitions/Citation"
///      }
///    },
///    "direct_score": {
///      "description": "Set by a related walk; the similarity of this document to the\nsource itself. A path score well above it marks a relation that a\ndirect related search would rank low.\n",
///      "type": "number",
///      "format": "float"
///    },
///    "id": {
///      "description": "Document identifier. Returns the client-provided external ID\nwhen available, otherwise falls back to the integer chunk index\nformatted as a string.\n",
///      "type": "string"
///    },
///    "metadata": {
///      "description": "Chunk metadata merged with arbitrary user metadata.",
///      "type": "object",
///      "properties": {
///        "chunk_count": {
///          "description": "How many candidates for this result's document (grouped\nby `id`) appeared in the over-fetched pool the server\nexamined before applying `max_per_doc` -- not the\ndocument's true total chunk count in the index. Present\nonly when the request set `group_by`.\n",
///          "type": "integer"
///        },
///        "chunk_index": {
///          "description": "Chunk index within the document.",
///          "type": "integer"
///        },
///        "commit_sha": {
///          "description": "Git commit SHA.",
///          "type": "string"
///        },
///        "document_id": {
///          "description": "Internal per-batch document counter. NOT a stable or\nglobally unique document identity -- it is 0 for every\nchunk ingested through the precomputed-vector path, and\ncan repeat across compactions. `group_by` does not use\nit; use the result's own `id` to identify a document.\n",
///          "type": "integer"
///        },
///        "file_path": {
///          "description": "File path within the repository.",
///          "type": "string"
///        },
///        "repo_id": {
///          "description": "Repository ID for RBAC filtering.",
///          "type": "string"
///        }
///      },
///      "additionalProperties": {}
///    },
///    "path": {
///      "description": "Set by a related walk (`hops` of 2 or 3): the best path from the\nsource to this document, the source left out. `score` is then the\nproduct of the path's hop scores. A path of one hop marks a direct\nrelated document that fills a walk on a small index.\n",
///      "type": "array",
///      "items": {
///        "$ref": "#/definitions/RelatedHop"
///      }
///    },
///    "rerank_score": {
///      "description": "Cross-encoder relevance score, in the reranker's native\nscale (typically roughly -10 to 10 for bge-reranker-v2-m3).\nPresent only when the request set `rerank=true` AND the\nserver applied the reranker successfully. Absent when the\nserver has no reranker, the request didn't ask for rerank,\nor the reranker errored and the server fell back to\nfirst-stage results. Clients that want the post-rerank\norder should sort by `rerank_score` when present and fall\nback to `score` otherwise.\n",
///      "type": "number",
///      "format": "float"
///    },
///    "score": {
///      "description": "First-stage cosine similarity (higher is better). Always\npopulated, regardless of whether reranking ran. Clients can\nrely on this single scale across rerank and non-rerank\nrequests.\n",
///      "type": "number",
///      "format": "float"
///    },
///    "support": {
///      "description": "Set by a related walk; the number of paths the walk found to this document.",
///      "type": "integer"
///    },
///    "text": {
///      "type": "string"
///    },
///    "tokens": {
///      "description": "Set with `context_budget`; the token count of `text`, counted as `context.token_count_source` says.",
///      "type": "integer"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SearchResult {
    /// Set with `context_budget` on a text query; up to 2 sentences of
    /// `text` that best match the query, in text order. Absent for a
    /// vector query or when no sentence shares a query term.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub cite: ::std::vec::Vec<Citation>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub direct_score: ::std::option::Option<f32>,
    /// Document identifier. Returns the client-provided external ID
    /// when available, otherwise falls back to the integer chunk index
    /// formatted as a string.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub metadata: ::std::option::Option<SearchResultMetadata>,
    /// Set by a related walk (`hops` of 2 or 3): the best path from the
    /// source to this document, the source left out. `score` is then the
    /// product of the path's hop scores. A path of one hop marks a direct
    /// related document that fills a walk on a small index.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub path: ::std::vec::Vec<RelatedHop>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub rerank_score: ::std::option::Option<f32>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub score: ::std::option::Option<f32>,
    ///Set by a related walk; the number of paths the walk found to this document.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub support: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub text: ::std::option::Option<::std::string::String>,
    ///Set with `context_budget`; the token count of `text`, counted as `context.token_count_source` says.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub tokens: ::std::option::Option<i64>,
}
impl ::std::convert::From<&SearchResult> for SearchResult {
    fn from(value: &SearchResult) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for SearchResult {
    fn default() -> Self {
        Self {
            cite: Default::default(),
            direct_score: Default::default(),
            id: Default::default(),
            metadata: Default::default(),
            path: Default::default(),
            rerank_score: Default::default(),
            score: Default::default(),
            support: Default::default(),
            text: Default::default(),
            tokens: Default::default(),
        }
    }
}
///Chunk metadata merged with arbitrary user metadata.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "Chunk metadata merged with arbitrary user metadata.",
///  "type": "object",
///  "properties": {
///    "chunk_count": {
///      "description": "How many candidates for this result's document (grouped\nby `id`) appeared in the over-fetched pool the server\nexamined before applying `max_per_doc` -- not the\ndocument's true total chunk count in the index. Present\nonly when the request set `group_by`.\n",
///      "type": "integer"
///    },
///    "chunk_index": {
///      "description": "Chunk index within the document.",
///      "type": "integer"
///    },
///    "commit_sha": {
///      "description": "Git commit SHA.",
///      "type": "string"
///    },
///    "document_id": {
///      "description": "Internal per-batch document counter. NOT a stable or\nglobally unique document identity -- it is 0 for every\nchunk ingested through the precomputed-vector path, and\ncan repeat across compactions. `group_by` does not use\nit; use the result's own `id` to identify a document.\n",
///      "type": "integer"
///    },
///    "file_path": {
///      "description": "File path within the repository.",
///      "type": "string"
///    },
///    "repo_id": {
///      "description": "Repository ID for RBAC filtering.",
///      "type": "string"
///    }
///  },
///  "additionalProperties": {}
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SearchResultMetadata {
    /// How many candidates for this result's document (grouped
    /// by `id`) appeared in the over-fetched pool the server
    /// examined before applying `max_per_doc` -- not the
    /// document's true total chunk count in the index. Present
    /// only when the request set `group_by`.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunk_count: ::std::option::Option<i64>,
    ///Chunk index within the document.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunk_index: ::std::option::Option<i64>,
    ///Git commit SHA.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub commit_sha: ::std::option::Option<::std::string::String>,
    /// Internal per-batch document counter. NOT a stable or
    /// globally unique document identity -- it is 0 for every
    /// chunk ingested through the precomputed-vector path, and
    /// can repeat across compactions. `group_by` does not use
    /// it; use the result's own `id` to identify a document.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub document_id: ::std::option::Option<i64>,
    ///File path within the repository.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub file_path: ::std::option::Option<::std::string::String>,
    ///Repository ID for RBAC filtering.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub repo_id: ::std::option::Option<::std::string::String>,
    #[serde(flatten)]
    pub extra: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
}
impl ::std::convert::From<&SearchResultMetadata> for SearchResultMetadata {
    fn from(value: &SearchResultMetadata) -> Self {
        value.clone()
    }
}
///`SharedIndexListResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "indexes": {
///      "type": "array",
///      "items": {
///        "$ref": "#/definitions/IndexInfo"
///      }
///    },
///    "org_id": {
///      "type": "string"
///    },
///    "total": {
///      "type": "integer"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SharedIndexListResponse {
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub indexes: ::std::vec::Vec<IndexInfo>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub org_id: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub total: ::std::option::Option<i64>,
}
impl ::std::convert::From<&SharedIndexListResponse> for SharedIndexListResponse {
    fn from(value: &SharedIndexListResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for SharedIndexListResponse {
    fn default() -> Self {
        Self {
            indexes: Default::default(),
            org_id: Default::default(),
            total: Default::default(),
        }
    }
}
///`SwitchEmbeddingModelRequest`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "required": [
///    "dimension",
///    "embedding_backend",
///    "model"
///  ],
///  "properties": {
///    "api_key": {
///      "description": "Optional API key for the destination backend. Carried in\nmemory only — never echoed back in the job JSON.\n",
///      "type": "string"
///    },
///    "dimension": {
///      "description": "Expected output dimension for the destination model.",
///      "type": "integer",
///      "maximum": 8192.0,
///      "minimum": 1.0
///    },
///    "embedding_backend": {
///      "description": "Destination embedding backend. The HTTP API intentionally\nrejects `mock` — it is CLI-only.\n",
///      "type": "string",
///      "enum": [
///        "ollama",
///        "openai",
///        "local_onnx"
///      ]
///    },
///    "endpoint_override": {
///      "description": "Optional URL (ollama / openai) or filesystem path\n(local_onnx) to override the default endpoint. Endpoints\nwith shell metacharacters are rejected.\n",
///      "type": "string"
///    },
///    "model": {
///      "description": "Destination model identifier.",
///      "type": "string",
///      "maxLength": 256,
///      "pattern": "^[A-Za-z0-9._:/\\-]{1,256}$"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone)]
pub struct SwitchEmbeddingModelRequest {
    /// Optional API key for the destination backend. Carried in
    /// memory only — never echoed back in the job JSON.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub api_key: ::std::option::Option<::std::string::String>,
    ///Expected output dimension for the destination model.
    pub dimension: ::std::num::NonZeroU64,
    /// Destination embedding backend. The HTTP API intentionally
    /// rejects `mock` — it is CLI-only.
    pub embedding_backend: SwitchEmbeddingModelRequestEmbeddingBackend,
    /// Optional URL (ollama / openai) or filesystem path
    /// (local_onnx) to override the default endpoint. Endpoints
    /// with shell metacharacters are rejected.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub endpoint_override: ::std::option::Option<::std::string::String>,
    ///Destination model identifier.
    pub model: SwitchEmbeddingModelRequestModel,
}
impl ::std::convert::From<&SwitchEmbeddingModelRequest> for SwitchEmbeddingModelRequest {
    fn from(value: &SwitchEmbeddingModelRequest) -> Self {
        value.clone()
    }
}
/// Destination embedding backend. The HTTP API intentionally
/// rejects `mock` — it is CLI-only.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "Destination embedding backend. The HTTP API intentionally\nrejects `mock` — it is CLI-only.\n",
///  "type": "string",
///  "enum": [
///    "ollama",
///    "openai",
///    "local_onnx"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum SwitchEmbeddingModelRequestEmbeddingBackend {
    #[serde(rename = "ollama")]
    Ollama,
    #[serde(rename = "openai")]
    Openai,
    #[serde(rename = "local_onnx")]
    LocalOnnx,
}
impl ::std::convert::From<&Self> for SwitchEmbeddingModelRequestEmbeddingBackend {
    fn from(value: &SwitchEmbeddingModelRequestEmbeddingBackend) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for SwitchEmbeddingModelRequestEmbeddingBackend {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Ollama => f.write_str("ollama"),
            Self::Openai => f.write_str("openai"),
            Self::LocalOnnx => f.write_str("local_onnx"),
        }
    }
}
impl ::std::str::FromStr for SwitchEmbeddingModelRequestEmbeddingBackend {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "ollama" => Ok(Self::Ollama),
            "openai" => Ok(Self::Openai),
            "local_onnx" => Ok(Self::LocalOnnx),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for SwitchEmbeddingModelRequestEmbeddingBackend {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String>
    for SwitchEmbeddingModelRequestEmbeddingBackend
{
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String>
    for SwitchEmbeddingModelRequestEmbeddingBackend
{
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///Destination model identifier.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "Destination model identifier.",
///  "type": "string",
///  "maxLength": 256,
///  "pattern": "^[A-Za-z0-9._:/\\-]{1,256}$"
///}
/// ```
/// </details>
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct SwitchEmbeddingModelRequestModel(::std::string::String);
impl ::std::ops::Deref for SwitchEmbeddingModelRequestModel {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<SwitchEmbeddingModelRequestModel> for ::std::string::String {
    fn from(value: SwitchEmbeddingModelRequestModel) -> Self {
        value.0
    }
}
impl ::std::convert::From<&SwitchEmbeddingModelRequestModel> for SwitchEmbeddingModelRequestModel {
    fn from(value: &SwitchEmbeddingModelRequestModel) -> Self {
        value.clone()
    }
}
impl ::std::str::FromStr for SwitchEmbeddingModelRequestModel {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() > 256usize {
            return Err("longer than 256 characters".into());
        }
        static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
            ::std::sync::LazyLock::new(|| {
                ::regress::Regex::new("^[A-Za-z0-9._:/\\-]{1,256}$").unwrap()
            });
        if PATTERN.find(value).is_none() {
            return Err("doesn't match pattern \"^[A-Za-z0-9._:/\\-]{1,256}$\"".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for SwitchEmbeddingModelRequestModel {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for SwitchEmbeddingModelRequestModel {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for SwitchEmbeddingModelRequestModel {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for SwitchEmbeddingModelRequestModel {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`SwitchEmbeddingModelResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "job_id": {
///      "type": "string"
///    },
///    "status": {
///      "type": "string",
///      "enum": [
///        "queued"
///      ]
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SwitchEmbeddingModelResponse {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub job_id: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<SwitchEmbeddingModelResponseStatus>,
}
impl ::std::convert::From<&SwitchEmbeddingModelResponse> for SwitchEmbeddingModelResponse {
    fn from(value: &SwitchEmbeddingModelResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for SwitchEmbeddingModelResponse {
    fn default() -> Self {
        Self {
            job_id: Default::default(),
            status: Default::default(),
        }
    }
}
///`SwitchEmbeddingModelResponseStatus`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "string",
///  "enum": [
///    "queued"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum SwitchEmbeddingModelResponseStatus {
    #[serde(rename = "queued")]
    Queued,
}
impl ::std::convert::From<&Self> for SwitchEmbeddingModelResponseStatus {
    fn from(value: &SwitchEmbeddingModelResponseStatus) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for SwitchEmbeddingModelResponseStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Queued => f.write_str("queued"),
        }
    }
}
impl ::std::str::FromStr for SwitchEmbeddingModelResponseStatus {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "queued" => Ok(Self::Queued),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for SwitchEmbeddingModelResponseStatus {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for SwitchEmbeddingModelResponseStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for SwitchEmbeddingModelResponseStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`SyncDocumentInput`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "metadata": {
///      "description": "Key-value metadata. Recognized keys include: `repo_id`,\n`file_path`, `commit_sha`, `title`, `author`, `url`,\n`resource_type`, `created_at` (RFC3339), `author_email`,\n`source_id`, `source_name`, `connector_id`, `content_id`,\n`content_type`, `thread_id`.\n",
///      "type": "object",
///      "additionalProperties": {
///        "type": "string"
///      }
///    },
///    "resource_id": {
///      "description": "Deduplication key. Required when `shared` is true.\n",
///      "type": "string"
///    },
///    "text": {
///      "description": "Document text content.",
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SyncDocumentInput {
    /// Key-value metadata. Recognized keys include: `repo_id`,
    /// `file_path`, `commit_sha`, `title`, `author`, `url`,
    /// `resource_type`, `created_at` (RFC3339), `author_email`,
    /// `source_id`, `source_name`, `connector_id`, `content_id`,
    /// `content_type`, `thread_id`.
    #[serde(
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub metadata: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    /// Deduplication key. Required when `shared` is true.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub resource_id: ::std::option::Option<::std::string::String>,
    ///Document text content.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub text: ::std::option::Option<::std::string::String>,
}
impl ::std::convert::From<&SyncDocumentInput> for SyncDocumentInput {
    fn from(value: &SyncDocumentInput) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for SyncDocumentInput {
    fn default() -> Self {
        Self {
            metadata: Default::default(),
            resource_id: Default::default(),
            text: Default::default(),
        }
    }
}
///`SyncDocumentsRequest`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "required": [
///    "documents",
///    "source_type",
///    "user_id"
///  ],
///  "properties": {
///    "documents": {
///      "type": "array",
///      "items": {
///        "$ref": "#/definitions/SyncDocumentInput"
///      },
///      "minItems": 1
///    },
///    "shared": {
///      "description": "When true, documents are added to a shared org-level index with\ndeduplication by `resource_id`. When false, documents go to the\nuser's personal index.\n",
///      "default": false,
///      "type": "boolean"
///    },
///    "source_type": {
///      "description": "Integration source type (e.g. `github`, `confluence`, `slack`,\n`gmail`, `gdocs`).\n",
///      "type": "string",
///      "pattern": "^[a-zA-Z0-9_-]{1,64}$"
///    },
///    "user_id": {
///      "description": "ID of the user performing the sync.",
///      "type": "string",
///      "pattern": "^[a-zA-Z0-9_-]{1,64}$"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SyncDocumentsRequest {
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub documents: ::std::vec::Vec<SyncDocumentInput>,
    /// When true, documents are added to a shared org-level index with
    /// deduplication by `resource_id`. When false, documents go to the
    /// user's personal index.
    #[serde(default)]
    pub shared: bool,
    /// Integration source type (e.g. `github`, `confluence`, `slack`,
    /// `gmail`, `gdocs`).
    pub source_type: SyncDocumentsRequestSourceType,
    ///ID of the user performing the sync.
    pub user_id: SyncDocumentsRequestUserId,
}
impl ::std::convert::From<&SyncDocumentsRequest> for SyncDocumentsRequest {
    fn from(value: &SyncDocumentsRequest) -> Self {
        value.clone()
    }
}
/// Integration source type (e.g. `github`, `confluence`, `slack`,
/// `gmail`, `gdocs`).
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "Integration source type (e.g. `github`, `confluence`, `slack`,\n`gmail`, `gdocs`).\n",
///  "type": "string",
///  "pattern": "^[a-zA-Z0-9_-]{1,64}$"
///}
/// ```
/// </details>
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct SyncDocumentsRequestSourceType(::std::string::String);
impl ::std::ops::Deref for SyncDocumentsRequestSourceType {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<SyncDocumentsRequestSourceType> for ::std::string::String {
    fn from(value: SyncDocumentsRequestSourceType) -> Self {
        value.0
    }
}
impl ::std::convert::From<&SyncDocumentsRequestSourceType> for SyncDocumentsRequestSourceType {
    fn from(value: &SyncDocumentsRequestSourceType) -> Self {
        value.clone()
    }
}
impl ::std::str::FromStr for SyncDocumentsRequestSourceType {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
            ::std::sync::LazyLock::new(|| ::regress::Regex::new("^[a-zA-Z0-9_-]{1,64}$").unwrap());
        if PATTERN.find(value).is_none() {
            return Err("doesn't match pattern \"^[a-zA-Z0-9_-]{1,64}$\"".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for SyncDocumentsRequestSourceType {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for SyncDocumentsRequestSourceType {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for SyncDocumentsRequestSourceType {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for SyncDocumentsRequestSourceType {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///ID of the user performing the sync.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "ID of the user performing the sync.",
///  "type": "string",
///  "pattern": "^[a-zA-Z0-9_-]{1,64}$"
///}
/// ```
/// </details>
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct SyncDocumentsRequestUserId(::std::string::String);
impl ::std::ops::Deref for SyncDocumentsRequestUserId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<SyncDocumentsRequestUserId> for ::std::string::String {
    fn from(value: SyncDocumentsRequestUserId) -> Self {
        value.0
    }
}
impl ::std::convert::From<&SyncDocumentsRequestUserId> for SyncDocumentsRequestUserId {
    fn from(value: &SyncDocumentsRequestUserId) -> Self {
        value.clone()
    }
}
impl ::std::str::FromStr for SyncDocumentsRequestUserId {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
            ::std::sync::LazyLock::new(|| ::regress::Regex::new("^[a-zA-Z0-9_-]{1,64}$").unwrap());
        if PATTERN.find(value).is_none() {
            return Err("doesn't match pattern \"^[a-zA-Z0-9_-]{1,64}$\"".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for SyncDocumentsRequestUserId {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for SyncDocumentsRequestUserId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for SyncDocumentsRequestUserId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for SyncDocumentsRequestUserId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`SyncDocumentsResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "index_type": {
///      "type": "string",
///      "enum": [
///        "personal",
///        "shared"
///      ]
///    },
///    "org_id": {
///      "type": "string"
///    },
///    "source_type": {
///      "type": "string"
///    },
///    "synced": {
///      "type": "integer"
///    },
///    "user_id": {
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SyncDocumentsResponse {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub index_type: ::std::option::Option<SyncDocumentsResponseIndexType>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub org_id: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub source_type: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub synced: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub user_id: ::std::option::Option<::std::string::String>,
}
impl ::std::convert::From<&SyncDocumentsResponse> for SyncDocumentsResponse {
    fn from(value: &SyncDocumentsResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for SyncDocumentsResponse {
    fn default() -> Self {
        Self {
            index_type: Default::default(),
            org_id: Default::default(),
            source_type: Default::default(),
            synced: Default::default(),
            user_id: Default::default(),
        }
    }
}
///`SyncDocumentsResponseIndexType`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "string",
///  "enum": [
///    "personal",
///    "shared"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum SyncDocumentsResponseIndexType {
    #[serde(rename = "personal")]
    Personal,
    #[serde(rename = "shared")]
    Shared,
}
impl ::std::convert::From<&Self> for SyncDocumentsResponseIndexType {
    fn from(value: &SyncDocumentsResponseIndexType) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for SyncDocumentsResponseIndexType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Personal => f.write_str("personal"),
            Self::Shared => f.write_str("shared"),
        }
    }
}
impl ::std::str::FromStr for SyncDocumentsResponseIndexType {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "personal" => Ok(Self::Personal),
            "shared" => Ok(Self::Shared),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for SyncDocumentsResponseIndexType {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for SyncDocumentsResponseIndexType {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for SyncDocumentsResponseIndexType {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`TenantDetailResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "created_at": {
///      "type": "string",
///      "format": "date-time"
///    },
///    "id": {
///      "type": "string"
///    },
///    "name": {
///      "type": "string"
///    },
///    "updated_at": {
///      "type": "string",
///      "format": "date-time"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct TenantDetailResponse {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub created_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub updated_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
}
impl ::std::convert::From<&TenantDetailResponse> for TenantDetailResponse {
    fn from(value: &TenantDetailResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for TenantDetailResponse {
    fn default() -> Self {
        Self {
            created_at: Default::default(),
            id: Default::default(),
            name: Default::default(),
            updated_at: Default::default(),
        }
    }
}
/// One element of the tenant listing. This is NOT TenantDetailResponse:
/// the listing enriches each tenant with `index_count` so admin UIs
/// avoid one request per tenant, and includes the sanitized metadata
/// map. GET /v1/tenants/{tenantID} sends neither field.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "One element of the tenant listing. This is NOT TenantDetailResponse:\nthe listing enriches each tenant with `index_count` so admin UIs\navoid one request per tenant, and includes the sanitized metadata\nmap. GET /v1/tenants/{tenantID} sends neither field.\n",
///  "type": "object",
///  "properties": {
///    "created_at": {
///      "type": "string",
///      "format": "date-time"
///    },
///    "id": {
///      "type": "string"
///    },
///    "index_count": {
///      "description": "Number of indexes owned by this tenant. Best-effort: a failed\nlookup reports 0 for that tenant rather than failing the listing.\n",
///      "type": "integer"
///    },
///    "metadata": {
///      "description": "Operator-set tenant metadata, with any embedded credentials\nmasked. Absent when the tenant has none.\n",
///      "type": "object",
///      "additionalProperties": {
///        "type": "string"
///      }
///    },
///    "name": {
///      "type": "string"
///    },
///    "updated_at": {
///      "type": "string",
///      "format": "date-time"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct TenantListEntry {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub created_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    /// Number of indexes owned by this tenant. Best-effort: a failed
    /// lookup reports 0 for that tenant rather than failing the listing.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub index_count: ::std::option::Option<i64>,
    /// Operator-set tenant metadata, with any embedded credentials
    /// masked. Absent when the tenant has none.
    #[serde(
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub metadata: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub updated_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
}
impl ::std::convert::From<&TenantListEntry> for TenantListEntry {
    fn from(value: &TenantListEntry) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for TenantListEntry {
    fn default() -> Self {
        Self {
            created_at: Default::default(),
            id: Default::default(),
            index_count: Default::default(),
            metadata: Default::default(),
            name: Default::default(),
            updated_at: Default::default(),
        }
    }
}
///`TenantQuotaResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "required": [
///    "max_storage_gb",
///    "used_storage_gb"
///  ],
///  "properties": {
///    "max_storage_gb": {
///      "description": "Storage quota in GB. 0 means no quota.",
///      "type": "integer"
///    },
///    "used_storage_gb": {
///      "description": "Current on-disk usage in GB, refreshed periodically.",
///      "type": "number",
///      "format": "double"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct TenantQuotaResponse {
    ///Storage quota in GB. 0 means no quota.
    pub max_storage_gb: i64,
    pub used_storage_gb: f64,
}
impl ::std::convert::From<&TenantQuotaResponse> for TenantQuotaResponse {
    fn from(value: &TenantQuotaResponse) -> Self {
        value.clone()
    }
}
///`TenantResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "created_at": {
///      "type": "string",
///      "format": "date-time"
///    },
///    "id": {
///      "type": "string"
///    },
///    "name": {
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct TenantResponse {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub created_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
}
impl ::std::convert::From<&TenantResponse> for TenantResponse {
    fn from(value: &TenantResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for TenantResponse {
    fn default() -> Self {
        Self {
            created_at: Default::default(),
            id: Default::default(),
            name: Default::default(),
        }
    }
}
///`UpdateIndexRequest`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "approximate": {
///      "description": "When true, enables approximate-only PQ-mode search: the exact\nrerank step is skipped (TwoLevelSearcher.RerankRatio = 0).\nRecall drops ~1-2%; latency drops 10-50x on the rerank-bound\npath. No-op for non-PQ compression modes. Change propagates to\na loaded LiveIndex immediately — no restart required.\n",
///      "type": "boolean"
///    },
///    "chunker_api_key_env": {
///      "description": "ENV VAR NAME holding the chunker bearer key. Same rules as `reranker_api_key_env`. Requires `chunker_url`.",
///      "type": "string",
///      "pattern": "^[A-Z_][A-Z0-9_]{0,127}$"
///    },
///    "chunker_max_chunks": {
///      "description": "Largest number of chunks one document may yield. More is an error. 0 means 2000. Requires `chunker_url`.",
///      "type": "integer",
///      "maximum": 100000.0,
///      "minimum": 0.0
///    },
///    "chunker_timeout_ms": {
///      "description": "Total timeout of one chunker call in milliseconds. 0 means 10000. Requires `chunker_url`.",
///      "type": "integer",
///      "maximum": 120000.0,
///      "minimum": 0.0
///    },
///    "chunker_url": {
///      "description": "Per-index external chunker. When set, ingest posts each document\nto this URL instead of using the in-process chunker (wire\ncontract: `ExternalChunkerRequest`, `ExternalChunkerResponse`).\nSame URL rules as `reranker_url`. `chunk_size` and\n`chunk_overlap` are sent as hints. A failed call fails the whole\ningest request with `502`; the server never falls back to the\nin-process chunker. Set to an empty string to clear the whole\nchunker group. Empty (the default) keeps the in-process chunker. Not replicated by `--raft`: set it on every node.\n",
///      "type": "string"
///    },
///    "compression": {
///      "description": "Advisory compression preference for the next compaction. Updating\nthis field does NOT migrate existing on-disk data — it only sets\nthe mode that LiveIndex.Compact will use the next time it runs.\nTo migrate existing data immediately, run `graphann recompact`\noffline or trigger a manual compaction.\n",
///      "type": "string",
///      "enum": [
///        "",
///        "scalar",
///        "binary",
///        "pq",
///        "recompute"
///      ]
///    },
///    "description": {
///      "description": "New description.",
///      "type": "string"
///    },
///    "embedding_api_key_env": {
///      "description": "ENV VAR NAME holding the backend key -- never send the key\nitself in this field.\n",
///      "type": "string",
///      "pattern": "^[A-Z_][A-Z0-9_]{0,127}$"
///    },
///    "embedding_backend": {
///      "description": "Per-index embedding backend override. Remote backends only --\nper-index local_onnx instances are deliberately unsupported;\nuse the process embedder for local models. Setting this to \"\"\nclears the override back to the process-wide embedder.\n",
///      "type": "string",
///      "enum": [
///        "",
///        "ollama",
///        "openai"
///      ]
///    },
///    "embedding_dimension": {
///      "description": "Expected output dimension for the per-index embedding override.",
///      "type": "integer",
///      "maximum": 8192.0,
///      "minimum": 0.0
///    },
///    "embedding_endpoint": {
///      "description": "Optional override of the backend base URL. SSRF-validated at\nPATCH time (public http/https hosts only) and re-guarded at\nconnect time, so it cannot point at loopback/RFC1918/metadata\nranges, unless the server runs with\n`--allow-private-embedding-endpoints`.\n",
///      "type": "string"
///    },
///    "embedding_model": {
///      "description": "Backend model identifier (e.g. \"text-embedding-3-small\",\n\"intfloat/multilingual-e5-small\"). e5-family models get the\nquery:/passage: intent prefixes applied automatically by the\nopenai backend preset.\n",
///      "type": "string",
///      "pattern": "^[A-Za-z0-9._:/\\-]{1,256}$"
///    },
///    "name": {
///      "description": "New index name.",
///      "type": "string"
///    },
///    "reranker_api_key_env": {
///      "description": "ENV VAR NAME holding the reranker bearer key, sent as\n`Authorization: Bearer <value>`. Never send the key itself. The\nsame name rules and `--embedding-key-env-allowlist` policy as\n`embedding_api_key_env` apply. Requires `reranker_url`. A named\nvariable that is empty at search time counts as a rerank failure.\n",
///      "type": "string",
///      "pattern": "^[A-Z_][A-Z0-9_]{0,127}$"
///    },
///    "reranker_model": {
///      "description": "Model name sent in the reranker request body. Requires `reranker_url`. At most 256 bytes.",
///      "type": "string"
///    },
///    "reranker_url": {
///      "description": "Per-index cross-encoder reranker, a llama.cpp-compatible\n`/v1/rerank` endpoint. When set, searches on this index with\n`rerank=true` use it instead of the server-wide `--reranker-url`.\nMust be an `http` or `https` URL with a host, at most 2048 bytes.\nThe URL is operator-provided and is not restricted to public\naddresses. Logs show it without credentials, query or fragment.\nSet to an empty string to clear the whole\nreranker group. Empty (the default) uses the server-wide reranker. Setting any of these\nfields needs the admin role.\n",
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UpdateIndexRequest {
    /// When true, enables approximate-only PQ-mode search: the exact
    /// rerank step is skipped (TwoLevelSearcher.RerankRatio = 0).
    /// Recall drops ~1-2%; latency drops 10-50x on the rerank-bound
    /// path. No-op for non-PQ compression modes. Change propagates to
    /// a loaded LiveIndex immediately — no restart required.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub approximate: ::std::option::Option<bool>,
    ///ENV VAR NAME holding the chunker bearer key. Same rules as `reranker_api_key_env`. Requires `chunker_url`.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunker_api_key_env: ::std::option::Option<UpdateIndexRequestChunkerApiKeyEnv>,
    ///Largest number of chunks one document may yield. More is an error. 0 means 2000. Requires `chunker_url`.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunker_max_chunks: ::std::option::Option<i64>,
    ///Total timeout of one chunker call in milliseconds. 0 means 10000. Requires `chunker_url`.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunker_timeout_ms: ::std::option::Option<i64>,
    /// Per-index external chunker. When set, ingest posts each document
    /// to this URL instead of using the in-process chunker (wire
    /// contract: `ExternalChunkerRequest`, `ExternalChunkerResponse`).
    /// Same URL rules as `reranker_url`. `chunk_size` and
    /// `chunk_overlap` are sent as hints. A failed call fails the whole
    /// ingest request with `502`; the server never falls back to the
    /// in-process chunker. Set to an empty string to clear the whole
    /// chunker group. Empty (the default) keeps the in-process chunker. Not replicated by `--raft`: set it on every node.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunker_url: ::std::option::Option<::std::string::String>,
    /// Advisory compression preference for the next compaction. Updating
    /// this field does NOT migrate existing on-disk data — it only sets
    /// the mode that LiveIndex.Compact will use the next time it runs.
    /// To migrate existing data immediately, run `graphann recompact`
    /// offline or trigger a manual compaction.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub compression: ::std::option::Option<UpdateIndexRequestCompression>,
    ///New description.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub description: ::std::option::Option<::std::string::String>,
    /// ENV VAR NAME holding the backend key -- never send the key
    /// itself in this field.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub embedding_api_key_env: ::std::option::Option<UpdateIndexRequestEmbeddingApiKeyEnv>,
    /// Per-index embedding backend override. Remote backends only --
    /// per-index local_onnx instances are deliberately unsupported;
    /// use the process embedder for local models. Setting this to ""
    /// clears the override back to the process-wide embedder.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub embedding_backend: ::std::option::Option<UpdateIndexRequestEmbeddingBackend>,
    ///Expected output dimension for the per-index embedding override.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub embedding_dimension: ::std::option::Option<i64>,
    /// Optional override of the backend base URL. SSRF-validated at
    /// PATCH time (public http/https hosts only) and re-guarded at
    /// connect time, so it cannot point at loopback/RFC1918/metadata
    /// ranges, unless the server runs with
    /// `--allow-private-embedding-endpoints`.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub embedding_endpoint: ::std::option::Option<::std::string::String>,
    /// Backend model identifier (e.g. "text-embedding-3-small",
    /// "intfloat/multilingual-e5-small"). e5-family models get the
    /// query:/passage: intent prefixes applied automatically by the
    /// openai backend preset.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub embedding_model: ::std::option::Option<UpdateIndexRequestEmbeddingModel>,
    ///New index name.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    /// ENV VAR NAME holding the reranker bearer key, sent as
    /// `Authorization: Bearer <value>`. Never send the key itself. The
    /// same name rules and `--embedding-key-env-allowlist` policy as
    /// `embedding_api_key_env` apply. Requires `reranker_url`. A named
    /// variable that is empty at search time counts as a rerank failure.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub reranker_api_key_env: ::std::option::Option<UpdateIndexRequestRerankerApiKeyEnv>,
    ///Model name sent in the reranker request body. Requires `reranker_url`. At most 256 bytes.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub reranker_model: ::std::option::Option<::std::string::String>,
    /// Per-index cross-encoder reranker, a llama.cpp-compatible
    /// `/v1/rerank` endpoint. When set, searches on this index with
    /// `rerank=true` use it instead of the server-wide `--reranker-url`.
    /// Must be an `http` or `https` URL with a host, at most 2048 bytes.
    /// The URL is operator-provided and is not restricted to public
    /// addresses. Logs show it without credentials, query or fragment.
    /// Set to an empty string to clear the whole
    /// reranker group. Empty (the default) uses the server-wide reranker. Setting any of these
    /// fields needs the admin role.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub reranker_url: ::std::option::Option<::std::string::String>,
}
impl ::std::convert::From<&UpdateIndexRequest> for UpdateIndexRequest {
    fn from(value: &UpdateIndexRequest) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for UpdateIndexRequest {
    fn default() -> Self {
        Self {
            approximate: Default::default(),
            chunker_api_key_env: Default::default(),
            chunker_max_chunks: Default::default(),
            chunker_timeout_ms: Default::default(),
            chunker_url: Default::default(),
            compression: Default::default(),
            description: Default::default(),
            embedding_api_key_env: Default::default(),
            embedding_backend: Default::default(),
            embedding_dimension: Default::default(),
            embedding_endpoint: Default::default(),
            embedding_model: Default::default(),
            name: Default::default(),
            reranker_api_key_env: Default::default(),
            reranker_model: Default::default(),
            reranker_url: Default::default(),
        }
    }
}
///ENV VAR NAME holding the chunker bearer key. Same rules as `reranker_api_key_env`. Requires `chunker_url`.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "ENV VAR NAME holding the chunker bearer key. Same rules as `reranker_api_key_env`. Requires `chunker_url`.",
///  "type": "string",
///  "pattern": "^[A-Z_][A-Z0-9_]{0,127}$"
///}
/// ```
/// </details>
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct UpdateIndexRequestChunkerApiKeyEnv(::std::string::String);
impl ::std::ops::Deref for UpdateIndexRequestChunkerApiKeyEnv {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<UpdateIndexRequestChunkerApiKeyEnv> for ::std::string::String {
    fn from(value: UpdateIndexRequestChunkerApiKeyEnv) -> Self {
        value.0
    }
}
impl ::std::convert::From<&UpdateIndexRequestChunkerApiKeyEnv>
    for UpdateIndexRequestChunkerApiKeyEnv
{
    fn from(value: &UpdateIndexRequestChunkerApiKeyEnv) -> Self {
        value.clone()
    }
}
impl ::std::str::FromStr for UpdateIndexRequestChunkerApiKeyEnv {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
            ::std::sync::LazyLock::new(|| {
                ::regress::Regex::new("^[A-Z_][A-Z0-9_]{0,127}$").unwrap()
            });
        if PATTERN.find(value).is_none() {
            return Err("doesn't match pattern \"^[A-Z_][A-Z0-9_]{0,127}$\"".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for UpdateIndexRequestChunkerApiKeyEnv {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for UpdateIndexRequestChunkerApiKeyEnv {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for UpdateIndexRequestChunkerApiKeyEnv {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for UpdateIndexRequestChunkerApiKeyEnv {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
/// Advisory compression preference for the next compaction. Updating
/// this field does NOT migrate existing on-disk data — it only sets
/// the mode that LiveIndex.Compact will use the next time it runs.
/// To migrate existing data immediately, run `graphann recompact`
/// offline or trigger a manual compaction.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "Advisory compression preference for the next compaction. Updating\nthis field does NOT migrate existing on-disk data — it only sets\nthe mode that LiveIndex.Compact will use the next time it runs.\nTo migrate existing data immediately, run `graphann recompact`\noffline or trigger a manual compaction.\n",
///  "type": "string",
///  "enum": [
///    "",
///    "scalar",
///    "binary",
///    "pq",
///    "recompute"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum UpdateIndexRequestCompression {
    #[serde(rename = "")]
    X,
    #[serde(rename = "scalar")]
    Scalar,
    #[serde(rename = "binary")]
    Binary,
    #[serde(rename = "pq")]
    Pq,
    #[serde(rename = "recompute")]
    Recompute,
}
impl ::std::convert::From<&Self> for UpdateIndexRequestCompression {
    fn from(value: &UpdateIndexRequestCompression) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for UpdateIndexRequestCompression {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::X => f.write_str(""),
            Self::Scalar => f.write_str("scalar"),
            Self::Binary => f.write_str("binary"),
            Self::Pq => f.write_str("pq"),
            Self::Recompute => f.write_str("recompute"),
        }
    }
}
impl ::std::str::FromStr for UpdateIndexRequestCompression {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "" => Ok(Self::X),
            "scalar" => Ok(Self::Scalar),
            "binary" => Ok(Self::Binary),
            "pq" => Ok(Self::Pq),
            "recompute" => Ok(Self::Recompute),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for UpdateIndexRequestCompression {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for UpdateIndexRequestCompression {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for UpdateIndexRequestCompression {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/// ENV VAR NAME holding the backend key -- never send the key
/// itself in this field.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "ENV VAR NAME holding the backend key -- never send the key\nitself in this field.\n",
///  "type": "string",
///  "pattern": "^[A-Z_][A-Z0-9_]{0,127}$"
///}
/// ```
/// </details>
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct UpdateIndexRequestEmbeddingApiKeyEnv(::std::string::String);
impl ::std::ops::Deref for UpdateIndexRequestEmbeddingApiKeyEnv {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<UpdateIndexRequestEmbeddingApiKeyEnv> for ::std::string::String {
    fn from(value: UpdateIndexRequestEmbeddingApiKeyEnv) -> Self {
        value.0
    }
}
impl ::std::convert::From<&UpdateIndexRequestEmbeddingApiKeyEnv>
    for UpdateIndexRequestEmbeddingApiKeyEnv
{
    fn from(value: &UpdateIndexRequestEmbeddingApiKeyEnv) -> Self {
        value.clone()
    }
}
impl ::std::str::FromStr for UpdateIndexRequestEmbeddingApiKeyEnv {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
            ::std::sync::LazyLock::new(|| {
                ::regress::Regex::new("^[A-Z_][A-Z0-9_]{0,127}$").unwrap()
            });
        if PATTERN.find(value).is_none() {
            return Err("doesn't match pattern \"^[A-Z_][A-Z0-9_]{0,127}$\"".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for UpdateIndexRequestEmbeddingApiKeyEnv {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for UpdateIndexRequestEmbeddingApiKeyEnv {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for UpdateIndexRequestEmbeddingApiKeyEnv {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for UpdateIndexRequestEmbeddingApiKeyEnv {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
/// Per-index embedding backend override. Remote backends only --
/// per-index local_onnx instances are deliberately unsupported;
/// use the process embedder for local models. Setting this to ""
/// clears the override back to the process-wide embedder.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "Per-index embedding backend override. Remote backends only --\nper-index local_onnx instances are deliberately unsupported;\nuse the process embedder for local models. Setting this to \"\"\nclears the override back to the process-wide embedder.\n",
///  "type": "string",
///  "enum": [
///    "",
///    "ollama",
///    "openai"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum UpdateIndexRequestEmbeddingBackend {
    #[serde(rename = "")]
    X,
    #[serde(rename = "ollama")]
    Ollama,
    #[serde(rename = "openai")]
    Openai,
}
impl ::std::convert::From<&Self> for UpdateIndexRequestEmbeddingBackend {
    fn from(value: &UpdateIndexRequestEmbeddingBackend) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for UpdateIndexRequestEmbeddingBackend {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::X => f.write_str(""),
            Self::Ollama => f.write_str("ollama"),
            Self::Openai => f.write_str("openai"),
        }
    }
}
impl ::std::str::FromStr for UpdateIndexRequestEmbeddingBackend {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "" => Ok(Self::X),
            "ollama" => Ok(Self::Ollama),
            "openai" => Ok(Self::Openai),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for UpdateIndexRequestEmbeddingBackend {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for UpdateIndexRequestEmbeddingBackend {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for UpdateIndexRequestEmbeddingBackend {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/// Backend model identifier (e.g. "text-embedding-3-small",
/// "intfloat/multilingual-e5-small"). e5-family models get the
/// query:/passage: intent prefixes applied automatically by the
/// openai backend preset.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "Backend model identifier (e.g. \"text-embedding-3-small\",\n\"intfloat/multilingual-e5-small\"). e5-family models get the\nquery:/passage: intent prefixes applied automatically by the\nopenai backend preset.\n",
///  "type": "string",
///  "pattern": "^[A-Za-z0-9._:/\\-]{1,256}$"
///}
/// ```
/// </details>
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct UpdateIndexRequestEmbeddingModel(::std::string::String);
impl ::std::ops::Deref for UpdateIndexRequestEmbeddingModel {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<UpdateIndexRequestEmbeddingModel> for ::std::string::String {
    fn from(value: UpdateIndexRequestEmbeddingModel) -> Self {
        value.0
    }
}
impl ::std::convert::From<&UpdateIndexRequestEmbeddingModel> for UpdateIndexRequestEmbeddingModel {
    fn from(value: &UpdateIndexRequestEmbeddingModel) -> Self {
        value.clone()
    }
}
impl ::std::str::FromStr for UpdateIndexRequestEmbeddingModel {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
            ::std::sync::LazyLock::new(|| {
                ::regress::Regex::new("^[A-Za-z0-9._:/\\-]{1,256}$").unwrap()
            });
        if PATTERN.find(value).is_none() {
            return Err("doesn't match pattern \"^[A-Za-z0-9._:/\\-]{1,256}$\"".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for UpdateIndexRequestEmbeddingModel {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for UpdateIndexRequestEmbeddingModel {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for UpdateIndexRequestEmbeddingModel {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for UpdateIndexRequestEmbeddingModel {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
/// ENV VAR NAME holding the reranker bearer key, sent as
/// `Authorization: Bearer <value>`. Never send the key itself. The
/// same name rules and `--embedding-key-env-allowlist` policy as
/// `embedding_api_key_env` apply. Requires `reranker_url`. A named
/// variable that is empty at search time counts as a rerank failure.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "ENV VAR NAME holding the reranker bearer key, sent as\n`Authorization: Bearer <value>`. Never send the key itself. The\nsame name rules and `--embedding-key-env-allowlist` policy as\n`embedding_api_key_env` apply. Requires `reranker_url`. A named\nvariable that is empty at search time counts as a rerank failure.\n",
///  "type": "string",
///  "pattern": "^[A-Z_][A-Z0-9_]{0,127}$"
///}
/// ```
/// </details>
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct UpdateIndexRequestRerankerApiKeyEnv(::std::string::String);
impl ::std::ops::Deref for UpdateIndexRequestRerankerApiKeyEnv {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<UpdateIndexRequestRerankerApiKeyEnv> for ::std::string::String {
    fn from(value: UpdateIndexRequestRerankerApiKeyEnv) -> Self {
        value.0
    }
}
impl ::std::convert::From<&UpdateIndexRequestRerankerApiKeyEnv>
    for UpdateIndexRequestRerankerApiKeyEnv
{
    fn from(value: &UpdateIndexRequestRerankerApiKeyEnv) -> Self {
        value.clone()
    }
}
impl ::std::str::FromStr for UpdateIndexRequestRerankerApiKeyEnv {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
            ::std::sync::LazyLock::new(|| {
                ::regress::Regex::new("^[A-Z_][A-Z0-9_]{0,127}$").unwrap()
            });
        if PATTERN.find(value).is_none() {
            return Err("doesn't match pattern \"^[A-Z_][A-Z0-9_]{0,127}$\"".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for UpdateIndexRequestRerankerApiKeyEnv {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for UpdateIndexRequestRerankerApiKeyEnv {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for UpdateIndexRequestRerankerApiKeyEnv {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for UpdateIndexRequestRerankerApiKeyEnv {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`UpdateTenantQuotaRequest`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "required": [
///    "max_storage_gb"
///  ],
///  "properties": {
///    "max_storage_gb": {
///      "type": "integer",
///      "minimum": 0.0
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UpdateTenantQuotaRequest {
    pub max_storage_gb: u64,
}
impl ::std::convert::From<&UpdateTenantQuotaRequest> for UpdateTenantQuotaRequest {
    fn from(value: &UpdateTenantQuotaRequest) -> Self {
        value.clone()
    }
}
///`UpsertResourceRequest`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "required": [
///    "text"
///  ],
///  "properties": {
///    "commit_sha": {
///      "type": "string"
///    },
///    "external_id": {
///      "description": "Optional stable external ID (e.g. document UUID). Passed through to chunk metadata.",
///      "type": "string"
///    },
///    "file_path": {
///      "type": "string"
///    },
///    "metadata": {
///      "description": "Optional key/value metadata attached to all chunks.",
///      "type": "object",
///      "additionalProperties": {
///        "type": "string"
///      }
///    },
///    "owner_user_id": {
///      "type": "string"
///    },
///    "repo_id": {
///      "type": "string"
///    },
///    "source_type": {
///      "type": "string"
///    },
///    "text": {
///      "description": "Full text content for this resource version.",
///      "type": "string"
///    },
///    "title": {
///      "type": "string"
///    },
///    "url": {
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UpsertResourceRequest {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub commit_sha: ::std::option::Option<::std::string::String>,
    ///Optional stable external ID (e.g. document UUID). Passed through to chunk metadata.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub external_id: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub file_path: ::std::option::Option<::std::string::String>,
    ///Optional key/value metadata attached to all chunks.
    #[serde(
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    #[serde(deserialize_with = "crate::null::null_as_default")]
    pub metadata: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub owner_user_id: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub repo_id: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub source_type: ::std::option::Option<::std::string::String>,
    ///Full text content for this resource version.
    pub text: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub title: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub url: ::std::option::Option<::std::string::String>,
}
impl ::std::convert::From<&UpsertResourceRequest> for UpsertResourceRequest {
    fn from(value: &UpsertResourceRequest) -> Self {
        value.clone()
    }
}
///`UpsertResourceResponse`
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "type": "object",
///  "properties": {
///    "chunks_added": {
///      "description": "Number of new chunks created.",
///      "type": "integer"
///    },
///    "chunks_tombstoned": {
///      "description": "Number of previously-live chunks now tombstoned (reclaimed at next compaction).",
///      "type": "integer"
///    },
///    "index_id": {
///      "type": "string"
///    },
///    "operation": {
///      "description": "`create` when no prior chunks existed; `update` when old chunks were tombstoned.",
///      "type": "string",
///      "enum": [
///        "create",
///        "update"
///      ]
///    },
///    "resource_id": {
///      "description": "The resource ID that was upserted.",
///      "type": "string"
///    }
///  }
///}
/// ```
/// </details>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UpsertResourceResponse {
    ///Number of new chunks created.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunks_added: ::std::option::Option<i64>,
    ///Number of previously-live chunks now tombstoned (reclaimed at next compaction).
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunks_tombstoned: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub index_id: ::std::option::Option<::std::string::String>,
    ///`create` when no prior chunks existed; `update` when old chunks were tombstoned.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub operation: ::std::option::Option<UpsertResourceResponseOperation>,
    ///The resource ID that was upserted.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub resource_id: ::std::option::Option<::std::string::String>,
}
impl ::std::convert::From<&UpsertResourceResponse> for UpsertResourceResponse {
    fn from(value: &UpsertResourceResponse) -> Self {
        value.clone()
    }
}
impl ::std::default::Default for UpsertResourceResponse {
    fn default() -> Self {
        Self {
            chunks_added: Default::default(),
            chunks_tombstoned: Default::default(),
            index_id: Default::default(),
            operation: Default::default(),
            resource_id: Default::default(),
        }
    }
}
///`create` when no prior chunks existed; `update` when old chunks were tombstoned.
///
/// <details><summary>JSON schema</summary>
///
/// ```json
///{
///  "description": "`create` when no prior chunks existed; `update` when old chunks were tombstoned.",
///  "type": "string",
///  "enum": [
///    "create",
///    "update"
///  ]
///}
/// ```
/// </details>
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum UpsertResourceResponseOperation {
    #[serde(rename = "create")]
    Create,
    #[serde(rename = "update")]
    Update,
}
impl ::std::convert::From<&Self> for UpsertResourceResponseOperation {
    fn from(value: &UpsertResourceResponseOperation) -> Self {
        value.clone()
    }
}
impl ::std::fmt::Display for UpsertResourceResponseOperation {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Create => f.write_str("create"),
            Self::Update => f.write_str("update"),
        }
    }
}
impl ::std::str::FromStr for UpsertResourceResponseOperation {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "create" => Ok(Self::Create),
            "update" => Ok(Self::Update),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for UpsertResourceResponseOperation {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for UpsertResourceResponseOperation {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for UpsertResourceResponseOperation {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/// Generation of default values for serde.
pub mod defaults {
    pub(super) fn default_u64<T, const V: u64>() -> T
    where
        T: ::std::convert::TryFrom<u64>,
        <T as ::std::convert::TryFrom<u64>>::Error: ::std::fmt::Debug,
    {
        T::try_from(V).unwrap()
    }
}
impl ::std::fmt::Debug for CreateApiKeyResponse {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.debug_struct("CreateApiKeyResponse")
            .field("created_at", &self.created_at)
            .field("id", &self.id)
            .field("name", &self.name)
            .field("plaintext", &"<redacted>")
            .field("user_id", &self.user_id)
            .finish()
    }
}
impl ::std::fmt::Debug for LlmSettings {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.debug_struct("LlmSettings")
            .field("api_key", &self.api_key.as_ref().map(|_| "<redacted>"))
            .field("base_url", &self.base_url)
            .field("max_tokens", &self.max_tokens)
            .field("model", &self.model)
            .field("provider", &self.provider)
            .field("temperature", &self.temperature)
            .finish()
    }
}
impl ::std::fmt::Debug for LlmSettingsPatch {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.debug_struct("LlmSettingsPatch")
            .field("api_key", &self.api_key.as_ref().map(|_| "<redacted>"))
            .field("base_url", &self.base_url)
            .field("max_tokens", &self.max_tokens)
            .field("model", &self.model)
            .field("provider", &self.provider)
            .field("temperature", &self.temperature)
            .finish()
    }
}
impl ::std::fmt::Debug for SwitchEmbeddingModelRequest {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.debug_struct("SwitchEmbeddingModelRequest")
            .field("api_key", &self.api_key.as_ref().map(|_| "<redacted>"))
            .field("dimension", &self.dimension)
            .field("embedding_backend", &self.embedding_backend)
            .field("endpoint_override", &self.endpoint_override)
            .field("model", &self.model)
            .finish()
    }
}
