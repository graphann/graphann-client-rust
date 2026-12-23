//! Public request and response types.
//!
//! Every wire type is **generated from the OpenAPI spec** and lives in
//! [`crate::generated`]. This module is a thin, hand-maintained facade over
//! it that:
//!
//! 1. re-exports the generated types as the crate's public surface, and
//! 2. keeps the small number of SDK-only types that have no server-side
//!    counterpart (see [`VersionInfo`], [`ListJobsFilter`], [`ListAllBackupsOptions`], [`CleanupOrphansOptions`], [`ListDocumentsOptions`], [`JsonValue`]).
//!
//! Do not add wire types here. Add them to `api/openapi/spec.yaml` and run
//! `cargo run -p graphann-codegen`.
//!
//! # Legacy aliases
//!
//! Several types were named differently before the SDK was generated. The
//! old names remain available as deprecated aliases so existing code keeps
//! compiling; they resolve to the generated type, whose *shape* follows the
//! server. See the crate CHANGELOG for the field-level differences.

use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------
// Generated wire types (canonical names).
//
// Enumerated rather than glob-imported: `crate::generated` also defines
// `ApiError` / `ApiErrorCode` / `ErrorEnvelope`, which would collide with
// the hand-written error types re-exported from `crate::error`.
// ---------------------------------------------------------------------
pub use crate::generated::{
    AddDocumentsRequest, AddDocumentsResponse, AdminBackupList, AdminBackupRow,
    AdminCleanupResponse, AdminGcResponse, ApiKeyListItem, ApiKeyStatusResponse,
    ApiKeyStatusTenantRow, BackupChunkInfo, BackupManifest, BackupMeta, BackupScheduleStatus,
    BackupSummary, BatchSearchRequest, BatchSearchResponse, BatchSearchResult,
    BulkDeleteByExternalIDsRequest, BulkDeleteByExternalIDsResponse, BulkDeleteDocumentsRequest,
    BulkDeleteDocumentsResponse, ChunkResponse, Citation, CleanupStaleFiles, ClearPendingResponse,
    ClearPendingResponseStatus, ClearResponse, ClearResponseStatus, ClusterHealthResponse,
    ClusterHealthResponseStatus, ClusterIndexCounts, ClusterJobs, ClusterJobsJobsItem,
    ClusterNodeView, ClusterNodeViewState, ClusterShardView, CompactAllResponse, CompactAllSkipped,
    CompactResponse, CompactResponseStatus, Compression, ContextBudget, ContextInfo,
    ContextInfoTokenCountSource, CreateApiKeyRequest, CreateApiKeyRequestRole,
    CreateApiKeyResponse, CreateBackupResponse, CreateIndexRequest, CreateTenantRequest,
    DeleteBackupResponse, DeleteBackupResponseStatus, DeleteChunksRequest, DeleteChunksResponse,
    DeleteDocumentResponse, DeleteTenantResponse, Document, EmbedSpaceAdminResponse,
    EmbedSpaceAdminResponsePolicy, EmbedSpaceIndexRow, EmbedSpaceIndexRowState,
    ExternalChunkerRequest, ExternalChunkerResponse, ExternalChunkerResponseChunksItem,
    FlushIndexResponse, GcResponse, GetDocumentChunk, GetDocumentResponse, HealthResponse,
    HealthResponseStatus, ImportDocumentsRequest, ImportDocumentsResponse,
    ImportDocumentsResponseStatus, IndexInfo, IndexInfoStatus, IndexStatusResponse,
    IndexStatusResponseEmbedSpacePolicy, IndexStatusResponseEmbedSpaceState,
    IndexStatusResponseStatus, Job, JobKind, JobListResponse, JobProgress, JobStatus,
    LicenseAuditEvent, LicenseEntitlements, LicenseStatus, LicenseStatusState, ListApiKeysResponse,
    ListBackupsResponse, ListClusterNodesResponse, ListClusterShardsResponse, ListDocumentEntry,
    ListDocumentsResponse, ListIndexesResponse, ListShardStatus, ListTenantsResponse,
    LiveStatsResponse, LlmSettings, LlmSettingsPatch, LlmSettingsPatchProvider,
    LlmSettingsProvider, MultiSearchRequest, MultiSearchResponse, MultiSearchResult,
    OrgIndexListResponse, PendingStatusResponse, ProcessPendingResponse, ReadyResponse,
    ReadyResponseStatus, RebuildGraphResponse, RecencyBoost, RelatedHop, RestoreBackupRequest,
    RestoreBackupResponse, RestoreBackupResponseLaterDeletes, RestoreBackupResponseStatus,
    SearchFilter, SearchRequest, SearchRequestGroupBy, SearchRequestMinScoreOn, SearchResponse,
    SearchResult, SearchResultMetadata, SharedIndexListResponse, SwitchEmbeddingModelRequest,
    SwitchEmbeddingModelRequestEmbeddingBackend, SwitchEmbeddingModelRequestModel,
    SwitchEmbeddingModelResponse, SwitchEmbeddingModelResponseStatus, SyncDocumentInput,
    SyncDocumentsRequest, SyncDocumentsRequestSourceType, SyncDocumentsRequestUserId,
    SyncDocumentsResponse, SyncDocumentsResponseIndexType, TenantDetailResponse, TenantListEntry,
    TenantQuotaResponse, TenantResponse, UpdateIndexRequest, UpdateIndexRequestCompression,
    UpdateIndexRequestEmbeddingApiKeyEnv, UpdateIndexRequestEmbeddingBackend,
    UpdateIndexRequestEmbeddingModel, UpdateTenantQuotaRequest, UpsertResourceRequest,
    UpsertResourceResponse, UpsertResourceResponseOperation,
};

// ---------------------------------------------------------------------
// Hand-written `Default`: the generated struct has a required `name`, so
// typify emits none. Build with `..Default::default()` so that a field the
// server adds later does not break the literal.
// ---------------------------------------------------------------------

// The struct is generated, so the derive cannot go on it.
#[allow(clippy::derivable_impls)]
impl Default for CreateIndexRequest {
    fn default() -> Self {
        Self {
            name: String::new(),
            approximate: None,
            chunk_overlap: None,
            chunk_size: None,
            chunker_api_key_env: None,
            chunker_max_chunks: None,
            chunker_timeout_ms: None,
            chunker_url: None,
            compression: None,
            description: None,
            id: None,
            reranker_api_key_env: None,
            reranker_model: None,
            reranker_url: None,
        }
    }
}

// ---------------------------------------------------------------------
// Legacy aliases — pre-generation names kept for source compatibility.
// ---------------------------------------------------------------------

/// Legacy alias for [`HealthResponse`].
pub type Health = HealthResponse;
/// Legacy alias for [`ReadyResponse`].
pub type Ready = ReadyResponse;
/// Legacy alias for [`IndexInfo`].
pub type Index = IndexInfo;
/// Legacy alias for [`IndexStatusResponse`].
pub type IndexStatus = IndexStatusResponse;
/// Legacy alias for [`LiveStatsResponse`].
pub type LiveIndexStats = LiveStatsResponse;
/// Legacy alias for [`FlushIndexResponse`].
pub type FlushResponse = FlushIndexResponse;
/// Legacy alias for [`PendingStatusResponse`].
pub type PendingStatus = PendingStatusResponse;
/// Legacy alias for [`ChunkResponse`].
pub type Chunk = ChunkResponse;
/// Legacy alias for [`DeleteChunksResponse`].
///
/// The pre-generation SDK had a separate `DeleteChunkResponse`; the server
/// returns one shape for both the single- and multi-chunk deletes.
pub type DeleteChunkResponse = DeleteChunksResponse;
/// Legacy alias for [`ListDocumentEntry`].
pub type DocumentEntry = ListDocumentEntry;
/// Legacy alias for [`ListDocumentsResponse`].
pub type ListDocumentsPage = ListDocumentsResponse;
/// Legacy alias for [`BulkDeleteDocumentsResponse`].
pub type BulkDeleteResponse = BulkDeleteDocumentsResponse;
/// Legacy alias for [`BulkDeleteByExternalIDsRequest`].
pub type BulkDeleteByExternalIdsRequest = BulkDeleteByExternalIDsRequest;
/// Legacy alias for [`AdminCleanupResponse`].
pub type CleanupOrphansResponse = AdminCleanupResponse;
/// Legacy alias for [`GcResponse`].
#[allow(clippy::upper_case_acronyms)]
pub type GCResponse = GcResponse;
/// Legacy alias for [`JobListResponse`].
pub type ListJobsResponse = JobListResponse;
/// Legacy alias for [`ClusterNodeView`].
pub type ClusterNode = ClusterNodeView;
/// Alias for [`ClusterJobs`]: the body of `GET /v1/jobs?scope=cluster`.
pub type ClusterJobsResponse = ClusterJobs;
/// Legacy alias for [`ClusterShardView`].
pub type ClusterShard = ClusterShardView;
/// Legacy alias for [`ListClusterNodesResponse`].
pub type ClusterNodesResponse = ListClusterNodesResponse;
/// Legacy alias for [`ListClusterShardsResponse`].
pub type ClusterShardsResponse = ListClusterShardsResponse;
/// Legacy alias for [`ClusterHealthResponse`].
pub type ClusterHealth = ClusterHealthResponse;
/// Legacy alias for [`ApiKeyListItem`].
pub type ApiKey = ApiKeyListItem;
/// Legacy alias for [`OrgIndexListResponse`].
pub type ListUserIndexesResponse = OrgIndexListResponse;
/// Legacy alias for [`SharedIndexListResponse`].
pub type ListSharedIndexesResponse = SharedIndexListResponse;
/// Legacy alias for [`SyncDocumentInput`].
pub type SyncDocument = SyncDocumentInput;
/// Legacy alias for [`TenantDetailResponse`], the shape returned by
/// `GET /v1/tenants/{tenantID}`.
///
/// Note that `create_tenant` returns [`TenantResponse`], which is a
/// *different* generated type — the server does not return the same body
/// for create and get.
pub type Tenant = TenantDetailResponse;

// ---------------------------------------------------------------------
// SDK-only types — no server-side schema, so not generated.
// ---------------------------------------------------------------------

/// Generic JSON value alias. Used wherever the server returns
/// caller-defined metadata.
pub type JsonValue = serde_json::Value;

/// Build/version banner. The HTTP server does NOT expose `/version`; this
/// struct exists so downstream code can plumb the SDK's compiled version
/// into observability stacks.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionInfo {
    /// SDK version (compile-time).
    pub sdk_version: String,
    /// Server-reported version string when discoverable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub server_version: Option<String>,
}

/// Query options for [`crate::Client::list_documents_with_options`].
///
/// The page cursor is managed by the returned stream.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListDocumentsOptions {
    /// External-id prefix to match; empty or absent matches every document.
    pub prefix: Option<String>,
    /// Page size. The server defaults it to 100 and caps it at 1000.
    pub limit: Option<u32>,
}

/// Query options for [`crate::Client::cleanup_orphans_with_options`].
///
/// Serialised into the query string, not a request body.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CleanupOrphansOptions {
    /// Minimum age before an orphan is eligible; zero uses the server default (1h).
    pub min_age: std::time::Duration,
    /// Report what would be removed without touching disk.
    pub dry_run: bool,
    /// Switch the stale `.part` / temporary file sweep on or off for this
    /// call. `None` leaves it to the server, which runs the sweep unless
    /// `GRAPHANN_SWEEP_STALE_FILES` turns it off.
    pub stale_files: Option<bool>,
}

/// Query options for [`crate::Client::list_all_backups`].
///
/// Serialised into the query string, not a request body.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListAllBackupsOptions {
    /// Restrict the listing to one tenant.
    pub tenant_id: Option<String>,
    /// Restrict the listing to one source index.
    pub index_id: Option<String>,
    /// Page size, 1 to 1000. The server defaults it when absent.
    pub limit: Option<u32>,
    /// `next_cursor` from the previous page; omit for the first page.
    pub cursor: Option<String>,
}

/// Filter for the cluster-wide job list.
///
/// It has no cursor: the server refuses one with `scope=cluster`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ListClusterJobsFilter {
    /// Filter by job status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<JobStatus>,
    /// Page size.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// Filter for listing jobs.
///
/// Serialised into the query string, not a request body — the server has no
/// schema for it, so it is not generated.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ListJobsFilter {
    /// Filter by job status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<JobStatus>,
    /// Pagination cursor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Page size.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}
