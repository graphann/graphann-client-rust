//! Coverage for backups (list/create/delete/restore), batch search,
//! compact-all, license status, license audit, and the admin embed-space
//! report.
//!
//! Each test asserts the method reaches the exact path the spec declares and
//! decodes the spec's response schema.

mod common;

use graphann::{
    BatchSearchRequest, EmbedSpaceAdminResponsePolicy, LicenseStatusState, RestoreBackupRequest,
    RestoreBackupResponseLaterDeletes, SearchRequest,
};
use serde_json::json;
use wiremock::matchers::{body_json, method, path, query_param};
use wiremock::{Mock, ResponseTemplate};

use common::fixture;

#[tokio::test]
async fn list_backups_round_trip() {
    let (server, client) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/v1/tenants/t_test/backups"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            // BackupSummary has no JSON tags on the server, so the wire
            // keys are the Go field names verbatim, not snake_case.
            "backups": [{
                "ID": "b_1",
                "TenantID": "t_test",
                "IndexID": "i_abc",
                "NumChunks": 128,
                "TotalSize": 4096,
                "CreatedAt": "2026-08-01T10:00:00Z"
            }]
        })))
        .mount(&server)
        .await;

    let resp = client.list_backups().await.unwrap();
    assert_eq!(resp.backups.len(), 1);
    assert_eq!(resp.backups[0].id, Some("b_1".to_string()));
    assert_eq!(resp.backups[0].num_chunks, Some(128));
}

#[tokio::test]
async fn create_backup_posts_to_index_scoped_path() {
    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/indexes/i_abc/backups"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "backup_id": "b_2",
            "manifest": {"index_id": "i_abc", "num_chunks": 7}
        })))
        .mount(&server)
        .await;

    let resp = client.create_backup("i_abc").await.unwrap();
    assert_eq!(resp.backup_id, Some("b_2".to_string()));
    assert!(resp.manifest.is_some());
}

#[tokio::test]
async fn delete_backup_round_trip() {
    let (server, client) = fixture().await;
    Mock::given(method("DELETE"))
        .and(path("/v1/tenants/t_test/backups/b_1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"status": "deleted"})))
        .mount(&server)
        .await;

    let resp = client.delete_backup("b_1").await.unwrap();
    assert!(resp.status.is_some());
}

#[tokio::test]
async fn restore_backup_sends_dest_index() {
    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/backups/b_1/restore"))
        .and(body_json(json!({"dest_index": "i_restored"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "restored",
            "index_id": "i_restored"
        })))
        .mount(&server)
        .await;

    let resp = client
        .restore_backup(
            "b_1",
            RestoreBackupRequest {
                dest_index: "i_restored".into(),
                name: None,
                apply_later_deletes: None,
            },
        )
        .await
        .unwrap();
    assert_eq!(resp.index_id, Some("i_restored".to_string()));
}

#[tokio::test]
async fn restore_backup_applies_later_deletes() {
    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/backups/b_1/restore"))
        .and(body_json(
            json!({"dest_index": "i_restored", "apply_later_deletes": true}),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "restored",
            "index_id": "i_restored",
            "later_deletes": "applied",
            "warning": "w",
            "deleted_ids": 3
        })))
        .mount(&server)
        .await;

    let resp = client
        .restore_backup(
            "b_1",
            RestoreBackupRequest {
                dest_index: "i_restored".into(),
                name: None,
                apply_later_deletes: Some(true),
            },
        )
        .await
        .unwrap();
    assert_eq!(
        resp.later_deletes,
        Some(RestoreBackupResponseLaterDeletes::Applied)
    );
    assert_eq!(resp.warning.as_deref(), Some("w"));
    assert_eq!(resp.deleted_ids, Some(3));
}

#[tokio::test]
async fn search_batch_round_trip() {
    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/indexes/i_abc/search/batch"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "responses": [
                {"results": [{"id": "c1", "text": "alpha", "score": 0.9}], "total": 1},
                {"results": [], "total": 0, "error": "index busy"}
            ]
        })))
        .mount(&server)
        .await;

    let resp = client
        .search_batch(
            "i_abc",
            BatchSearchRequest {
                queries: vec![
                    SearchRequest {
                        query: Some("alpha".into()),
                        ..Default::default()
                    },
                    SearchRequest {
                        query: Some("beta".into()),
                        ..Default::default()
                    },
                ],
            },
        )
        .await
        .unwrap();

    assert_eq!(resp.responses.len(), 2);
    assert_eq!(resp.responses[0].total, Some(1));
    // Per-query failures are reported in-band rather than failing the batch.
    assert_eq!(resp.responses[1].error, Some("index busy".to_string()));
}

#[tokio::test]
async fn compact_all_indexes_round_trip() {
    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/indexes/compact-all"))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({
            "tenant_id": "t_test",
            "total_indexes": 3,
            "queued": ["i_a", "i_b"],
            "queued_count": 2,
            "skipped": [{"index_id": "i_c", "reason": "already compacting"}],
            "skipped_count": 1
        })))
        .mount(&server)
        .await;

    let resp = client.compact_all_indexes().await.unwrap();
    assert_eq!(resp.queued, vec!["i_a".to_string(), "i_b".to_string()]);
    assert_eq!(resp.skipped_count, Some(1));
    assert_eq!(resp.skipped.len(), 1);
}

#[tokio::test]
async fn license_status_round_trip() {
    let (server, client) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/v1/license/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "state": "active",
            "license_id": "lic_1",
            "fingerprint_match": true,
            "entitlements": {"max_indexes": 10}
        })))
        .mount(&server)
        .await;

    let resp = client.license_status().await.unwrap();
    assert_eq!(resp.state, Some(LicenseStatusState::Active));
    assert_eq!(resp.license_id, Some("lic_1".to_string()));
}

#[tokio::test]
async fn license_audit_passes_limit_as_query_param() {
    let (server, client) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/v1/license/audit"))
        .and(query_param("limit", "5"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([
            {"time": "2026-08-01T10:00:00Z", "state": "active", "detail": "renewed"}
        ])))
        .mount(&server)
        .await;

    let events = client.license_audit(Some(5)).await.unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].detail, Some("renewed".to_string()));
}

#[tokio::test]
async fn license_audit_omits_limit_when_unset() {
    let (server, client) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/v1/license/audit"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .mount(&server)
        .await;

    let events = client.license_audit(None).await.unwrap();
    assert!(events.is_empty());
    let req = &server.received_requests().await.unwrap()[0];
    assert!(
        req.url.query().is_none(),
        "limit must not be sent when None"
    );
}

#[tokio::test]
async fn embed_space_admin_round_trip() {
    let (server, client) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/v1/admin/embed-space"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "policy": "warn",
            "server_model": "nomic-embed-text",
            "server_dimension": 768,
            "counts": {"verified": 2, "mismatch": 1},
            "indexes": [{"index_id": "i_abc", "state": "verified"}]
        })))
        .mount(&server)
        .await;

    let resp = client.embed_space_admin().await.unwrap();
    assert_eq!(resp.policy, Some(EmbedSpaceAdminResponsePolicy::Warn));
    assert_eq!(resp.server_dimension, Some(768));
    assert_eq!(resp.counts.get("verified"), Some(&2));
    assert_eq!(resp.indexes.len(), 1);
}
