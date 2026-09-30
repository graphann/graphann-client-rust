//! Coverage for the routes, fields and enum values added when the SDK was
//! re-synced with the server: tenant quota, admin api-key status, admin
//! backup listing and schedule status, plus the request/response fields and
//! typed responses that had drifted from the spec.

mod common;

use futures::TryStreamExt;
use graphann::{
    AddDocumentsRequest, AdminBackupList, ApiError, CreateApiKeyRequest, CreateApiKeyRequestRole,
    CreateIndexRequest, EmbedSpaceIndexRowState, Error, ErrorCode,
    IndexStatusResponseEmbedSpaceState, ListAllBackupsOptions, ListDocumentsOptions,
    RestoreBackupRequest, SearchRequest, SearchRequestGroupBy, UpdateTenantQuotaRequest,
};
use serde_json::json;
use wiremock::matchers::{body_json, body_partial_json, method, path, query_param};
use wiremock::{Mock, ResponseTemplate};

use common::fixture;

// --- tenant quota ------------------------------------------------------------

#[tokio::test]
async fn get_tenant_quota_round_trip() {
    let (server, client) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/v1/tenants/t_other/quota"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "max_storage_gb": 50,
            "used_storage_gb": 1.25
        })))
        .mount(&server)
        .await;

    let quota = client.get_tenant_quota("t_other").await.unwrap();
    assert_eq!(quota.max_storage_gb, 50);
    assert_eq!(quota.used_storage_gb, 1.25);
}

#[tokio::test]
async fn update_tenant_quota_puts_body() {
    let (server, client) = fixture().await;
    Mock::given(method("PUT"))
        .and(path("/v1/tenants/t_test/quota"))
        .and(body_json(json!({"max_storage_gb": 0})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "max_storage_gb": 0,
            "used_storage_gb": 3.0
        })))
        .mount(&server)
        .await;

    let quota = client
        .update_tenant_quota("t_test", UpdateTenantQuotaRequest { max_storage_gb: 0 })
        .await
        .unwrap();
    assert_eq!(quota.max_storage_gb, 0);
}

#[tokio::test]
async fn update_tenant_quota_without_admin_token_is_authorization_error() {
    let (server, client) = fixture().await;
    Mock::given(method("PUT"))
        .and(path("/v1/tenants/t_test/quota"))
        .respond_with(ResponseTemplate::new(403).set_body_json(json!({
            "error": {"code": "forbidden", "message": "admin token required"}
        })))
        .mount(&server)
        .await;

    let err = client
        .update_tenant_quota("t_test", UpdateTenantQuotaRequest { max_storage_gb: 5 })
        .await
        .unwrap_err();
    assert!(matches!(err, Error::Authorization(_)), "got {err:?}");
}

// --- admin: api-key status, backups -----------------------------------------

#[tokio::test]
async fn get_api_key_status_round_trip() {
    let (server, client) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/v1/admin/api-key-status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "tenants": [
                {"tenant_id": "t_a", "tenant_name": "a", "active_keys": 2, "locked": true},
                {"tenant_id": "t_b", "tenant_name": "b", "active_keys": 0, "locked": false}
            ],
            "strict_auth": true,
            "admin_token_configured": true,
            "metrics_public": false,
            "tenant_key_enforcement": true
        })))
        .mount(&server)
        .await;

    let status = client.get_api_key_status().await.unwrap();
    assert_eq!(status.tenants.len(), 2);
    assert_eq!(status.tenants[0].active_keys, 2);
    assert!(status.tenants[0].locked);
    assert!(status.strict_auth);
    assert!(status.admin_token_configured);
    assert!(!status.metrics_public);
    assert!(status.tenant_key_enforcement);
}

fn backup_row(id: &str) -> serde_json::Value {
    json!({
        "id": id,
        "tenant_id": "t_a",
        "tenant_name": "a",
        "index_id": "i_1",
        "index_name": "docs",
        "created_at": "2026-08-01T10:00:00Z",
        "total_size": 4096,
        "num_chunks": 12
    })
}

#[tokio::test]
async fn list_all_backups_sends_filters_and_cursor() {
    let (server, client) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/v1/admin/backups"))
        .and(query_param("tenant_id", "t_a"))
        .and(query_param("index_id", "i_1"))
        .and(query_param("limit", "2"))
        .and(query_param("cursor", "abc/def=="))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "backups": [backup_row("t_a/b_1"), backup_row("t_a/b_2")],
            "next_cursor": "next-token",
            "total": 5
        })))
        .mount(&server)
        .await;

    let page: AdminBackupList = client
        .list_all_backups(ListAllBackupsOptions {
            tenant_id: Some("t_a".into()),
            index_id: Some("i_1".into()),
            limit: Some(2),
            cursor: Some("abc/def==".into()),
        })
        .await
        .unwrap();
    assert_eq!(page.backups.len(), 2);
    assert_eq!(page.backups[0].id, "t_a/b_1");
    assert_eq!(page.backups[0].index_name, "docs");
    assert_eq!(page.backups[0].num_chunks, 12);
    assert_eq!(page.next_cursor, "next-token");
    assert_eq!(page.total, 5);
}

#[tokio::test]
async fn list_all_backups_omits_unset_options_and_ends_with_empty_cursor() {
    let (server, client) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/v1/admin/backups"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "backups": [],
            "next_cursor": "",
            "total": 0
        })))
        .mount(&server)
        .await;

    let page = client
        .list_all_backups(ListAllBackupsOptions::default())
        .await
        .unwrap();
    assert!(page.backups.is_empty());
    assert!(page.next_cursor.is_empty());
    let req = &server.received_requests().await.unwrap()[0];
    assert!(
        req.url.query().is_none(),
        "no options means no query string"
    );
}

#[tokio::test]
async fn list_all_backups_bad_limit_is_server_error() {
    let (server, client) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/v1/admin/backups"))
        .respond_with(ResponseTemplate::new(400).set_body_json(json!({
            "error": {"code": "bad_request", "message": "limit must be an integer between 1 and 1000"}
        })))
        .mount(&server)
        .await;

    let err = client
        .list_all_backups(ListAllBackupsOptions {
            limit: Some(0),
            ..Default::default()
        })
        .await
        .unwrap_err();
    assert!(
        matches!(err, Error::Server { status: 400, .. }),
        "got {err:?}"
    );
}

#[tokio::test]
async fn get_backup_status_round_trip() {
    let (server, client) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/v1/admin/backups/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "enabled": true,
            "schedule": "0 3 * * *",
            "interval_seconds": 86400,
            "next_run": "2026-08-02T03:00:00Z",
            "last_run": "2026-08-01T03:00:00Z",
            "last_success": "2026-08-01T03:00:00Z",
            "last_run_ok": true,
            "runs_ok": 7,
            "runs_failed": 1,
            "keep": 14
        })))
        .mount(&server)
        .await;

    let status = client.get_backup_status().await.unwrap();
    assert!(status.enabled);
    assert_eq!(status.schedule.as_deref(), Some("0 3 * * *"));
    assert_eq!(status.interval_seconds, Some(86400));
    assert_eq!(status.last_run_ok, Some(true));
    assert!(status.next_run.is_some() && status.last_success.is_some());
    assert_eq!(
        (status.runs_ok, status.runs_failed, status.keep),
        (7, 1, 14)
    );
}

#[tokio::test]
async fn get_backup_status_disabled_omits_optional_fields() {
    let (server, client) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/v1/admin/backups/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "enabled": false, "runs_ok": 0, "runs_failed": 0, "keep": 0
        })))
        .mount(&server)
        .await;

    let status = client.get_backup_status().await.unwrap();
    assert!(!status.enabled);
    assert!(status.schedule.is_none() && status.next_run.is_none());
}

// --- new request fields ------------------------------------------------------

#[tokio::test]
async fn create_index_sends_chunk_config_and_decodes_it() {
    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/indexes"))
        .and(body_partial_json(
            json!({"chunk_size": 256, "chunk_overlap": 32}),
        ))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "id": "i_c", "chunk_size": 256, "chunk_overlap": 32
        })))
        .mount(&server)
        .await;

    let idx = client
        .create_index(CreateIndexRequest {
            name: "chunky".into(),
            chunk_size: Some(256),
            chunk_overlap: Some(32),
            approximate: None,
            compression: None,
            description: None,
            id: None,
        })
        .await
        .unwrap();
    assert_eq!(idx.chunk_size, Some(256));
    assert_eq!(idx.chunk_overlap, Some(32));
}

#[test]
fn search_request_serialises_group_by_and_max_per_doc() {
    let req = SearchRequest {
        query: Some("q".into()),
        group_by: Some(SearchRequestGroupBy::Document),
        max_per_doc: std::num::NonZeroU64::new(2),
        ..Default::default()
    };
    let v = serde_json::to_value(&req).unwrap();
    assert_eq!(v["group_by"], "document");
    assert_eq!(v["max_per_doc"], 2);

    let plain = serde_json::to_value(SearchRequest::default()).unwrap();
    assert!(plain.get("group_by").is_none() && plain.get("max_per_doc").is_none());
}

#[tokio::test]
async fn search_sends_group_by_on_the_wire() {
    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/indexes/i_abc/search"))
        .and(body_partial_json(
            json!({"group_by": "document", "max_per_doc": 1}),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"results": []})))
        .mount(&server)
        .await;

    client
        .search(
            "i_abc",
            SearchRequest {
                query: Some("q".into()),
                group_by: Some(SearchRequestGroupBy::Document),
                max_per_doc: std::num::NonZeroU64::new(1),
                ..Default::default()
            },
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn create_api_key_sends_role() {
    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/api-keys"))
        .and(body_partial_json(json!({"role": "viewer"})))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "id": "k_1", "name": "ro", "user_id": "u_1",
            "plaintext": "ak_x", "created_at": "2026-08-01T00:00:00Z"
        })))
        .mount(&server)
        .await;

    client
        .create_api_key(CreateApiKeyRequest {
            user_id: "u_1".into(),
            name: "ro".into(),
            role: Some(CreateApiKeyRequestRole::Viewer),
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn restore_backup_sends_name() {
    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/backups/t_test%2Fb_1/restore"))
        .and(body_json(
            json!({"dest_index": "i_new", "name": "Restored"}),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "index_id": "i_new", "status": "restored"
        })))
        .mount(&server)
        .await;

    let resp = client
        .restore_backup(
            "t_test/b_1",
            RestoreBackupRequest {
                dest_index: "i_new".into(),
                name: Some("Restored".into()),
            },
        )
        .await
        .unwrap();
    assert_eq!(resp.index_id.as_deref(), Some("i_new"));
}

#[tokio::test]
async fn list_documents_sends_limit_prefix_and_cursor() {
    let (server, client) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/v1/tenants/t_test/indexes/i_abc/documents"))
        .and(query_param("prefix", "notes/"))
        .and(query_param("limit", "1"))
        .and(query_param("cursor", "c1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "documents": [{"id": "notes/b", "text": "b"}]
        })))
        .with_priority(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/tenants/t_test/indexes/i_abc/documents"))
        .and(query_param("prefix", "notes/"))
        .and(query_param("limit", "1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "documents": [{"id": "notes/a", "text": "a"}],
            "next_cursor": "c1"
        })))
        .with_priority(2)
        .mount(&server)
        .await;

    let pages: Vec<_> = client
        .list_documents_with_options(
            "i_abc",
            ListDocumentsOptions {
                prefix: Some("notes/".into()),
                limit: Some(1),
            },
        )
        .try_collect()
        .await
        .unwrap();
    assert_eq!(pages.len(), 2);
    assert_eq!(pages[0].items[0].id.as_deref(), Some("notes/a"));
    assert_eq!(pages[1].items[0].id.as_deref(), Some("notes/b"));
}

// --- new response fields and enum values ------------------------------------

#[tokio::test]
async fn add_documents_decodes_warnings() {
    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/indexes/i_abc/documents"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "index_id": "i_abc",
            "added": 1,
            "warnings": ["document 0 truncated"]
        })))
        .mount(&server)
        .await;

    let resp = client
        .add_documents(
            "i_abc",
            AddDocumentsRequest {
                documents: vec![],
                bulk: false,
                defer_save: false,
            },
        )
        .await
        .unwrap();
    assert_eq!(resp.warnings, vec!["document 0 truncated".to_string()]);
}

#[tokio::test]
async fn add_documents_without_warnings_defaults_to_empty() {
    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/indexes/i_abc/documents"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({"added": 1})))
        .mount(&server)
        .await;

    let resp = client
        .add_documents(
            "i_abc",
            AddDocumentsRequest {
                documents: vec![],
                bulk: false,
                defer_save: false,
            },
        )
        .await
        .unwrap();
    assert!(resp.warnings.is_empty());
}

#[tokio::test]
async fn embed_space_reports_num_chunks_empty_state_and_seven_counts() {
    let (server, client) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/v1/admin/embed-space"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "policy": "warn",
            "counts": {
                "unknown": 0, "verified": 0, "mismatch": 0, "external_unverified": 0,
                "external_agree": 0, "external_diverged": 0, "empty": 1
            },
            "indexes": [{"index_id": "i_e", "state": "empty", "num_chunks": 0}]
        })))
        .mount(&server)
        .await;

    let resp = client.embed_space_admin().await.unwrap();
    assert_eq!(resp.counts.len(), 7);
    assert_eq!(resp.counts.get("empty"), Some(&1));
    assert_eq!(resp.indexes[0].state, Some(EmbedSpaceIndexRowState::Empty));
    assert_eq!(resp.indexes[0].num_chunks, Some(0));
}

#[tokio::test]
async fn index_status_decodes_empty_embed_space_state() {
    let (server, client) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/v1/tenants/t_test/indexes/i_abc/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "embed_space_state": "empty"
        })))
        .mount(&server)
        .await;

    let status = client.get_index_status("i_abc").await.unwrap();
    assert_eq!(
        status.embed_space_state,
        Some(IndexStatusResponseEmbedSpaceState::Empty)
    );
}

// --- error codes -------------------------------------------------------------

#[test]
fn error_code_parses_every_server_code() {
    let cases = [
        ("internal_error", ErrorCode::Internal),
        ("bad_request", ErrorCode::BadRequest),
        ("unauthorized", ErrorCode::Unauthorized),
        ("forbidden", ErrorCode::Forbidden),
        ("not_found", ErrorCode::NotFound),
        ("conflict", ErrorCode::Conflict),
        ("quota_exceeded", ErrorCode::QuotaExceeded),
        ("rate_limited", ErrorCode::RateLimited),
        ("validation_error", ErrorCode::Validation),
        ("index_not_ready", ErrorCode::IndexNotReady),
        ("index_building", ErrorCode::IndexBuilding),
        ("service_unavailable", ErrorCode::ServiceUnavailable),
        ("payload_too_large", ErrorCode::PayloadTooLarge),
        ("insufficient_storage", ErrorCode::InsufficientStorage),
        ("not_implemented", ErrorCode::NotImplemented),
        ("bad_gateway", ErrorCode::BadGateway),
        ("unprocessable_entity", ErrorCode::UnprocessableEntity),
        ("something_new", ErrorCode::Other),
    ];
    for (wire, want) in cases {
        assert_eq!(ErrorCode::parse(wire), want, "wire code {wire}");
    }
}

#[test]
fn error_code_covers_every_spec_enum_variant() {
    use graphann::generated::ApiErrorCode as Spec;
    // Exhaustive match: a new spec variant fails to compile until mapped.
    fn expected(c: &Spec) -> ErrorCode {
        match c {
            Spec::InternalError => ErrorCode::Internal,
            Spec::BadRequest => ErrorCode::BadRequest,
            Spec::Unauthorized => ErrorCode::Unauthorized,
            Spec::Forbidden => ErrorCode::Forbidden,
            Spec::NotFound => ErrorCode::NotFound,
            Spec::Conflict => ErrorCode::Conflict,
            Spec::QuotaExceeded => ErrorCode::QuotaExceeded,
            Spec::RateLimited => ErrorCode::RateLimited,
            Spec::ValidationError => ErrorCode::Validation,
            Spec::IndexNotReady => ErrorCode::IndexNotReady,
            Spec::IndexBuilding => ErrorCode::IndexBuilding,
            Spec::ServiceUnavailable => ErrorCode::ServiceUnavailable,
            Spec::PayloadTooLarge => ErrorCode::PayloadTooLarge,
            Spec::InsufficientStorage => ErrorCode::InsufficientStorage,
            Spec::NotImplemented => ErrorCode::NotImplemented,
            Spec::BadGateway => ErrorCode::BadGateway,
            Spec::UnprocessableEntity => ErrorCode::UnprocessableEntity,
        }
    }
    let all = [
        Spec::InternalError,
        Spec::BadRequest,
        Spec::Unauthorized,
        Spec::Forbidden,
        Spec::NotFound,
        Spec::Conflict,
        Spec::QuotaExceeded,
        Spec::RateLimited,
        Spec::ValidationError,
        Spec::IndexNotReady,
        Spec::IndexBuilding,
        Spec::ServiceUnavailable,
        Spec::PayloadTooLarge,
        Spec::InsufficientStorage,
        Spec::NotImplemented,
        Spec::BadGateway,
        Spec::UnprocessableEntity,
    ];
    for c in &all {
        let wire = c.to_string();
        assert_eq!(ErrorCode::parse(&wire), expected(c), "wire code {wire}");
    }
}

#[tokio::test]
async fn quota_exhausted_507_surfaces_insufficient_storage_code() {
    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/indexes/i_abc/documents"))
        .respond_with(ResponseTemplate::new(507).set_body_json(json!({
            "error": {"code": "insufficient_storage", "message": "tenant storage quota exceeded"}
        })))
        .mount(&server)
        .await;

    let err = client
        .add_documents(
            "i_abc",
            AddDocumentsRequest {
                documents: vec![],
                bulk: false,
                defer_save: false,
            },
        )
        .await
        .unwrap_err();
    match err {
        Error::Server {
            status: 507, code, ..
        } => assert_eq!(
            ErrorCode::parse(code.as_deref().unwrap()),
            ErrorCode::InsufficientStorage
        ),
        other => panic!("got {other:?}"),
    }
}

#[test]
fn api_error_body_keeps_code_as_string() {
    let e: ApiError =
        serde_json::from_value(json!({"code": "insufficient_storage", "message": "m"})).unwrap();
    assert_eq!(e.code, "insufficient_storage");
}

// --- typed responses that used to be untyped or mismatched -------------------

#[tokio::test]
async fn delete_tenant_decodes_body() {
    let (server, client) = fixture().await;
    Mock::given(method("DELETE"))
        .and(path("/v1/tenants/t_gone"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "deleted": true, "tenant_id": "t_gone", "name": "gone"
        })))
        .mount(&server)
        .await;

    let resp = client.delete_tenant("t_gone").await.unwrap();
    assert_eq!(resp.deleted, Some(true));
    assert_eq!(resp.tenant_id.as_deref(), Some("t_gone"));
}

#[tokio::test]
async fn get_document_decodes_chunks() {
    let (server, client) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/v1/tenants/t_test/indexes/i_abc/documents/7"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "index_id": "i_abc", "document_id": 7, "external_id": "doc-7",
            "chunks": [], "total_chunks": 0
        })))
        .mount(&server)
        .await;

    let doc = client.get_document("i_abc", 7).await.unwrap();
    assert_eq!(doc.document_id, Some(7));
    assert_eq!(doc.external_id.as_deref(), Some("doc-7"));
    assert_eq!(doc.total_chunks, Some(0));
}

#[tokio::test]
async fn compact_and_clear_decode_typed_responses() {
    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/indexes/i_abc/compact"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "index_id": "i_abc", "status": "compacting", "message": "compaction started"
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/indexes/i_abc/clear"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "index_id": "i_abc", "status": "cleared", "message": "cleared"
        })))
        .mount(&server)
        .await;

    let compacted = client.compact_index("i_abc").await.unwrap();
    assert_eq!(compacted.message.as_deref(), Some("compaction started"));
    let cleared = client.clear_index("i_abc").await.unwrap();
    assert_eq!(cleared.index_id.as_deref(), Some("i_abc"));
}

#[tokio::test]
async fn run_admin_gc_decodes_admin_shape() {
    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/admin/gc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"deleted_count": 4})))
        .mount(&server)
        .await;

    assert_eq!(client.run_admin_gc().await.unwrap().deleted_count, 4);
}
