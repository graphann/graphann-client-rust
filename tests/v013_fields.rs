//! Request encoding and response decoding of the v0.13.0 server fields:
//! `context_budget`, `min_score`, `recency`, citations, per-index reranker and
//! chunker settings, the external chunker wire types and `stale_files`.

mod common;

use std::time::Duration;

use graphann::{
    BatchSearchRequest, CleanupOrphansOptions, ContextBudget, ContextInfoTokenCountSource,
    CreateIndexRequest, ExternalChunkerRequest, ExternalChunkerResponse, Index, RecencyBoost,
    SearchRequest, SearchRequestMinScoreOn, SearchResponse, UpdateIndexRequest,
};
use serde_json::json;
use wiremock::matchers::{body_partial_json, method, path, query_param, query_param_is_missing};
use wiremock::{Mock, ResponseTemplate};

use common::fixture;

const SEARCH_PATH: &str = "/v1/tenants/t_test/indexes/idx/search";

fn context_json() -> serde_json::Value {
    json!({
        "token_count_source": "local_tokenizer",
        "budget": 2000,
        "tokens_used": 7,
        "candidates": 10,
        "dropped_duplicates": 1,
        "dropped_over_budget": 2
    })
}

#[test]
fn search_request_omits_new_fields_when_unset() {
    let wire = serde_json::to_value(SearchRequest {
        query: Some("q".into()),
        ..Default::default()
    })
    .unwrap();
    for key in ["context_budget", "min_score", "min_score_on", "recency"] {
        assert!(wire.get(key).is_none(), "{key} must be omitted when unset");
    }
}

#[test]
fn search_request_encodes_new_fields() {
    let wire = serde_json::to_value(SearchRequest {
        query: Some("q".into()),
        context_budget: Some(ContextBudget {
            tokens: std::num::NonZeroU64::new(2000).unwrap(),
        }),
        min_score: Some(0.0),
        min_score_on: Some(SearchRequestMinScoreOn::RerankScore),
        recency: Some(RecencyBoost {
            field: "at".into(),
            half_life: "24h".into(),
            weight: 0.5,
        }),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(wire["context_budget"], json!({"tokens": 2000}));
    assert_eq!(wire["min_score"], 0.0);
    assert_eq!(wire["min_score_on"], "rerank_score");
    assert_eq!(
        wire["recency"],
        json!({"field": "at", "half_life": "24h", "weight": 0.5})
    );
}

#[tokio::test]
async fn search_posts_new_fields_and_decodes_the_response() {
    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path(SEARCH_PATH))
        .and(body_partial_json(json!({
            "context_budget": {"tokens": 2000},
            "min_score": 0.5,
            "min_score_on": "score"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "results": [{
                "id": "d1",
                "text": "Alpha beta. Gamma delta.",
                "score": 0.61,
                "tokens": 7,
                "cite": [{"text": "Gamma delta.", "start": 12, "end": 24}]
            }],
            "total": 1,
            "answerable": true,
            "min_score_applied": true,
            "recency_applied": true,
            "context": context_json()
        })))
        .expect(1)
        .mount(&server)
        .await;

    let resp = client
        .search(
            "idx",
            SearchRequest {
                query: Some("q".into()),
                context_budget: Some(ContextBudget {
                    tokens: std::num::NonZeroU64::new(2000).unwrap(),
                }),
                min_score: Some(0.5),
                min_score_on: Some(SearchRequestMinScoreOn::Score),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(resp.answerable, Some(true));
    assert_eq!(resp.min_score_applied, Some(true));
    assert_eq!(resp.recency_applied, Some(true));
    let ctx = resp.context.as_ref().unwrap();
    assert_eq!(ctx.tokens_used, 7);
    assert_eq!(ctx.dropped_over_budget, 2);
    assert_eq!(
        ctx.token_count_source,
        ContextInfoTokenCountSource::LocalTokenizer
    );
    let hit = &resp.results[0];
    assert_eq!(hit.tokens, Some(7));
    assert_eq!(hit.cite.len(), 1);
    assert_eq!(hit.cite[0].text, "Gamma delta.");
    assert_eq!((hit.cite[0].start, hit.cite[0].end), (12, 24));
}

#[test]
fn response_without_new_fields_decodes() {
    let resp: SearchResponse =
        serde_json::from_value(json!({"results": [{"id": "a", "score": 0.9}], "total": 1}))
            .unwrap();
    assert!(resp.answerable.is_none());
    assert!(resp.min_score_applied.is_none());
    assert!(resp.recency_applied.is_none());
    assert!(resp.context.is_none());
    assert!(resp.results[0].cite.is_empty());
    assert!(resp.results[0].tokens.is_none());
}

#[tokio::test]
async fn batch_search_carries_min_score_and_decodes_result_fields() {
    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/indexes/idx/search/batch"))
        .and(body_partial_json(json!({
            "queries": [{"query": "q", "min_score": 0.4, "min_score_on": "score"}]
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "responses": [{
                "results": [],
                "total": 0,
                "answerable": false,
                "min_score_applied": true,
                "context": context_json()
            }]
        })))
        .expect(1)
        .mount(&server)
        .await;

    let resp = client
        .search_batch(
            "idx",
            BatchSearchRequest {
                queries: vec![SearchRequest {
                    query: Some("q".into()),
                    min_score: Some(0.4),
                    min_score_on: Some(SearchRequestMinScoreOn::Score),
                    ..Default::default()
                }],
            },
        )
        .await
        .unwrap();
    let item = &resp.responses[0];
    assert_eq!(item.answerable, Some(false));
    assert_eq!(item.min_score_applied, Some(true));
    assert_eq!(item.context.as_ref().unwrap().candidates, 10);
}

#[test]
fn index_requests_omit_external_service_fields_when_unset() {
    let create = serde_json::to_value(
        serde_json::from_value::<CreateIndexRequest>(json!({"name": "n"})).unwrap(),
    )
    .unwrap();
    for key in [
        "reranker_url",
        "reranker_model",
        "reranker_api_key_env",
        "chunker_url",
        "chunker_api_key_env",
        "chunker_timeout_ms",
        "chunker_max_chunks",
    ] {
        assert!(create.get(key).is_none(), "create: {key} must be omitted");
    }
    let update = serde_json::to_value(UpdateIndexRequest::default()).unwrap();
    assert_eq!(update, json!({}));
}

#[test]
fn create_index_request_encodes_external_services() {
    let req: CreateIndexRequest = serde_json::from_value(json!({
        "name": "n",
        "reranker_url": "https://rr.internal/v1/rerank",
        "reranker_model": "bge",
        "reranker_api_key_env": "RR_KEY",
        "chunker_url": "https://ch.internal/split",
        "chunker_api_key_env": "CH_KEY",
        "chunker_timeout_ms": 5000,
        "chunker_max_chunks": 500
    }))
    .unwrap();
    let wire = serde_json::to_value(&req).unwrap();
    assert_eq!(wire["reranker_url"], "https://rr.internal/v1/rerank");
    assert_eq!(wire["reranker_model"], "bge");
    assert_eq!(wire["reranker_api_key_env"], "RR_KEY");
    assert_eq!(wire["chunker_url"], "https://ch.internal/split");
    assert_eq!(wire["chunker_api_key_env"], "CH_KEY");
    assert_eq!(wire["chunker_timeout_ms"], 5000);
    assert_eq!(wire["chunker_max_chunks"], 500);
}

#[test]
fn update_index_request_sends_empty_and_zero_values() {
    let req = UpdateIndexRequest {
        chunker_url: Some(String::new()),
        reranker_url: Some(String::new()),
        chunker_timeout_ms: Some(0),
        ..Default::default()
    };
    let wire = serde_json::to_value(&req).unwrap();
    assert_eq!(
        wire,
        json!({"chunker_url": "", "reranker_url": "", "chunker_timeout_ms": 0})
    );
}

#[test]
fn index_decodes_external_service_fields() {
    let ix: Index = serde_json::from_value(json!({
        "id": "i",
        "reranker_url": "https://rr/v1/rerank",
        "reranker_model": "bge",
        "reranker_api_key_env": "RR_KEY",
        "chunker_url": "https://ch/split",
        "chunker_api_key_env": "CH_KEY",
        "chunker_timeout_ms": 5000,
        "chunker_max_chunks": 500
    }))
    .unwrap();
    assert_eq!(ix.reranker_url.as_deref(), Some("https://rr/v1/rerank"));
    assert_eq!(ix.reranker_model.as_deref(), Some("bge"));
    assert_eq!(ix.chunker_timeout_ms, Some(5000));
    assert_eq!(ix.chunker_max_chunks, Some(500));
}

#[test]
fn external_chunker_wire_types() {
    let req = serde_json::to_value(ExternalChunkerRequest {
        text: "hello".into(),
        chunk_size: 0,
        chunk_overlap: 0,
    })
    .unwrap();
    assert_eq!(
        req,
        json!({"text": "hello", "chunk_size": 0, "chunk_overlap": 0})
    );
    let resp: ExternalChunkerResponse = serde_json::from_value(
        json!({"chunks": [{"text": "a", "start": 0, "end": 1}, {"text": "b"}]}),
    )
    .unwrap();
    assert_eq!(resp.chunks.len(), 2);
    assert_eq!(resp.chunks[0].end, Some(1));
    assert!(resp.chunks[1].start.is_none());
}

#[tokio::test]
async fn cleanup_orphans_sends_stale_files_and_decodes_the_sweep() {
    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/admin/cleanup-orphans"))
        .and(query_param("stale_files", "false"))
        .and(query_param("dry_run", "true"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "removed": [],
            "freed_bytes": 0,
            "min_age": "1h0m0s",
            "dry_run": true,
            "stale_files": {
                "removed": ["/data/x.part"],
                "freed_bytes": 42,
                "failed": 1,
                "protected": 2,
                "error": "boom"
            }
        })))
        .expect(1)
        .mount(&server)
        .await;

    let resp = client
        .cleanup_orphans_with_options(CleanupOrphansOptions {
            dry_run: true,
            stale_files: Some(false),
            ..Default::default()
        })
        .await
        .unwrap();
    let sf = resp.stale_files.expect("stale_files");
    assert_eq!(sf.removed, vec!["/data/x.part".to_string()]);
    assert_eq!((sf.freed_bytes, sf.failed, sf.protected), (42, 1, 2));
    assert_eq!(sf.error.as_deref(), Some("boom"));
}

#[tokio::test]
async fn cleanup_orphans_decodes_reembed_spills_and_defaults_to_empty() {
    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/admin/cleanup-orphans"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "removed": [], "freed_bytes": 7, "min_age": "1h0m0s", "dry_run": false,
            "reembed_spills": ["/data/.reembed-resume/t/i"]
        })))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/admin/cleanup-orphans"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "removed": [], "freed_bytes": 0, "min_age": "1h0m0s", "dry_run": false
        })))
        .mount(&server)
        .await;

    let with = client.cleanup_orphans(Duration::ZERO, false).await.unwrap();
    assert_eq!(
        with.reembed_spills,
        vec!["/data/.reembed-resume/t/i".to_string()]
    );
    let without = client.cleanup_orphans(Duration::ZERO, false).await.unwrap();
    assert!(without.reembed_spills.is_empty());
}

#[tokio::test]
async fn cleanup_orphans_legacy_call_omits_stale_files() {
    let (server, client) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/v1/admin/cleanup-orphans"))
        .and(query_param_is_missing("stale_files"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "removed": [], "freed_bytes": 0, "min_age": "1h0m0s", "dry_run": false
        })))
        .expect(1)
        .mount(&server)
        .await;

    let resp = client
        .cleanup_orphans(Duration::from_secs(0), false)
        .await
        .unwrap();
    assert!(resp.stale_files.is_none());
}

#[test]
fn metadata_filter_operator_objects_are_sent_unchanged() {
    let filter: graphann::SearchFilter = serde_json::from_value(json!({
        "metadata_filter": {
            "at": {"$gte": "2026-11-03T00:00:00Z"},
            "severity": {"$in": [3, 4]},
            "team": "core"
        }
    }))
    .unwrap();
    let wire = serde_json::to_value(&filter).unwrap();
    assert_eq!(
        wire["metadata_filter"],
        json!({
            "at": {"$gte": "2026-11-03T00:00:00Z"},
            "severity": {"$in": [3, 4]},
            "team": "core"
        })
    );
}

#[test]
fn create_index_request_default_sets_only_the_name() {
    let wire = serde_json::to_value(CreateIndexRequest {
        name: "n".into(),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(wire, json!({"name": "n"}));
}

mod validation {
    use std::num::NonZeroU64;

    use graphann::{
        BatchSearchRequest, ContextBudget, Error, SearchRequest, SearchRequestMinScoreOn,
    };
    use wiremock::matchers::method;
    use wiremock::{Mock, ResponseTemplate};

    use super::fixture;

    fn budget(tokens: u64) -> Option<ContextBudget> {
        Some(ContextBudget {
            tokens: NonZeroU64::new(tokens).unwrap(),
        })
    }

    fn query(f: impl FnOnce(&mut SearchRequest)) -> SearchRequest {
        let mut req = SearchRequest {
            query: Some("q".into()),
            ..Default::default()
        };
        f(&mut req);
        req
    }

    fn message(err: Error) -> String {
        match err {
            Error::Other(m) => m,
            other => panic!("expected Error::Other, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn invalid_options_are_refused_before_a_request_is_sent() {
        let (server, client) = fixture().await;
        Mock::given(method("POST"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(serde_json::json!({"results": [], "total": 0})),
            )
            .expect(0)
            .mount(&server)
            .await;

        let cases = [
            (
                query(|r| r.min_score_on = Some(SearchRequestMinScoreOn::Score)),
                "min_score_on requires min_score",
            ),
            (query(|r| r.min_score = Some(0.3)), "requires min_score_on"),
            (
                query(|r| {
                    r.min_score = Some(f32::NAN);
                    r.min_score_on = Some(SearchRequestMinScoreOn::Score);
                }),
                "finite",
            ),
            (
                query(|r| r.context_budget = budget(32769)),
                "between 1 and 32768",
            ),
        ];
        for (req, want) in cases {
            let msg = message(client.search("idx", req).await.unwrap_err());
            assert!(msg.contains(want), "{msg} should contain {want}");
        }

        let batch = BatchSearchRequest {
            queries: vec![query(|_| {}), query(|r| r.context_budget = budget(40000))],
        };
        let msg = message(client.search_batch("idx", batch).await.unwrap_err());
        assert!(msg.contains("queries[1]"), "{msg}");
    }

    #[tokio::test]
    async fn valid_options_and_the_edges_are_sent() {
        let (server, client) = fixture().await;
        Mock::given(method("POST"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(serde_json::json!({"results": [], "total": 0, "responses": []})),
            )
            .expect(5)
            .mount(&server)
            .await;

        for req in [
            query(|r| r.context_budget = budget(1)),
            query(|r| r.context_budget = budget(32768)),
            query(|r| {
                r.min_score = Some(0.0);
                r.min_score_on = Some(SearchRequestMinScoreOn::RerankScore);
            }),
        ] {
            client.search("idx", req).await.unwrap();
        }
        let ok = BatchSearchRequest {
            queries: vec![query(|r| {
                r.min_score = Some(0.4);
                r.min_score_on = Some(SearchRequestMinScoreOn::Score);
            })],
        };
        client.search_batch("idx", ok).await.unwrap();
        client.search("idx", query(|_| {})).await.unwrap();
    }
}

mod null_results {
    //! Servers before the GRAPH-392 fix send `"results": null` for a search, a
    //! one-hop related search and an org multi-search with no hits.

    use graphann::{MultiSearchRequest, SearchRequest};
    use serde_json::json;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, ResponseTemplate};

    use super::fixture;

    #[tokio::test]
    async fn search_decodes_null_results_as_empty() {
        let (server, client) = fixture().await;
        Mock::given(method("POST"))
            .and(path("/v1/tenants/t_test/indexes/idx/search"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({"results": null, "total": 0})),
            )
            .expect(2)
            .mount(&server)
            .await;

        for req in [
            SearchRequest {
                query: Some("q".into()),
                ..Default::default()
            },
            SearchRequest {
                related_to: Some("doc-1".into()),
                ..Default::default()
            },
        ] {
            let resp = client.search("idx", req).await.unwrap();
            assert!(resp.results.is_empty());
            assert_eq!(resp.total, Some(0));
        }
    }

    #[tokio::test]
    async fn multi_search_decodes_null_results_as_empty() {
        let (server, client) = fixture().await;
        Mock::given(method("POST"))
            .and(path("/v1/orgs/o1/users/u1/search"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(
                    json!({"results": null, "total": 0, "query": "q", "org_id": "o1"}),
                ),
            )
            .mount(&server)
            .await;

        let req: MultiSearchRequest = serde_json::from_value(json!({"query": "q"})).unwrap();
        let resp = client.multi_search("o1", "u1", req).await.unwrap();
        assert!(resp.results.is_empty());
        assert_eq!(resp.org_id.as_deref(), Some("o1"));
    }
}
