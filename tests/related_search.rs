//! Related search (`related_to`, `hops`, `fanout`, `novel_only`, `diversity`),
//! the walk fields on results, and the node admin token header.

mod common;

use graphann::{BatchSearchRequest, SearchRequest, SearchRequestGroupBy};
use serde_json::json;
use wiremock::matchers::{body_partial_json, header, method, path};
use wiremock::{Mock, ResponseTemplate};

use common::fixture;

const SEARCH_PATH: &str = "/v1/tenants/t_test/indexes/idx/search";

#[test]
fn request_carries_the_five_related_fields() {
    let req: SearchRequest = serde_json::from_value(json!({
        "related_to": "doc-1",
        "hops": 2,
        "fanout": 5,
        "novel_only": true,
        "diversity": 0.25
    }))
    .unwrap();
    let wire = serde_json::to_value(&req).unwrap();
    assert_eq!(wire["related_to"], "doc-1");
    assert_eq!(wire["hops"], 2);
    assert_eq!(wire["fanout"], 5);
    assert_eq!(wire["novel_only"], true);
    assert_eq!(wire["diversity"], 0.25);
}

#[test]
fn plain_search_omits_related_fields() {
    // The server rejects hops/fanout/novel_only/diversity without related_to,
    // so an unset request must not serialise any of them.
    let wire = serde_json::to_value(SearchRequest {
        query: Some("q".into()),
        ..Default::default()
    })
    .unwrap();
    for key in ["related_to", "hops", "fanout", "novel_only", "diversity"] {
        assert!(wire.get(key).is_none(), "{key} must be omitted when unset");
    }
}

#[tokio::test]
async fn related_search_posts_related_to_without_query() {
    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path(SEARCH_PATH))
        .and(body_partial_json(json!({
            "related_to": "doc-1",
            "hops": 3,
            "fanout": 50,
            "novel_only": true,
            "diversity": 0.5
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"results": [], "total": 0})))
        .expect(1)
        .mount(&server)
        .await;

    let req: SearchRequest = serde_json::from_value(json!({
        "related_to": "doc-1",
        "hops": 3,
        "fanout": 50,
        "novel_only": true,
        "diversity": 0.5
    }))
    .unwrap();
    client.search("idx", req).await.unwrap();
}

#[tokio::test]
async fn response_deserializes_walk_fields() {
    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path(SEARCH_PATH))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "results": [{
                "id": "doc-3",
                "score": 0.5,
                "path": [{"id": "doc-2", "score": 0.9}, {"id": "doc-3", "score": 0.8}],
                "support": 4,
                "direct_score": 0.31
            }],
            "total": 1,
            "exhaustive": true,
            "shards_probed": 2
        })))
        .mount(&server)
        .await;

    let resp = client
        .search("idx", SearchRequest::default())
        .await
        .unwrap();
    assert_eq!(resp.exhaustive, Some(true));
    assert_eq!(resp.shards_probed, Some(2));
    let hit = &resp.results[0];
    assert_eq!(hit.support, Some(4));
    assert_eq!(hit.direct_score, Some(0.31));
    assert_eq!(hit.path.len(), 2);
    assert_eq!(hit.path[0].id.as_deref(), Some("doc-2"));
    assert_eq!(hit.path[1].score, Some(0.8));
}

#[tokio::test]
async fn response_without_walk_fields_still_deserializes() {
    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path(SEARCH_PATH))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({"results": [{"id": "a", "score": 1.0}], "total": 1})),
        )
        .mount(&server)
        .await;
    let resp = client
        .search("idx", SearchRequest::default())
        .await
        .unwrap();
    assert_eq!(resp.exhaustive, None);
    assert_eq!(resp.shards_probed, None);
    assert!(resp.results[0].path.is_empty());
    assert_eq!(resp.results[0].direct_score, None);
}

#[tokio::test]
async fn batch_items_carry_grouping_and_related_fields_and_exhaustive() {
    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/indexes/idx/search/batch"))
        .and(body_partial_json(json!({
            "queries": [
                {"query": "q", "group_by": "document", "max_per_doc": 2},
                {"related_to": "doc-1", "hops": 2}
            ]
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "responses": [
                {"results": [], "total": 0},
                {"results": [], "total": 0, "exhaustive": false}
            ]
        })))
        .expect(1)
        .mount(&server)
        .await;

    let queries: Vec<SearchRequest> = vec![
        SearchRequest {
            query: Some("q".into()),
            group_by: Some(SearchRequestGroupBy::Document),
            max_per_doc: std::num::NonZeroU64::new(2),
            ..Default::default()
        },
        serde_json::from_value(json!({"related_to": "doc-1", "hops": 2})).unwrap(),
    ];
    let resp = client
        .search_batch("idx", BatchSearchRequest { queries })
        .await
        .unwrap();
    assert_eq!(resp.responses[0].exhaustive, None);
    assert_eq!(resp.responses[1].exhaustive, Some(false));
}

#[tokio::test]
async fn admin_token_is_sent_as_header_and_redacted_in_debug() {
    let server = wiremock::MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/admin/api-key-status"))
        .and(header(
            "X-GraphANN-Admin-Token",
            "admin-token-0123456789abcdef",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({})))
        .expect(1)
        .mount(&server)
        .await;
    let client = graphann::ClientBuilder::new()
        .base_url(server.uri())
        .unwrap()
        .admin_token("admin-token-0123456789abcdef")
        .max_retries(0)
        .build()
        .unwrap();
    let _ = client.get_api_key_status().await;
    assert!(!format!("{client:?}").contains("admin-token-0123456789abcdef"));
}

#[tokio::test]
async fn admin_token_header_absent_by_default() {
    let (server, client) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/health"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"status": "ok"})))
        .mount(&server)
        .await;
    let _ = client.health().await;
    let reqs = server.received_requests().await.unwrap();
    assert!(!reqs[0].headers.contains_key("x-graphann-admin-token"));
}
