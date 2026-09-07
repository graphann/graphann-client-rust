//! Regressions for the public HTTP compatibility contract.

mod common;

use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use graphann::{
    BatchSearchRequest, CacheConfig, ClientBuilder, SearchRequest, UpsertResourceRequest,
};
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::Notify;
use wiremock::matchers::{body_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn cache_config() -> CacheConfig {
    CacheConfig {
        capacity: NonZeroUsize::new(16).unwrap(),
        ttl: Duration::from_secs(60),
    }
}

#[tokio::test]
async fn search_preserves_shards_and_arbitrary_metadata_through_cache() {
    let server = MockServer::start().await;
    let client = ClientBuilder::new()
        .base_url(server.uri())
        .unwrap()
        .api_key("t_test", "ak_test")
        .cache(cache_config())
        .build()
        .unwrap();
    let metadata = json!({"repo_id":"repo", "custom":{"nested":[true,42]}, "nullable":null});
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/indexes/i/search"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "results":[{"id":"a", "metadata":metadata}], "total":1,
            "partial":true, "shards_total":3, "shards_ok":2,
            "degraded_shards":["shard-2"], "rerank_applied":false
        })))
        .expect(1)
        .mount(&server)
        .await;
    for _ in 0..2 {
        let response = client.search("i", SearchRequest::default()).await.unwrap();
        assert_eq!(response.partial, Some(true));
        assert_eq!(response.shards_total, Some(3));
        assert_eq!(response.shards_ok, Some(2));
        assert_eq!(response.degraded_shards, vec!["shard-2"]);
        assert_eq!(response.rerank_applied, Some(false));
        assert_eq!(
            serde_json::to_value(&response.results[0].metadata).unwrap(),
            metadata
        );
    }
}

#[tokio::test]
async fn external_id_deletion_preserves_per_id_counts() {
    let (server, client) = common::fixture().await;
    Mock::given(method("DELETE"))
        .and(path(
            "/v1/tenants/t_test/indexes/i/documents/by-external-id",
        ))
        .and(body_json(json!({"external_ids":["folder/a", "missing"]})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "index_id":"i", "documents_deleted":1, "chunks_deleted":3,
            "deleted_per_id":{"folder/a":3,"missing":0}
        })))
        .mount(&server)
        .await;
    let response = client
        .bulk_delete_by_external_ids("i", vec!["folder/a".into(), "missing".into()])
        .await
        .unwrap();
    assert_eq!(response.documents_deleted, Some(1));
    assert_eq!(response.chunks_deleted, Some(3));
    assert_eq!(response.deleted_per_id.get("folder/a"), Some(&3));
    assert_eq!(response.deleted_per_id.get("missing"), Some(&0));
    #[cfg(feature = "blocking")]
    {
        let response = tokio::task::spawn_blocking(move || {
            let client = graphann::blocking::BlockingClient::new(client).unwrap();
            client
                .bulk_delete_by_external_ids("i", vec!["folder/a".into(), "missing".into()])
                .unwrap()
        })
        .await
        .unwrap();
        assert_eq!(response.chunks_deleted, Some(3));
        assert_eq!(response.deleted_per_id.get("folder/a"), Some(&3));
    }
}

#[tokio::test]
async fn identifiers_are_single_path_segments() {
    let server = MockServer::start().await;
    let client = ClientBuilder::new()
        .base_url(server.uri())
        .unwrap()
        .api_key("tenant/with?reserved#%", "ak_test")
        .build()
        .unwrap();
    Mock::given(method("PUT"))
        .and(path("/v1/tenants/tenant%2Fwith%3Freserved%23%25/indexes/index%2Fid/resources/folder%2Ffile%3F%23%25%20%C3%A9.txt"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"resource_id":"folder/file?#% é.txt"})))
        .expect(1).mount(&server).await;
    let req: UpsertResourceRequest = serde_json::from_value(json!({"text":"payload"})).unwrap();
    let response = client
        .upsert_resource("index/id", "folder/file?#% é.txt", req)
        .await
        .unwrap();
    assert_eq!(
        response.resource_id.as_deref(),
        Some("folder/file?#% é.txt")
    );
    let requests = server.received_requests().await.unwrap();
    assert!(requests[0].url.query().is_none());
    assert!(requests[0].url.fragment().is_none());
}

#[tokio::test]
async fn only_successful_mutations_invalidate_all_searches() {
    let server = MockServer::start().await;
    let client = ClientBuilder::new()
        .base_url(server.uri())
        .unwrap()
        .api_key("t_test", "ak_test")
        .cache(cache_config())
        .max_retries(0)
        .build()
        .unwrap();
    let count = Arc::new(AtomicUsize::new(0));
    let observed = count.clone();
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/indexes/i/search"))
        .respond_with(move |_: &wiremock::Request| {
            let n = observed.fetch_add(1, Ordering::SeqCst) + 1;
            ResponseTemplate::new(200).set_body_json(json!({"results":[],"total":n}))
        })
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/indexes/i/search/batch"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"responses":[]})))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/v1/tenants/t_test/indexes/missing"))
        .respond_with(ResponseTemplate::new(404))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/v1/tenants/t_test/indexes/other"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&server)
        .await;
    assert_eq!(
        client
            .search("i", SearchRequest::default())
            .await
            .unwrap()
            .total,
        Some(1)
    );
    client
        .search_batch(
            "i",
            BatchSearchRequest {
                queries: vec![SearchRequest::default()],
            },
        )
        .await
        .unwrap();
    assert!(client.delete_index("missing").await.is_err());
    assert_eq!(
        client
            .search("i", SearchRequest::default())
            .await
            .unwrap()
            .total,
        Some(1)
    );
    client.delete_index("other").await.unwrap();
    assert_eq!(
        client
            .search("i", SearchRequest::default())
            .await
            .unwrap()
            .total,
        Some(2)
    );
    assert_eq!(count.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn mutation_isolates_old_flights_and_prevents_stale_cache_refill() {
    for (cache, singleflight) in [(true, true), (true, false), (false, true)] {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let started = Arc::new(Notify::new());
        let release = Arc::new(Notify::new());
        let searches = Arc::new(AtomicUsize::new(0));
        let server_started = started.clone();
        let server_release = release.clone();
        let server_searches = searches.clone();
        let server = tokio::spawn(async move {
            loop {
                let (mut socket, _) = listener.accept().await.unwrap();
                let started = server_started.clone();
                let release = server_release.clone();
                let searches = server_searches.clone();
                tokio::spawn(async move {
                    let mut headers = Vec::new();
                    while !headers.ends_with(b"\r\n\r\n") {
                        headers.push(socket.read_u8().await.unwrap());
                    }
                    let headers = String::from_utf8(headers).unwrap();
                    let len = headers
                        .lines()
                        .find_map(|line| {
                            let (name, value) = line.split_once(':')?;
                            name.eq_ignore_ascii_case("content-length")
                                .then(|| value.trim().parse::<usize>().unwrap())
                        })
                        .unwrap_or(0);
                    socket.read_exact(&mut vec![0; len]).await.unwrap();
                    let body = if headers.starts_with("POST ") {
                        let n = searches.fetch_add(1, Ordering::SeqCst);
                        if n == 0 {
                            started.notify_one();
                            release.notified().await;
                        }
                        json!({"results":[{"id": if n == 0 { "old" } else { "fresh" }}],"total":1})
                            .to_string()
                    } else {
                        "{}".to_string()
                    };
                    let response = format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body);
                    socket.write_all(response.as_bytes()).await.unwrap();
                });
            }
        });
        let mut builder = ClientBuilder::new()
            .base_url(format!("http://{address}"))
            .unwrap()
            .api_key("t_test", "ak_test")
            .singleflight(singleflight)
            .max_retries(0);
        if cache {
            builder = builder.cache(cache_config());
        }
        let client = builder.build().unwrap();
        let old_client = client.clone();
        let old = tokio::spawn(async move {
            old_client
                .search("i", SearchRequest::default())
                .await
                .unwrap()
        });
        tokio::time::timeout(Duration::from_secs(5), started.notified())
            .await
            .unwrap();
        client.delete_index("other").await.unwrap();
        let fresh = tokio::time::timeout(
            Duration::from_secs(2),
            client.search("i", SearchRequest::default()),
        )
        .await;
        release.notify_one();
        let old = old.await.unwrap();
        assert_eq!(old.results[0].id.as_deref(), Some("old"));
        assert_eq!(
            fresh.unwrap().unwrap().results[0].id.as_deref(),
            Some("fresh")
        );
        assert_eq!(
            client
                .search("i", SearchRequest::default())
                .await
                .unwrap()
                .results[0]
                .id
                .as_deref(),
            Some("fresh")
        );
        assert_eq!(searches.load(Ordering::SeqCst), if cache { 2 } else { 3 });
        server.abort();
    }
}
