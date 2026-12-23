//! End-to-end integration tests.
//!
//! - The unit-style tests in this file run by default and use [`wiremock`]
//!   to stand in for a real server.
//! - The single `#[ignore]`-gated test at the bottom (`live_smoke`) runs
//!   against a real GraphANN server when `GRAPHANN_BASE_URL` and
//!   `GRAPHANN_API_KEY` are exported. Run it with
//!   `cargo test -- --ignored live_smoke`.

mod common;

use std::time::Duration;

use graphann::{
    AddDocumentsRequest, ApiError, ClearPendingResponseStatus, ClientBuilder,
    ClusterHealthResponseStatus, Compression, CreateApiKeyRequest, CreateIndexRequest,
    CreateTenantRequest, Document, Error, HealthResponseStatus, ListJobsFilter, LlmSettingsPatch,
    LlmSettingsPatchProvider, LlmSettingsProvider, ReadyResponseStatus, SearchFilter,
    SearchRequest, SearchResponse, SwitchEmbeddingModelRequest,
    SwitchEmbeddingModelRequestEmbeddingBackend, SyncDocument, SyncDocumentsRequest,
    SyncDocumentsResponseIndexType, UpsertResourceRequest, UpsertResourceResponseOperation,
};
use http::header::HeaderName;
use serde_json::json;
use wiremock::matchers::{header, header_exists, method, path};
use wiremock::{Mock, ResponseTemplate};

use common::fixture;

#[tokio::test]
async fn health_round_trip() {
    let (server, client) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/health"))
        .and(header("X-Tenant-ID", "t_test"))
        .and(header("X-API-Key", "ak_test"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"status": "healthy"})))
        .mount(&server)
        .await;

    let h = client.health().await.unwrap();
    assert_eq!(h.status, Some(HealthResponseStatus::Healthy));
}

#[tokio::test]
async fn create_tenant_serialises_body() {
    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/tenants"))
        .and(header_exists(HeaderName::from_static("content-type")))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "id": "t_xyz",
            "name": "demo",
            "created_at": "2026-04-25T00:00:00Z"
        })))
        .mount(&server)
        .await;

    let t = client
        .create_tenant(CreateTenantRequest {
            id: None,
            name: "demo".into(),
        })
        .await
        .unwrap();
    assert_eq!(t.id, Some("t_xyz".to_string()));
}

#[tokio::test]
async fn create_index_round_trip() {
    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/indexes"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "id": "i_abc",
            "tenant_id": "t_test",
            "name": "demo",
            "status": "pending",
            "num_docs": 0,
            "num_chunks": 0,
            "dimension": 0
        })))
        .mount(&server)
        .await;

    let idx = client
        .create_index(CreateIndexRequest {
            name: "demo".into(),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(idx.id, Some("i_abc".to_string()));
}

#[tokio::test]
async fn search_returns_results() {
    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/indexes/i_abc/search"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "results": [
                {"id": "chunk-1", "text": "alpha", "score": 0.9}
            ],
            "total": 1
        })))
        .mount(&server)
        .await;

    let resp = client
        .search(
            "i_abc",
            SearchRequest {
                query: Some("alpha".into()),
                k: 5,
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(resp.results.len(), 1);
    assert_eq!(resp.total, Some(1));
}

#[tokio::test]
async fn errors_map_status_to_variants() {
    let (server, client) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/v1/tenants/missing"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({
            "error": {"code": "not_found", "message": "Tenant not found"}
        })))
        .mount(&server)
        .await;

    let err = client.get_tenant("missing").await.unwrap_err();
    matches!(err, Error::NotFound(_));
}

#[tokio::test]
async fn rate_limit_honours_retry_after() {
    let (server, client) = fixture().await;
    // First two responses are 429, then 200. Retry headers expressed in seconds.
    let body = json!({"error": {"code": "rate_limited", "message": "slow down"}});
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/indexes/i_abc/search"))
        .respond_with(
            ResponseTemplate::new(429)
                .set_body_json(body.clone())
                .insert_header("Retry-After", "0"),
        )
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/indexes/i_abc/search"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "results": [],
            "total": 0
        })))
        .mount(&server)
        .await;

    let resp = client
        .search(
            "i_abc",
            SearchRequest {
                query: Some("hi".into()),
                k: 1,
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(resp.results.len(), 0);
}

#[tokio::test]
async fn list_documents_streams_pages() {
    use futures::TryStreamExt;
    let (server, client) = fixture().await;

    Mock::given(method("GET"))
        .and(path("/v1/tenants/t_test/indexes/i_abc/documents"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "documents": [{"id": "doc-1", "text": "alpha"}],
            "next_cursor": "c1"
        })))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/tenants/t_test/indexes/i_abc/documents"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "documents": [{"id": "doc-2", "text": "beta"}]
        })))
        .mount(&server)
        .await;

    let mut stream = client.list_documents("i_abc");
    let mut total = 0usize;
    while let Some(page) = stream.try_next().await.unwrap() {
        total += page.items.len();
    }
    assert_eq!(total, 2);
}

#[tokio::test]
async fn switch_embedding_model_returns_job_id() {
    let (server, client) = fixture().await;
    Mock::given(method("PATCH"))
        .and(path("/v1/tenants/t_test/indexes/i_abc/embedding-model"))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({
            "job_id": "job_demo",
            "status": "queued"
        })))
        .mount(&server)
        .await;

    let resp = client
        .switch_embedding_model(
            "i_abc",
            SwitchEmbeddingModelRequest {
                embedding_backend: SwitchEmbeddingModelRequestEmbeddingBackend::Ollama,
                model: "nomic-embed-text".parse().unwrap(),
                dimension: 768.try_into().unwrap(),
                api_key: None,
                endpoint_override: None,
            },
        )
        .await
        .unwrap();
    assert_eq!(resp.job_id, Some("job_demo".to_string()));
}

#[tokio::test]
async fn list_jobs_filters_propagate_as_query() {
    let (server, client) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/v1/jobs"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "jobs": [],
            "total": 0
        })))
        .mount(&server)
        .await;
    let _ = client
        .list_jobs(ListJobsFilter {
            limit: Some(50),
            ..Default::default()
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn cluster_health_round_trip() {
    let (server, client) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/v1/cluster/health"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "ok",
            "cluster_size": 3,
            "alive_nodes": 3,
            "raft_has_leader": true,
            "under_replicated_shards": 0
        })))
        .mount(&server)
        .await;
    let h = client.get_cluster_health().await.unwrap();
    assert_eq!(h.status, Some(ClusterHealthResponseStatus::Ok));
    assert_eq!(h.cluster_size, Some(3));
}

#[tokio::test]
async fn payload_too_large_maps_to_typed_error() {
    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/indexes/i_abc/documents"))
        .respond_with(ResponseTemplate::new(413).set_body_json(json!({
            "error": {"code": "payload_too_large", "message": "Request body too large"}
        })))
        .mount(&server)
        .await;
    let docs = AddDocumentsRequest {
        documents: vec![Document {
            text: Some("x".repeat(2_000_000).to_string()),
            ..Default::default()
        }],
        bulk: false,
        defer_save: false,
    };
    let err = client.add_documents("i_abc", docs).await.unwrap_err();
    matches!(err, Error::PayloadTooLarge(_));
}

#[tokio::test]
async fn api_error_envelope_round_trip() {
    let body = json!({"code": "validation_error", "message": "k must be > 0"});
    let parsed: ApiError = serde_json::from_value(body).unwrap();
    assert_eq!(parsed.code, "validation_error");
}

#[tokio::test]
async fn ready_round_trip() {
    let (server, client) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/ready"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"status": "ready"})))
        .mount(&server)
        .await;
    let r = client.ready().await.unwrap();
    assert_eq!(r.status, Some(ReadyResponseStatus::Ready));
}

#[tokio::test]
async fn get_chunk_round_trip() {
    let (server, client) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/v1/tenants/t_test/indexes/i_abc/chunks/42"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "chunk_id": 42,
            "text": "hello",
            "document_id": 7,
            "chunk_index": 0,
            "start": 0,
            "end": 5,
        })))
        .mount(&server)
        .await;
    let chunk = client.get_chunk("i_abc", 42).await.unwrap();
    assert_eq!(chunk.chunk_id, Some(42));
    assert_eq!(chunk.text, Some("hello".to_string()));
    assert_eq!(chunk.document_id, Some(7));
    assert_eq!(chunk.end, Some(5));
}

const CHUNK_UUID: &str = "0190f5fe-7c1a-7c3e-9a55-3f1d2b4c5d6e";

#[tokio::test]
async fn get_chunk_by_uuid_returns_integer_id() {
    let (server, client) = fixture().await;
    Mock::given(method("GET"))
        .and(path(format!(
            "/v1/tenants/t_test/indexes/i_abc/chunks/{CHUNK_UUID}"
        )))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"chunk_id": 42, "text": "hello"})),
        )
        .mount(&server)
        .await;
    let chunk = client.get_chunk_by_uuid("i_abc", CHUNK_UUID).await.unwrap();
    assert_eq!(chunk.chunk_id, Some(42));

    #[cfg(feature = "blocking")]
    {
        let chunk = tokio::task::spawn_blocking(move || {
            graphann::blocking::BlockingClient::new(client)
                .unwrap()
                .get_chunk_by_uuid("i_abc", CHUNK_UUID)
                .unwrap()
        })
        .await
        .unwrap();
        assert_eq!(chunk.chunk_id, Some(42));
    }
}

#[tokio::test]
async fn get_chunk_by_uuid_after_compaction_is_not_found() {
    let (server, client) = fixture().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({
            "error": {"code": "not_found", "message": "Chunk not found"}
        })))
        .mount(&server)
        .await;
    let err = client
        .get_chunk_by_uuid("i_abc", CHUNK_UUID)
        .await
        .unwrap_err();
    assert!(matches!(err, Error::NotFound { .. }), "{err:?}");
}

#[tokio::test]
async fn delete_chunk_by_uuid_sends_no_body() {
    let (server, client) = fixture().await;
    Mock::given(method("DELETE"))
        .and(path(format!(
            "/v1/tenants/t_test/indexes/i_abc/chunks/{CHUNK_UUID}"
        )))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "index_id": "i_abc",
            "deleted": 1,
        })))
        .expect(1)
        .mount(&server)
        .await;
    let resp = client
        .delete_chunk_by_uuid("i_abc", CHUNK_UUID)
        .await
        .unwrap();
    assert_eq!(resp.deleted, Some(1));
    let reqs = server.received_requests().await.unwrap();
    // A body makes the server read the request as a delete by integer ID.
    assert!(reqs[0].body.is_empty(), "body = {:?}", reqs[0].body);
    // The server reads ContentLength: chunked encoding gives -1, not 0.
    assert!(reqs[0].headers.get("transfer-encoding").is_none());
    let length = reqs[0]
        .headers
        .get("content-length")
        .map(|v| v.to_str().unwrap().to_string());
    assert!(
        length.is_none() || length.as_deref() == Some("0"),
        "content-length = {length:?}"
    );
}

#[tokio::test]
async fn delete_chunk_by_uuid_unknown_is_not_found() {
    let (server, client) = fixture().await;
    Mock::given(method("DELETE"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({
            "error": {"code": "chunk_uuid_unknown", "message": "no chunk has this UUID"}
        })))
        .mount(&server)
        .await;
    let err = client
        .delete_chunk_by_uuid("i_abc", CHUNK_UUID)
        .await
        .unwrap_err();
    assert!(
        matches!(err, Error::NotFound(ref m) if m.contains("no chunk")),
        "{err:?}"
    );
    assert_eq!(
        graphann::ErrorCode::parse("chunk_uuid_unknown"),
        graphann::ErrorCode::ChunkUuidUnknown
    );
}

#[tokio::test]
async fn delete_chunk_by_uuid_retries_busy_index() {
    let (server, client) = fixture().await;
    Mock::given(method("DELETE"))
        .respond_with(
            ResponseTemplate::new(503)
                .insert_header("Retry-After", "0")
                .set_body_json(json!({
                    "error": {"code": "service_unavailable", "message": "busy"}
                })),
        )
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"deleted": 1})))
        .mount(&server)
        .await;
    let resp = client
        .delete_chunk_by_uuid("i_abc", CHUNK_UUID)
        .await
        .unwrap();
    assert_eq!(resp.deleted, Some(1));
    assert_eq!(server.received_requests().await.unwrap().len(), 2);
}

#[tokio::test]
async fn delete_chunk_by_uuid_refuses_path_traversal() {
    let (server, client) = fixture().await;
    for id in ["", ".", ".."] {
        assert!(
            client.delete_chunk_by_uuid("i_abc", id).await.is_err(),
            "{id:?}"
        );
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
#[allow(deprecated)]
async fn delete_chunks_is_refused_without_a_request() {
    let (server, client) = fixture().await;
    let err = client
        .delete_chunks("i_abc", vec![9, 10])
        .await
        .unwrap_err();
    match err {
        Error::Conflict(m) => {
            assert!(m.contains("delete_chunk_by_uuid"), "{m}");
            assert!(m.contains("bulk_delete_by_external_ids"), "{m}");
        }
        other => panic!("want Conflict, got {other:?}"),
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn get_chunk_by_uuid_reads_external_id() {
    let (server, client) = fixture().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "chunk_id": 3, "text": "hello", "external_id": "doc-1"
        })))
        .mount(&server)
        .await;
    let chunk = client.get_chunk_by_uuid("i_abc", CHUNK_UUID).await.unwrap();
    assert_eq!(chunk.external_id.as_deref(), Some("doc-1"));
}

#[tokio::test]
async fn import_documents_reads_external_ids() {
    for (sent, want) in [
        (json!(["a", "doc_7f3c"]), vec!["a", "doc_7f3c"]),
        (json!(null), vec![]),
    ] {
        let (server, client) = fixture().await;
        Mock::given(method("POST"))
            .and(path("/v1/tenants/t_test/indexes/i_abc/import"))
            .respond_with(ResponseTemplate::new(201).set_body_json(json!({
                "index_id": "i_abc", "imported": 2, "document_ids": [0, 1],
                "external_ids": sent, "status": "processing"
            })))
            .mount(&server)
            .await;
        let req = serde_json::from_value(json!({
            "documents": [{"text": "a", "id": "a"}, {"text": "b"}]
        }))
        .unwrap();
        let resp = client.import_documents("i_abc", req).await.unwrap();
        assert_eq!(resp.external_ids, want);
    }
}

#[tokio::test]
async fn clear_pending_round_trip() {
    let (server, client) = fixture().await;
    Mock::given(method("DELETE"))
        .and(path("/v1/tenants/t_test/indexes/i_abc/pending"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "index_id": "i_abc",
            "status": "cleared",
            "message": "Pending documents cleared",
        })))
        .mount(&server)
        .await;
    let v = client.clear_pending("i_abc").await.unwrap();
    assert_eq!(v.index_id.as_deref(), Some("i_abc"));
    assert_eq!(v.status, Some(ClearPendingResponseStatus::Cleared));
}

#[tokio::test]
async fn process_pending_round_trip() {
    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/indexes/i_abc/process"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "index_id": "i_abc",
            "processed": 3,
            "chunks_created": 5,
            "chunk_ids": ["c1", "c2", "c3", "c4", "c5"],
        })))
        .mount(&server)
        .await;
    let v = client.process_pending("i_abc").await.unwrap();
    assert_eq!(v.processed, Some(3));
    assert_eq!(v.chunks_created, Some(5));
    assert_eq!(v.chunk_ids.len(), 5);
}

#[tokio::test]
async fn list_user_indexes_round_trip() {
    let (server, client) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/v1/orgs/org_demo/users/u_alice/indexes"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "indexes": [
                {
                    "id": "i_personal",
                    "tenant_id": "t_org_demo",
                    "name": "github",
                    "status": "ready",
                    "num_docs": 12,
                    "num_chunks": 88,
                    "dimension": 768,
                    "path": "org/org_demo/users/u_alice/github",
                }
            ],
            "total": 1,
            "org_id": "org_demo",
            "user_id": "u_alice",
        })))
        .mount(&server)
        .await;
    let resp = client
        .list_user_indexes("org_demo", "u_alice")
        .await
        .unwrap();
    assert_eq!(resp.total, Some(1));
    assert_eq!(resp.indexes.len(), 1);
    assert_eq!(resp.indexes[0].id, Some("i_personal".to_string()));
    assert_eq!(resp.user_id, Some("u_alice".to_string()));
}

#[tokio::test]
async fn list_shared_indexes_round_trip() {
    let (server, client) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/v1/orgs/org_demo/shared/indexes"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "indexes": [
                {
                    "id": "i_shared",
                    "tenant_id": "t_org_demo",
                    "name": "confluence",
                    "status": "ready",
                    "num_docs": 200,
                    "num_chunks": 1500,
                    "dimension": 768,
                    "path": "org/org_demo/shared/confluence",
                }
            ],
            "total": 1,
            "org_id": "org_demo",
        })))
        .mount(&server)
        .await;
    let resp = client.list_shared_indexes("org_demo").await.unwrap();
    assert_eq!(resp.total, Some(1));
    assert_eq!(resp.indexes[0].id, Some("i_shared".to_string()));
    assert_eq!(resp.org_id, Some("org_demo".to_string()));
}

#[tokio::test]
async fn sync_documents_round_trip() {
    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/orgs/org_demo/documents"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "synced": 2,
            "org_id": "org_demo",
            "user_id": "u_alice",
            "source_type": "github",
            "index_type": "shared",
        })))
        .mount(&server)
        .await;
    let req = SyncDocumentsRequest {
        user_id: "u_alice".parse().unwrap(),
        source_type: "github".parse().unwrap(),
        shared: true,
        documents: vec![
            SyncDocument {
                resource_id: Some("r_1".into()),
                text: Some("alpha".into()),
                metadata: Default::default(),
            },
            SyncDocument {
                resource_id: Some("r_2".into()),
                text: Some("beta".into()),
                metadata: Default::default(),
            },
        ],
    };
    let resp = client.sync_documents("org_demo", req).await.unwrap();
    assert_eq!(resp.synced, Some(2));
    assert_eq!(
        resp.index_type,
        Some(SyncDocumentsResponseIndexType::Shared)
    );
    assert_eq!(resp.org_id, Some("org_demo".to_string()));
}

#[tokio::test]
async fn llm_settings_get_round_trip() {
    let (server, client) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/v1/orgs/org_demo/llm-settings"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "provider": "openai",
            "model": "gpt-4",
            "api_key": "***abcd",
        })))
        .mount(&server)
        .await;
    let s = client.get_llm_settings("org_demo").await.unwrap();
    assert_eq!(s.provider, Some(LlmSettingsProvider::Openai));
    assert_eq!(s.model, Some("gpt-4".to_string()));
    assert_eq!(s.api_key.as_deref(), Some("***abcd"));
}

#[tokio::test]
async fn llm_settings_update_uses_patch() {
    let (server, client) = fixture().await;
    Mock::given(method("PATCH"))
        .and(path("/v1/orgs/org_demo/llm-settings"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "provider": "ollama",
            "model": "llama3",
            "api_key": "***xyz",
            "temperature": 0.2,
        })))
        .mount(&server)
        .await;
    let merged = client
        .update_llm_settings(
            "org_demo",
            LlmSettingsPatch {
                provider: Some(LlmSettingsPatchProvider::Ollama),
                model: Some("llama3".into()),
                temperature: Some(0.2),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(merged.provider, Some(LlmSettingsProvider::Ollama));
    assert_eq!(merged.model, Some("llama3".to_string()));
    assert_eq!(merged.temperature, Some(0.2));
}

#[tokio::test]
async fn llm_settings_delete_returns_settings() {
    let (server, client) = fixture().await;
    Mock::given(method("DELETE"))
        .and(path("/v1/orgs/org_demo/llm-settings"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "provider": "ollama",
            "model": "llama3",
        })))
        .mount(&server)
        .await;
    let defaults = client.delete_llm_settings("org_demo").await.unwrap();
    assert_eq!(defaults.provider, Some(LlmSettingsProvider::Ollama));
    assert_eq!(defaults.model, Some("llama3".to_string()));
}

#[tokio::test]
async fn upsert_resource_create() {
    let (server, client) = fixture().await;
    Mock::given(method("PUT"))
        .and(path("/v1/tenants/t_test/indexes/i_abc/resources/doc-1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "resource_id": "doc-1",
            "chunks_added": 3,
            "chunks_tombstoned": 0,
            "operation": "create",
        })))
        .mount(&server)
        .await;
    let resp = client
        .upsert_resource(
            "i_abc",
            "doc-1",
            UpsertResourceRequest {
                text: "hello world".into(),
                metadata: [("src".to_string(), "test".into())].into(),
                commit_sha: None,
                external_id: None,
                file_path: None,
                owner_user_id: None,
                repo_id: None,
                source_type: None,
                title: None,
                url: None,
            },
        )
        .await
        .unwrap();
    assert_eq!(resp.resource_id, Some("doc-1".to_string()));
    assert_eq!(resp.chunks_added, Some(3));
    assert_eq!(resp.chunks_tombstoned, Some(0));
    assert_eq!(
        resp.operation,
        Some(UpsertResourceResponseOperation::Create)
    );
}

#[tokio::test]
async fn upsert_resource_update() {
    let (server, client) = fixture().await;
    Mock::given(method("PUT"))
        .and(path("/v1/tenants/t_test/indexes/i_abc/resources/doc-1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "resource_id": "doc-1",
            "chunks_added": 2,
            "chunks_tombstoned": 3,
            "operation": "update",
        })))
        .mount(&server)
        .await;
    let resp = client
        .upsert_resource(
            "i_abc",
            "doc-1",
            UpsertResourceRequest {
                text: "updated".into(),
                metadata: Default::default(),
                commit_sha: None,
                external_id: None,
                file_path: None,
                owner_user_id: None,
                repo_id: None,
                source_type: None,
                title: None,
                url: None,
            },
        )
        .await
        .unwrap();
    assert_eq!(
        resp.operation,
        Some(UpsertResourceResponseOperation::Update)
    );
    assert_eq!(resp.chunks_tombstoned, Some(3));
}

#[tokio::test]
async fn create_index_with_compression_and_approximate() {
    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/indexes"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "id": "i_pq",
            "tenant_id": "t_test",
            "name": "pq-index",
            "status": "pending",
            "num_docs": 0,
            "num_chunks": 0,
            "dimension": 0,
            "compression": "pq",
            "approximate": true,
        })))
        .mount(&server)
        .await;
    let idx = client
        .create_index(CreateIndexRequest {
            name: "pq-index".into(),
            compression: Some(Compression::Pq),
            approximate: Some(true),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(idx.id, Some("i_pq".to_string()));
    assert_eq!(idx.compression, Some(Compression::Pq));
    assert_eq!(idx.approximate, Some(true));
}

#[tokio::test]
async fn search_filter_equals_round_trip() {
    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/indexes/i_abc/search"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "results": [],
            "total": 0,
        })))
        .mount(&server)
        .await;
    let resp = client
        .search(
            "i_abc",
            SearchRequest {
                query: Some("hello".into()),
                filter: Some(SearchFilter {
                    equals: [("lang".to_string(), "en".into())].into(),
                    ..Default::default()
                }),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(resp.total, Some(0));
}

#[tokio::test]
async fn cleanup_orphans_default_omits_query_params() {
    use wiremock::matchers::query_param_is_missing;

    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/admin/cleanup-orphans"))
        .and(query_param_is_missing("min_age"))
        .and(query_param_is_missing("dry_run"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "removed": ["/data/tenants/t/indexes/i.compact"],
            "freed_bytes": 4096,
            "min_age": "1h0m0s",
            "dry_run": false,
        })))
        .mount(&server)
        .await;

    let resp = client
        .cleanup_orphans(Duration::from_secs(0), false)
        .await
        .unwrap();
    assert_eq!(resp.freed_bytes, 4096);
    assert_eq!(resp.removed.len(), 1);
    assert_eq!(resp.min_age, "1h0m0s");
    assert!(!resp.dry_run);
}

#[tokio::test]
async fn cleanup_orphans_passes_min_age_and_dry_run() {
    use wiremock::matchers::query_param;

    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/admin/cleanup-orphans"))
        .and(query_param("min_age", "24h0m0s"))
        .and(query_param("dry_run", "true"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "removed": ["/data/tenants/t/indexes/i.pre-reembed.20260101T000000Z"],
            "freed_bytes": 0,
            "min_age": "24h0m0s",
            "dry_run": true,
        })))
        .mount(&server)
        .await;

    let resp = client
        .cleanup_orphans(Duration::from_secs(24 * 3600), true)
        .await
        .unwrap();
    assert!(resp.dry_run);
    assert_eq!(resp.min_age, "24h0m0s");
    assert_eq!(resp.removed.len(), 1);
}

// --- ingest options + precomputed vectors (v0.7.0) -------------------------

/// Per-document `vector` rides the wire on `add_documents`. Values are
/// chosen to be exactly representable in f32 so the f32→f64 JSON
/// round-trip stays bit-identical for the partial-body match.
#[tokio::test]
async fn add_documents_precomputed_vectors_serialise() {
    use wiremock::matchers::body_partial_json;

    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/indexes/i_abc/documents"))
        .and(body_partial_json(json!({
            "documents": [
                {"id": "doc-1", "text": "alpha", "vector": [0.5, 0.25, -1.0]}
            ]
        })))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "added": 1,
            "index_id": "i_abc",
            "chunk_ids": ["chunk-1"]
        })))
        .mount(&server)
        .await;

    let resp = client
        .add_documents(
            "i_abc",
            AddDocumentsRequest {
                documents: vec![Document {
                    id: Some("doc-1".into()),
                    text: Some("alpha".into()),
                    vector: vec![0.5, 0.25, -1.0],
                    ..Default::default()
                }],
                bulk: false,
                defer_save: false,
            },
        )
        .await
        .unwrap();
    assert_eq!(resp.added, Some(1));
    assert!(resp.external_ids.is_empty());
}

/// `defer_save` / `bulk` serialise as body fields when set.
#[tokio::test]
async fn add_documents_defer_save_and_bulk_flags_serialise() {
    use wiremock::matchers::body_partial_json;

    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/indexes/i_abc/documents"))
        .and(body_partial_json(json!({"defer_save": true, "bulk": true})))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "added": 2,
            "index_id": "i_abc",
            "chunk_ids": ["chunk-1", "chunk-2"]
        })))
        .mount(&server)
        .await;

    let resp = client
        .add_documents(
            "i_abc",
            AddDocumentsRequest {
                documents: vec![
                    Document {
                        text: Some("alpha".into()),
                        ..Default::default()
                    },
                    Document {
                        text: Some("beta".into()),
                        ..Default::default()
                    },
                ],
                defer_save: true,
                bulk: true,
            },
        )
        .await
        .unwrap();
    assert_eq!(resp.added, Some(2));
}

/// A default `AddDocumentsRequest` sends no `vector` key, because the server
/// decodes with `DisallowUnknownFields`. `bulk` and `defer_save` are
/// non-optional booleans in the spec, so they are always on the wire.
#[tokio::test]
async fn add_documents_default_wire_shape() {
    let req = AddDocumentsRequest {
        documents: vec![Document {
            text: Some("a".into()),
            ..Default::default()
        }],
        bulk: false,
        defer_save: false,
    };
    let v = serde_json::to_value(&req).unwrap();
    assert_eq!(
        v,
        json!({"documents": [{"text": "a"}], "bulk": false, "defer_save": false})
    );
}

/// `external_ids` decodes when the server minted ids (sharded ingest of
/// id-less documents); positionally aligned with the request array.
#[tokio::test]
async fn add_documents_response_external_ids_decode() {
    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/indexes/i_abc/documents"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "added": 2,
            "index_id": "i_abc",
            "chunk_ids": ["chunk-1", "chunk-2"],
            "external_ids": ["minted-1", "client-2"]
        })))
        .mount(&server)
        .await;

    let resp = client
        .add_documents(
            "i_abc",
            AddDocumentsRequest {
                documents: vec![
                    Document {
                        text: Some("alpha".into()),
                        ..Default::default()
                    },
                    Document {
                        id: Some("client-2".into()),
                        text: Some("beta".into()),
                        ..Default::default()
                    },
                ],
                bulk: false,
                defer_save: false,
            },
        )
        .await
        .unwrap();
    assert_eq!(
        resp.external_ids,
        vec!["minted-1".to_string(), "client-2".to_string()]
    );
}

/// `flush_index` POSTs `{}` with `Content-Type: application/json` (the
/// server's middleware rejects body-less POSTs without the header) and
/// decodes `{"flushed": true}`.
#[tokio::test]
async fn flush_index_round_trip() {
    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/indexes/i_abc/flush"))
        .and(header("content-type", "application/json"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"flushed": true})))
        .mount(&server)
        .await;

    let resp = client.flush_index("i_abc").await.unwrap();
    assert_eq!(resp.flushed, Some(true));
}

/// `rebuild_graph` round trip — migration endpoint for pre-2026-06
/// fragmented delta graphs.
#[tokio::test]
async fn rebuild_graph_round_trip() {
    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/indexes/i_abc/rebuild-graph"))
        .and(header("content-type", "application/json"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "rebuilt": true,
            "chunks": 52000,
            "wall_ms": 1234
        })))
        .mount(&server)
        .await;

    let resp = client.rebuild_graph("i_abc").await.unwrap();
    assert_eq!(resp.rebuilt, Some(true));
    assert_eq!(resp.chunks, Some(52000));
    assert_eq!(resp.wall_ms, Some(1234));
}

/// `rebuild_graph` while a compaction is running surfaces the server's
/// 409 as the typed `Error::Conflict`.
#[tokio::test]
async fn rebuild_graph_conflict_maps_to_typed_error() {
    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/indexes/i_abc/rebuild-graph"))
        .respond_with(ResponseTemplate::new(409).set_body_json(json!({
            "error": {"code": "conflict", "message": "compaction already in progress for this index"}
        })))
        .mount(&server)
        .await;

    let err = client.rebuild_graph("i_abc").await.unwrap_err();
    assert!(matches!(err, Error::Conflict(_)));
}

// --- ef_search + sharded search response (v0.7.0) ---------------------------

/// `ef_search` serialises when set and is omitted entirely by default
/// (0/omitted = server default, `--search-ef`).
#[tokio::test]
async fn search_ef_search_serialises_and_default_omits() {
    use wiremock::matchers::body_partial_json;

    let v = serde_json::to_value(SearchRequest::default()).unwrap();
    assert!(v.get("ef_search").is_none());

    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/indexes/i_abc/search"))
        .and(body_partial_json(json!({"ef_search": 128})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "results": [],
            "total": 0
        })))
        .mount(&server)
        .await;

    let resp = client
        .search(
            "i_abc",
            SearchRequest {
                query: Some("hello".into()),
                k: 5,
                ef_search: Some(128),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(resp.total, Some(0));
}

/// A response that carries only some of the sharded-search fields must decode.
#[tokio::test]
async fn search_response_ignores_unknown_keys() {
    let resp: SearchResponse = serde_json::from_value(json!({
        "results": [{"id": "chunk-1", "text": "alpha", "score": 0.9}],
        "total": 1,
        "partial": true,
        "shards_total": 4
    }))
    .unwrap();
    assert_eq!(resp.total, Some(1));
    assert_eq!(resp.results.len(), 1);
}

// --- gzip request-body tests ----------------------------------------------
//
// graphann's HTTP server does not decode `Content-Encoding: gzip` request
// bodies. The SDK's auto-gzip is therefore opt-in
// (`ClientBuilder::compress_requests(true)`). These tests pin the
// behaviour: large bodies are sent uncompressed by default; only the
// explicit opt-in produces a gzipped wire body.

/// Default builder must NOT gzip request bodies, even ones above the
/// threshold. Regression for the silent 400 "Invalid JSON body"
/// failures observed against stock graphann when the SDK auto-gzipped
/// large /documents batches.
///
/// Pins the absence of `Content-Encoding: gzip` two ways: a positive
/// match on `Content-Type: application/json` (sent on every body) and
/// a `body_partial_json` match that would fail for a gzipped wire body.
#[tokio::test]
async fn default_client_does_not_gzip_large_request_bodies() {
    let (server, client) = fixture().await;
    // body_string_contains matches the raw uncompressed JSON; if the SDK
    // had gzipped the body, the wire bytes would start with the gzip magic
    // 0x1f 0x8b and the substring would NOT be present, so the mock would
    // 404 and add_documents would fail — exactly the regression we're
    // pinning.
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/indexes/i_test/documents"))
        .and(header("content-type", "application/json"))
        .and(wiremock::matchers::body_string_contains("\"documents\":"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "added": 1,
            "index_id": "i_test",
            "chunk_ids": ["chunk-1"]
        })))
        .mount(&server)
        .await;

    let big_text = "abcdefghij".repeat(8 * 1024); // 80 KiB body
    let req = AddDocumentsRequest {
        documents: vec![Document {
            text: Some(big_text),
            ..Default::default()
        }],
        bulk: false,
        defer_save: false,
    };
    let resp = client
        .add_documents("i_test", req)
        .await
        .expect("default-config large POST must succeed without gzip");
    assert_eq!(resp.added, Some(1));
}

/// `compress_requests(true)` must emit `Content-Encoding: gzip` for
/// bodies above the threshold. Opt-in path for callers behind a proxy
/// that decompresses before forwarding.
#[tokio::test]
async fn compress_requests_opt_in_sets_gzip_header() {
    let server = wiremock::MockServer::start().await;
    let client = ClientBuilder::new()
        .base_url(server.uri())
        .unwrap()
        .api_key("t_test", "ak_test")
        .timeout(Duration::from_secs(5))
        .max_retries(0)
        .compress_requests(true)
        .build()
        .unwrap();

    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/indexes/i_test/documents"))
        .and(header("content-encoding", "gzip"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "added": 1,
            "index_id": "i_test",
            "chunk_ids": ["chunk-1"]
        })))
        .mount(&server)
        .await;

    let big_text = "abcdefghij".repeat(8 * 1024);
    let req = AddDocumentsRequest {
        documents: vec![Document {
            text: Some(big_text),
            ..Default::default()
        }],
        bulk: false,
        defer_save: false,
    };
    let resp = client
        .add_documents("i_test", req)
        .await
        .expect("opt-in gzip POST must reach the matched mock");
    assert_eq!(resp.added, Some(1));
}

/// Even with `compress_requests(true)`, small bodies stay uncompressed
/// because they're below the threshold. Pins the threshold semantics so
/// callers don't see surprise gzip on tiny calls.
#[tokio::test]
async fn compress_requests_opt_in_skips_small_bodies() {
    let server = wiremock::MockServer::start().await;
    let client = ClientBuilder::new()
        .base_url(server.uri())
        .unwrap()
        .api_key("t_test", "ak_test")
        .timeout(Duration::from_secs(5))
        .max_retries(0)
        .compress_requests(true)
        .build()
        .unwrap();

    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/indexes"))
        .and(header("content-type", "application/json"))
        .and(wiremock::matchers::body_partial_json(json!({
            "name": "tiny"
        })))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "id": "i_abc",
            "tenant_id": "t_test",
            "name": "tiny",
            "status": "pending",
            "num_docs": 0,
            "num_chunks": 0,
            "dimension": 0
        })))
        .mount(&server)
        .await;

    client
        .create_index(CreateIndexRequest {
            name: "tiny".into(),
            ..Default::default()
        })
        .await
        .expect("small body must skip gzip even when opt-in is set");
}

// --- api-key wire contract (v0.8.0) ----------------------------------------

/// `create_api_key` sends `{ user_id, name }` and decodes the one-time
/// secret from the server's `plaintext` JSON key (NOT `plaintext_key`).
#[tokio::test]
async fn create_api_key_parses_plaintext_field() {
    use wiremock::matchers::body_partial_json;

    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/api-keys"))
        .and(body_partial_json(
            json!({"user_id": "u_alice", "name": "ci-key"}),
        ))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "id": "k_abc",
            "name": "ci-key",
            "user_id": "u_alice",
            "plaintext": "ak_secret_value",
            "created_at": "2026-06-17T00:00:00Z",
        })))
        .mount(&server)
        .await;

    let resp = client
        .create_api_key(CreateApiKeyRequest {
            user_id: "u_alice".into(),
            name: "ci-key".into(),
            role: None,
        })
        .await
        .unwrap();
    assert_eq!(resp.id, "k_abc");
    assert_eq!(resp.name, "ci-key");
    assert_eq!(resp.user_id, "u_alice");
    assert_eq!(resp.plaintext, "ak_secret_value");
}

/// `create_api_key` request body serialises both `user_id` and `name`
/// even when `user_id` is empty. The server rejects an empty `user_id`.
#[tokio::test]
async fn create_api_key_request_serialises_both_fields() {
    let v = serde_json::to_value(CreateApiKeyRequest {
        user_id: String::new(),
        name: "label".into(),
        role: None,
    })
    .unwrap();
    assert_eq!(v, json!({"user_id": "", "name": "label"}));
}

/// `list_api_keys` reads the `api_keys` wrapper key (NOT `keys`) and the
/// per-item `name` field.
#[tokio::test]
async fn list_api_keys_parses_api_keys_wrapper() {
    let (server, client) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/v1/tenants/t_test/api-keys"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "api_keys": [
                {
                    "id": "k_abc",
                    "user_id": "u_alice",
                    "name": "ci-key",
                    "created_at": "2026-06-17T00:00:00Z",
                    "last_used_at": "2026-06-17T01:00:00Z",
                }
            ]
        })))
        .mount(&server)
        .await;

    let resp = client.list_api_keys().await.unwrap();
    assert_eq!(resp.api_keys.len(), 1);
    assert_eq!(resp.api_keys[0].id, "k_abc");
    assert_eq!(resp.api_keys[0].name, "ci-key");
    assert_eq!(resp.api_keys[0].user_id, "u_alice");
    assert_eq!(
        resp.api_keys[0].last_used_at,
        Some("2026-06-17T01:00:00Z".parse().unwrap())
    );
}

/// `revoke_api_key` issues a DELETE against the keyed path.
#[tokio::test]
async fn revoke_api_key_round_trip() {
    let (server, client) = fixture().await;
    Mock::given(method("DELETE"))
        .and(path("/v1/tenants/t_test/api-keys/k_abc"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&server)
        .await;
    client.revoke_api_key("k_abc").await.unwrap();
}

/// `MultiSearchRequest::distance_threshold` serialises when set and is
/// omitted entirely by default.
#[tokio::test]
async fn multi_search_distance_threshold_serialises_and_default_omits() {
    use graphann::MultiSearchRequest;

    let v = serde_json::to_value(MultiSearchRequest {
        query: "hi".into(),
        distance_threshold: None,
        ef_search: 0,
        end_time: None,
        include_text: false,
        k: 0,
        max_results: None,
        sources: Vec::new(),
        start_time: None,
    })
    .unwrap();
    assert!(v.get("distance_threshold").is_none());

    // 0.5 is exactly representable in f32, so the f32->f64 JSON widening
    // stays bit-identical.
    let v = serde_json::to_value(MultiSearchRequest {
        query: "hi".into(),
        distance_threshold: Some(0.5),
        ef_search: 0,
        end_time: None,
        include_text: false,
        k: 0,
        max_results: None,
        sources: Vec::new(),
        start_time: None,
    })
    .unwrap();
    assert_eq!(v["distance_threshold"], json!(0.5));
}

#[tokio::test]
#[ignore]
async fn live_smoke() {
    let base_url = match std::env::var("GRAPHANN_BASE_URL") {
        Ok(v) => v,
        Err(_) => {
            eprintln!("skipping live_smoke (GRAPHANN_BASE_URL not set)");
            return;
        }
    };
    let api_key =
        std::env::var("GRAPHANN_API_KEY").expect("GRAPHANN_API_KEY required for live test");
    let tenant_id = std::env::var("GRAPHANN_TENANT_ID").unwrap_or_else(|_| "t_smoke".into());
    let client = ClientBuilder::new()
        .base_url(&base_url)
        .unwrap()
        .api_key(&tenant_id, &api_key)
        .timeout(Duration::from_secs(10))
        .build()
        .unwrap();
    let h = client.health().await.unwrap();
    assert_eq!(h.status, Some(HealthResponseStatus::Healthy));
}

#[tokio::test]
async fn quota_exceeded_429_on_writes_is_rate_limit() {
    let (server, client) = fixture().await;
    let body = json!({"error": {"code": "quota_exceeded", "message": "Documents per index quota exceeded"}});
    for (verb, route) in [
        ("PUT", "/v1/tenants/t_test/indexes/i_abc/resources/doc-1"),
        ("POST", "/v1/orgs/org_demo/documents"),
    ] {
        Mock::given(method(verb))
            .and(path(route))
            .respond_with(ResponseTemplate::new(429).set_body_json(body.clone()))
            .mount(&server)
            .await;
    }

    let upsert: UpsertResourceRequest = serde_json::from_value(json!({"text": "alpha"})).unwrap();
    let sync: SyncDocumentsRequest = serde_json::from_value(json!({
        "documents": [{"resource_id": "r_1", "text": "alpha"}],
        "shared": true,
        "source_type": "github",
        "user_id": "u_alice"
    }))
    .unwrap();

    let errors = [
        client
            .upsert_resource("i_abc", "doc-1", upsert)
            .await
            .unwrap_err(),
        client.sync_documents("org_demo", sync).await.unwrap_err(),
    ];
    for err in errors {
        assert!(
            matches!(
                &err,
                Error::RateLimit { message: Some(m), .. } if m == "Documents per index quota exceeded"
            ),
            "{err:?}"
        );
    }
}
