//! Index-management methods on [`crate::Client`].
//!
//! Index ids are tenant-scoped. The methods here pick up the tenant from
//! the [`crate::ClientBuilder`]; alternative tenants must be supplied via
//! the explicit `*_in_tenant` variants.

use reqwest::Method;
use serde_json::json;

use crate::client::{path_segment, Client};
use crate::error::Error;
use crate::types::{
    CompactAllResponse, CreateIndexRequest, FlushResponse, Index, IndexStatus, ListIndexesResponse,
    LiveIndexStats, RebuildGraphResponse, UpdateIndexRequest, UpsertResourceRequest,
    UpsertResourceResponse,
};

impl Client {
    /// `GET /v1/tenants/{tenantID}/indexes` (uses default tenant).
    pub async fn list_indexes(&self) -> Result<ListIndexesResponse, Error> {
        let tenant = self.require_tenant()?;
        self.list_indexes_in_tenant(tenant).await
    }

    /// `GET /v1/tenants/{tenantID}/indexes` for an explicit tenant id.
    pub async fn list_indexes_in_tenant(
        &self,
        tenant_id: &str,
    ) -> Result<ListIndexesResponse, Error> {
        let path = format!("v1/tenants/{}/indexes", path_segment(tenant_id));
        self.request_json(Method::GET, &path, Option::<&()>::None)
            .await
    }

    /// `POST /v1/tenants/{tenantID}/indexes`.
    pub async fn create_index(&self, req: CreateIndexRequest) -> Result<Index, Error> {
        let tenant = self.require_tenant()?;
        let path = format!("v1/tenants/{}/indexes", path_segment(tenant));
        self.request_json(Method::POST, &path, Some(&req)).await
    }

    /// `GET /v1/tenants/{tenantID}/indexes/{indexID}`.
    pub async fn get_index(&self, index_id: &str) -> Result<Index, Error> {
        let tenant = self.require_tenant()?;
        let path = format!(
            "v1/tenants/{}/indexes/{}",
            path_segment(tenant),
            path_segment(index_id)
        );
        self.request_json(Method::GET, &path, Option::<&()>::None)
            .await
    }

    /// `DELETE /v1/tenants/{tenantID}/indexes/{indexID}`.
    pub async fn delete_index(&self, index_id: &str) -> Result<(), Error> {
        let tenant = self.require_tenant()?;
        let path = format!(
            "v1/tenants/{}/indexes/{}",
            path_segment(tenant),
            path_segment(index_id)
        );
        self.request_empty(Method::DELETE, &path, Option::<&()>::None)
            .await
    }

    /// `PATCH /v1/tenants/{tenantID}/indexes/{indexID}`.
    pub async fn update_index(
        &self,
        index_id: &str,
        req: UpdateIndexRequest,
    ) -> Result<Index, Error> {
        let tenant = self.require_tenant()?;
        let path = format!(
            "v1/tenants/{}/indexes/{}",
            path_segment(tenant),
            path_segment(index_id)
        );
        self.request_json(Method::PATCH, &path, Some(&req)).await
    }

    /// `GET /v1/tenants/{tenantID}/indexes/{indexID}/status`.
    pub async fn get_index_status(&self, index_id: &str) -> Result<IndexStatus, Error> {
        let tenant = self.require_tenant()?;
        let path = format!(
            "v1/tenants/{}/indexes/{}/status",
            path_segment(tenant),
            path_segment(index_id)
        );
        self.request_json(Method::GET, &path, Option::<&()>::None)
            .await
    }

    /// `GET /v1/tenants/{tenantID}/indexes/{indexID}/live-stats`.
    pub async fn get_live_stats(&self, index_id: &str) -> Result<LiveIndexStats, Error> {
        let tenant = self.require_tenant()?;
        let path = format!(
            "v1/tenants/{}/indexes/{}/live-stats",
            path_segment(tenant),
            path_segment(index_id)
        );
        self.request_json(Method::GET, &path, Option::<&()>::None)
            .await
    }

    /// `POST /v1/tenants/{tenantID}/indexes/{indexID}/clear`.
    pub async fn clear_index(&self, index_id: &str) -> Result<serde_json::Value, Error> {
        let tenant = self.require_tenant()?;
        let path = format!(
            "v1/tenants/{}/indexes/{}/clear",
            path_segment(tenant),
            path_segment(index_id)
        );
        self.request_json::<serde_json::Value, _>(Method::POST, &path, Some(&json!({})))
            .await
    }

    /// `POST /v1/tenants/{tenantID}/indexes/{indexID}/compact`.
    ///
    /// Returns [`crate::error::Error::Conflict`] (HTTP 409) when a compaction
    /// job is already running. Callers should retry after a back-off.
    pub async fn compact_index(&self, index_id: &str) -> Result<serde_json::Value, Error> {
        let tenant = self.require_tenant()?;
        let path = format!(
            "v1/tenants/{}/indexes/{}/compact",
            path_segment(tenant),
            path_segment(index_id)
        );
        self.request_json::<serde_json::Value, _>(Method::POST, &path, Some(&json!({})))
            .await
    }

    /// `POST /v1/tenants/{tenantID}/indexes/compact-all`.
    ///
    /// Queues a compaction for every index in the tenant and returns HTTP
    /// 202 immediately — the work happens in the background. Indexes that
    /// cannot be compacted right now (for example one already compacting)
    /// are reported in [`CompactAllResponse::skipped`] with a reason rather
    /// than failing the whole call.
    pub async fn compact_all_indexes(&self) -> Result<CompactAllResponse, Error> {
        let tenant = self.require_tenant()?;
        let path = format!("v1/tenants/{}/indexes/compact-all", path_segment(tenant));
        self.request_json(Method::POST, &path, Some(&json!({})))
            .await
    }

    /// `POST /v1/tenants/{tenantID}/indexes/{indexID}/flush`.
    ///
    /// Persists the live index's in-memory delta. Pairs with the
    /// `defer_save` / `bulk` ingest options on
    /// [`crate::AddDocumentsRequest`]: any pending bulk-deferred HNSW
    /// graph is built once — concurrently — inside the flush and
    /// persisted in the same call. Safe to call on a clean index
    /// (no-op-ish rewrite). The handler reads no body; the SDK sends
    /// `{}` because the server requires `Content-Type: application/json`
    /// on every POST.
    pub async fn flush_index(&self, index_id: &str) -> Result<FlushResponse, Error> {
        let tenant = self.require_tenant()?;
        let path = format!(
            "v1/tenants/{}/indexes/{}/flush",
            path_segment(tenant),
            path_segment(index_id)
        );
        self.request_json(Method::POST, &path, Some(&json!({})))
            .await
    }

    /// `POST /v1/tenants/{tenantID}/indexes/{indexID}/rebuild-graph`.
    ///
    /// In-place delta-HNSW rebuild — a migration endpoint for indexes
    /// ingested before the 2026-06 neighbor-selection fix, whose delta
    /// graphs may be fragmented (reduced recall). Returns
    /// [`crate::error::Error::Conflict`] (HTTP 409) while a compaction
    /// is in progress; retry after a back-off.
    pub async fn rebuild_graph(&self, index_id: &str) -> Result<RebuildGraphResponse, Error> {
        let tenant = self.require_tenant()?;
        let path = format!(
            "v1/tenants/{}/indexes/{}/rebuild-graph",
            path_segment(tenant),
            path_segment(index_id)
        );
        self.request_json(Method::POST, &path, Some(&json!({})))
            .await
    }

    /// `PUT /v1/tenants/{tenantID}/indexes/{indexID}/resources/{resourceID}`.
    ///
    /// Atomically creates or replaces a named resource: parses the text,
    /// chunks it, embeds it, and swaps any prior chunks for this resource in
    /// one request. Returns [`UpsertResourceResponse`] indicating whether the
    /// call was a `"create"` or an `"update"`.
    pub async fn upsert_resource(
        &self,
        index_id: &str,
        resource_id: &str,
        req: UpsertResourceRequest,
    ) -> Result<UpsertResourceResponse, Error> {
        let tenant = self.require_tenant()?;
        let path = format!(
            "v1/tenants/{}/indexes/{}/resources/{}",
            path_segment(tenant),
            path_segment(index_id),
            path_segment(resource_id)
        );
        self.request_json(Method::PUT, &path, Some(&req)).await
    }
}
