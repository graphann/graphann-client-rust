//! Document ingestion + deletion + listing methods on [`crate::Client`].

use std::time::Duration;

use reqwest::Method;
use serde_json::json;

use crate::client::{path_segment, Client};
use crate::error::Error;
use crate::pagination::{Page, PageStream};
use crate::types::{
    AddDocumentsRequest, AddDocumentsResponse, AdminGcResponse, BulkDeleteByExternalIDsResponse,
    BulkDeleteByExternalIdsRequest, BulkDeleteDocumentsRequest, BulkDeleteResponse, Chunk,
    CleanupOrphansOptions, CleanupOrphansResponse, ClearPendingResponse, DeleteChunksResponse,
    DeleteDocumentResponse, DocumentEntry, GCResponse, GetDocumentResponse, ImportDocumentsRequest,
    ImportDocumentsResponse, ListDocumentsOptions, ListDocumentsPage, ListShardStatus,
    PendingStatus, ProcessPendingResponse,
};

/// Error text of the deprecated [`Client::delete_chunks`].
const DELETE_CHUNKS_REFUSED: &str =
    "delete_chunks cannot delete by integer chunk ID, because the server \
gives the numbers to other chunks after a compaction, a delete or a restart. Use \
delete_chunk_by_uuid with a UUID from AddDocumentsResponse::chunk_ids, or \
bulk_delete_by_external_ids. No request was sent";

impl Client {
    /// `POST /v1/tenants/{tenantID}/indexes/{indexID}/documents`.
    pub async fn add_documents(
        &self,
        index_id: &str,
        req: AddDocumentsRequest,
    ) -> Result<AddDocumentsResponse, Error> {
        let tenant = self.require_tenant()?;
        let path = format!(
            "v1/tenants/{}/indexes/{}/documents",
            path_segment(tenant),
            path_segment(index_id)
        );
        self.request_json(Method::POST, &path, Some(&req)).await
    }

    /// `POST /v1/tenants/{tenantID}/indexes/{indexID}/import`. Returns
    /// immediately — processing happens server-side in the background.
    /// Keep the `external_ids` of the response to find the documents later.
    /// The `document_ids` are numbers of the import queue. Servers before
    /// v4.177.19 do not send `external_ids`.
    pub async fn import_documents(
        &self,
        index_id: &str,
        req: ImportDocumentsRequest,
    ) -> Result<ImportDocumentsResponse, Error> {
        let tenant = self.require_tenant()?;
        let path = format!(
            "v1/tenants/{}/indexes/{}/import",
            path_segment(tenant),
            path_segment(index_id)
        );
        self.request_json(Method::POST, &path, Some(&req)).await
    }

    /// `GET /v1/tenants/{tenantID}/indexes/{indexID}/pending`.
    pub async fn get_pending_status(&self, index_id: &str) -> Result<PendingStatus, Error> {
        let tenant = self.require_tenant()?;
        let path = format!(
            "v1/tenants/{}/indexes/{}/pending",
            path_segment(tenant),
            path_segment(index_id)
        );
        self.request_json(Method::GET, &path, Option::<&()>::None)
            .await
    }

    /// `POST /v1/tenants/{tenantID}/indexes/{indexID}/process`.
    pub async fn process_pending(&self, index_id: &str) -> Result<ProcessPendingResponse, Error> {
        let tenant = self.require_tenant()?;
        let path = format!(
            "v1/tenants/{}/indexes/{}/process",
            path_segment(tenant),
            path_segment(index_id)
        );
        self.request_json(Method::POST, &path, Some(&json!({})))
            .await
    }

    /// `DELETE /v1/tenants/{tenantID}/indexes/{indexID}/pending`.
    pub async fn clear_pending(&self, index_id: &str) -> Result<ClearPendingResponse, Error> {
        let tenant = self.require_tenant()?;
        let path = format!(
            "v1/tenants/{}/indexes/{}/pending",
            path_segment(tenant),
            path_segment(index_id)
        );
        self.request_json(Method::DELETE, &path, Option::<&()>::None)
            .await
    }

    /// `GET /v1/tenants/{tenantID}/indexes/{indexID}/documents/{docID}`.
    ///
    /// The integer document ID is for display. The server returns
    /// [`crate::Error::Conflict`] when several documents have the ID, and
    /// always on an index with more than one shard. Use
    /// [`Client::list_documents_with_prefix`] with the external ID.
    pub async fn get_document(
        &self,
        index_id: &str,
        doc_id: i64,
    ) -> Result<GetDocumentResponse, Error> {
        let tenant = self.require_tenant()?;
        let path = format!(
            "v1/tenants/{}/indexes/{}/documents/{}",
            path_segment(tenant),
            path_segment(index_id),
            doc_id
        );
        self.request_json(Method::GET, &path, Option::<&()>::None)
            .await
    }

    /// `DELETE /v1/tenants/{tenantID}/indexes/{indexID}/documents/{docID}`.
    ///
    /// The integer document ID is for display. The server returns
    /// [`crate::Error::Conflict`] and deletes nothing when several documents
    /// have the ID, and always on an index with more than one shard. Use
    /// [`Client::bulk_delete_by_external_ids`].
    pub async fn delete_document(
        &self,
        index_id: &str,
        doc_id: i64,
    ) -> Result<DeleteDocumentResponse, Error> {
        let tenant = self.require_tenant()?;
        let path = format!(
            "v1/tenants/{}/indexes/{}/documents/{}",
            path_segment(tenant),
            path_segment(index_id),
            doc_id
        );
        self.request_json(Method::DELETE, &path, Option::<&()>::None)
            .await
    }

    /// `DELETE /v1/tenants/{tenantID}/indexes/{indexID}/documents` —
    /// bulk delete by numeric document id. It has the limits of
    /// [`Client::delete_document`] for each ID. Use
    /// [`Client::bulk_delete_by_external_ids`].
    pub async fn bulk_delete_documents(
        &self,
        index_id: &str,
        ids: Vec<i64>,
    ) -> Result<BulkDeleteResponse, Error> {
        let tenant = self.require_tenant()?;
        let path = format!(
            "v1/tenants/{}/indexes/{}/documents",
            path_segment(tenant),
            path_segment(index_id)
        );
        let body = BulkDeleteDocumentsRequest { document_ids: ids };
        self.request_json(Method::DELETE, &path, Some(&body)).await
    }

    /// `DELETE /v1/tenants/{tenantID}/indexes/{indexID}/documents/by-external-id`.
    pub async fn bulk_delete_by_external_ids(
        &self,
        index_id: &str,
        ids: Vec<String>,
    ) -> Result<BulkDeleteByExternalIDsResponse, Error> {
        let tenant = self.require_tenant()?;
        let path = format!(
            "v1/tenants/{}/indexes/{}/documents/by-external-id",
            path_segment(tenant),
            path_segment(index_id)
        );
        let body = BulkDeleteByExternalIdsRequest { external_ids: ids };
        self.request_json(Method::DELETE, &path, Some(&body)).await
    }

    /// `GET /v1/tenants/{tenantID}/indexes/{indexID}/chunks/{chunkID}` —
    /// fetch a single chunk by its numeric id. Use
    /// [`Client::get_chunk_by_uuid`] for the UUID that ingest returns.
    ///
    /// Returns [`crate::Error::NotFound`] when the chunk has been
    /// tombstoned or never existed. The integer ID is for display: the server
    /// gives the number to another chunk after a compaction, a delete or a
    /// restart. It returns [`crate::Error::Conflict`] when two chunks have the
    /// number, and always on an index with more than one shard.
    pub async fn get_chunk(&self, index_id: &str, chunk_id: i64) -> Result<Chunk, Error> {
        let tenant = self.require_tenant()?;
        let path = format!(
            "v1/tenants/{}/indexes/{}/chunks/{}",
            path_segment(tenant),
            path_segment(index_id),
            chunk_id
        );
        self.request_json(Method::GET, &path, Option::<&()>::None)
            .await
    }

    /// [`Client::get_chunk`] for a chunk UUID from
    /// `AddDocumentsResponse::chunk_ids`.
    ///
    /// The `chunk_id` of the response is the integer id. A UUID stops working
    /// when the server compacts the chunk: the call then returns
    /// [`crate::Error::NotFound`]. On a sharded index, servers before
    /// v4.177.19 also return `NotFound` when another node holds the chunk.
    /// Servers before v4.174.24 answer 400 to a UUID. Servers from v4.177.19
    /// ask every replica of an
    /// index with more than one shard, set `external_id`, and answer 503
    /// ([`crate::Error::ServiceUnavailable`], retried) when a replica did not
    /// answer.
    pub async fn get_chunk_by_uuid(
        &self,
        index_id: &str,
        chunk_uuid: &str,
    ) -> Result<Chunk, Error> {
        let tenant = self.require_tenant()?;
        let path = format!(
            "v1/tenants/{}/indexes/{}/chunks/{}",
            path_segment(tenant),
            path_segment(index_id),
            path_segment(chunk_uuid)
        );
        self.request_json(Method::GET, &path, Option::<&()>::None)
            .await
    }

    /// `DELETE /v1/tenants/{tenantID}/indexes/{indexID}/chunks/{chunkUUID}`
    /// — delete the one chunk that has a UUID from
    /// `AddDocumentsResponse::chunk_ids`. The request has no body.
    ///
    /// [`crate::Error::NotFound`] does not mean that the text is deleted: after
    /// compaction a chunk has no UUID (code `chunk_uuid_unknown`), so use
    /// [`Client::bulk_delete_by_external_ids`]. After a retry, it can also mean
    /// that an earlier attempt deleted the chunk. The server returns
    /// [`crate::Error::Conflict`] on an index with more than one shard, and on
    /// an index with replicas when the chunk is only a part of a document. It
    /// answers 503 with `Retry-After` while other writes hold the index; the
    /// client retries. This needs server v4.177.19 or later. An
    /// older server answers 400 and deletes nothing.
    pub async fn delete_chunk_by_uuid(
        &self,
        index_id: &str,
        chunk_uuid: &str,
    ) -> Result<DeleteChunksResponse, Error> {
        let tenant = self.require_tenant()?;
        let path = format!(
            "v1/tenants/{}/indexes/{}/chunks/{}",
            path_segment(tenant),
            path_segment(index_id),
            path_segment(chunk_uuid)
        );
        self.request_json(Method::DELETE, &path, Option::<&()>::None)
            .await
    }

    /// Returns [`crate::Error::Conflict`] and sends no request. Servers from
    /// v4.177.19 refuse every delete by integer chunk ID with 409, and on an
    /// older server the ID can name a chunk of another document.
    #[deprecated(
        since = "0.21.0",
        note = "use delete_chunk_by_uuid with a chunk UUID, or bulk_delete_by_external_ids"
    )]
    pub async fn delete_chunks(
        &self,
        _index_id: &str,
        _chunk_ids: Vec<i64>,
    ) -> Result<DeleteChunksResponse, Error> {
        Err(Error::Conflict(DELETE_CHUNKS_REFUSED.to_string()))
    }

    /// Stream of pages from `GET /v1/tenants/.../indexes/.../documents`.
    ///
    /// Use [`futures::TryStreamExt::try_next`] (or `tokio_stream::StreamExt`) to
    /// drive the stream. Each page contains its items plus a cursor for the
    /// following page; the stream completes once `next_cursor` is absent.
    pub fn list_documents(&self, index_id: &str) -> PageStream<DocumentEntry> {
        self.list_documents_with_options(index_id, ListDocumentsOptions::default())
    }

    /// Same as [`Client::list_documents`] but filters by external-id prefix.
    pub fn list_documents_with_prefix(
        &self,
        index_id: &str,
        prefix: &str,
    ) -> PageStream<DocumentEntry> {
        self.list_documents_with_options(
            index_id,
            ListDocumentsOptions {
                prefix: Some(prefix.to_string()),
                ..Default::default()
            },
        )
    }

    /// Same as [`Client::list_documents`] with the prefix and page size
    /// taken from `opts`.
    ///
    /// On an index with more than one shard, [`Page::shards`] tells whether the
    /// page lacks the documents of a shard. A later page returns them, so a
    /// listing that reaches its end is complete. From the first partial page
    /// on, the stream keeps the returned ids in memory and drops an id that
    /// comes again.
    pub fn list_documents_with_options(
        &self,
        index_id: &str,
        opts: ListDocumentsOptions,
    ) -> PageStream<DocumentEntry> {
        let client = self.clone();
        let index_id = index_id.to_string();

        PageStream::new(move |cursor: Option<String>| {
            let client = client.clone();
            let index_id = index_id.clone();
            let opts = opts.clone();
            async move {
                let tenant =
                    client.config().tenant_id.clone().ok_or_else(|| {
                        Error::Builder("no tenant id configured on client".into())
                    })?;
                let path = documents_path(&tenant, &index_id, &opts, cursor.as_deref());
                let resp: ListDocumentsPage = client
                    .request_json(Method::GET, &path, Option::<&()>::None)
                    .await?;
                let shards = resp.partial.map(|partial| ListShardStatus {
                    partial,
                    shards_total: resp.shards_total.unwrap_or_default(),
                    shards_ok: resp.shards_ok.unwrap_or_default(),
                    degraded_shards: resp.degraded_shards,
                });
                Ok(Page {
                    items: resp.documents,
                    next_cursor: resp.next_cursor.filter(|c| !c.is_empty()),
                    shards,
                })
            }
        })
        .without_repeats(|doc| doc.id.as_deref())
    }

    /// `POST /v1/admin/cleanup-orphans` — admin-only.
    ///
    /// Sweeps stale compaction artifacts (`*.old` / `*.compact` / `*.backup`
    /// / `*.failed`) and pre-reembed snapshots (`*.pre-reembed.<timestamp>`)
    /// from every tenant's data tree.
    ///
    /// `min_age` is the minimum age before an artifact is eligible for
    /// removal. Pass [`Duration::ZERO`] to use the server default (1h). The
    /// server enforces a 5-minute floor — passing a smaller positive value
    /// is rejected with HTTP 400.
    ///
    /// When `dry_run` is `true`, the server enumerates what *would* have
    /// been removed without touching disk. The returned response echoes
    /// the effective `min_age` and `dry_run` so callers can confirm what
    /// happened.
    pub async fn cleanup_orphans(
        &self,
        min_age: Duration,
        dry_run: bool,
    ) -> Result<CleanupOrphansResponse, Error> {
        self.cleanup_orphans_with_options(CleanupOrphansOptions {
            min_age,
            dry_run,
            stale_files: None,
        })
        .await
    }

    /// [`Client::cleanup_orphans`] with the `stale_files` switch. When the
    /// stale-file sweep runs, the response carries `stale_files`.
    pub async fn cleanup_orphans_with_options(
        &self,
        opts: CleanupOrphansOptions,
    ) -> Result<CleanupOrphansResponse, Error> {
        let mut path = String::from("v1/admin/cleanup-orphans");
        let mut sep = '?';
        if !opts.min_age.is_zero() {
            path.push_str(&format!("{sep}min_age={}", format_duration(opts.min_age)));
            sep = '&';
        }
        if opts.dry_run {
            path.push_str(&format!("{sep}dry_run=true"));
            sep = '&';
        }
        if let Some(stale) = opts.stale_files {
            path.push_str(&format!("{sep}stale_files={stale}"));
        }
        self.request_json(Method::POST, &path, Some(&json!({})))
            .await
    }

    /// `POST /v1/tenants/{tenantID}/indexes/{indexID}/gc` — sweeps every
    /// document whose sidecar `expires_at` has passed and returns the count
    /// reclaimed. Idempotent — calling twice in a row returns 0 the second
    /// time.
    pub async fn run_index_gc(&self, index_id: &str) -> Result<GCResponse, Error> {
        let tenant = self.require_tenant()?;
        let path = format!(
            "v1/tenants/{}/indexes/{}/gc",
            path_segment(tenant),
            path_segment(index_id)
        );
        self.request_json(Method::POST, &path, Some(&json!({})))
            .await
    }

    /// `POST /v1/admin/gc` — sweep expired documents across every loaded
    /// index in one shot. Admin-only.
    pub async fn run_admin_gc(&self) -> Result<AdminGcResponse, Error> {
        self.request_json(Method::POST, "v1/admin/gc", Some(&json!({})))
            .await
    }
}

// Kept synchronous: the query serializer is not `Send`, so it must not live
// across the page-fetch await.
fn documents_path(
    tenant: &str,
    index_id: &str,
    opts: &ListDocumentsOptions,
    cursor: Option<&str>,
) -> String {
    let mut query = url::form_urlencoded::Serializer::new(String::new());
    if let Some(prefix) = opts.prefix.as_deref().filter(|p| !p.is_empty()) {
        query.append_pair("prefix", prefix);
    }
    if let Some(cursor) = cursor {
        query.append_pair("cursor", cursor);
    }
    if let Some(limit) = opts.limit {
        query.append_pair("limit", &limit.to_string());
    }
    let query = query.finish();
    let mut path = format!(
        "v1/tenants/{}/indexes/{}/documents",
        path_segment(tenant),
        path_segment(index_id)
    );
    if !query.is_empty() {
        path.push('?');
        path.push_str(&query);
    }
    path
}

/// Formats a [`Duration`] as a Go-style duration string the GraphANN
/// server understands (e.g. `"1h"`, `"24h0m0s"`, `"30m"`, `"500ms"`).
///
/// Mirrors Go's `time.Duration.String` output for the unit boundaries the
/// server cares about. Sub-second precision is emitted as plain
/// `"<n>ms"` / `"<n>µs"` / `"<n>ns"` to keep parsing trivial server-side.
fn format_duration(d: Duration) -> String {
    let total_nanos = d.as_nanos();
    if total_nanos == 0 {
        return "0s".to_string();
    }
    if total_nanos % 1_000 != 0 {
        // sub-microsecond precision; drop straight to nanoseconds.
        return format!("{}ns", total_nanos);
    }
    let total_micros = total_nanos / 1_000;
    if total_micros % 1_000 != 0 {
        return format!("{}µs", total_micros);
    }
    let total_millis = d.as_millis();
    if total_millis % 1_000 != 0 {
        return format!("{}ms", total_millis);
    }
    let total_secs = d.as_secs();
    let h = total_secs / 3_600;
    let m = (total_secs % 3_600) / 60;
    let s = total_secs % 60;
    if h > 0 {
        format!("{}h{}m{}s", h, m, s)
    } else if m > 0 {
        format!("{}m{}s", m, s)
    } else {
        format!("{}s", s)
    }
}

#[cfg(test)]
mod duration_format_tests {
    use super::format_duration;
    use std::time::Duration;

    #[test]
    fn one_hour() {
        assert_eq!(format_duration(Duration::from_secs(3600)), "1h0m0s");
    }

    #[test]
    fn twenty_four_hours() {
        assert_eq!(format_duration(Duration::from_secs(24 * 3600)), "24h0m0s");
    }

    #[test]
    fn thirty_minutes() {
        assert_eq!(format_duration(Duration::from_secs(30 * 60)), "30m0s");
    }

    #[test]
    fn five_minutes() {
        assert_eq!(format_duration(Duration::from_secs(5 * 60)), "5m0s");
    }

    #[test]
    fn five_hundred_ms() {
        assert_eq!(format_duration(Duration::from_millis(500)), "500ms");
    }

    #[test]
    fn zero() {
        assert_eq!(format_duration(Duration::ZERO), "0s");
    }
}
