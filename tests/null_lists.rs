//! The server encodes an unset list as `null`. Every list reads it as empty.

mod common;

use common::fixture;
use serde_json::{json, Value};
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, ResponseTemplate};

use graphann::generated;

async fn answer(server: &MockServer, body: Value) {
    server.reset().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .mount(server)
        .await;
}

#[tokio::test]
async fn calls_read_null_lists_as_empty() {
    let (server, client) = fixture().await;

    answer(&server, json!({"backups": null})).await;
    assert!(client.list_backups().await.unwrap().backups.is_empty());

    answer(&server, json!({"chunk_ids": null})).await;
    let processed = client.process_pending("i").await.unwrap();
    assert!(processed.chunk_ids.is_empty());

    answer(&server, json!({"api_keys": null})).await;
    assert!(client.list_api_keys().await.unwrap().api_keys.is_empty());

    answer(&server, json!({"documents": null})).await;
    let page = futures::TryStreamExt::try_next(&mut client.list_documents("i"))
        .await
        .unwrap()
        .unwrap();
    assert!(page.items.is_empty());

    answer(
        &server,
        json!({"shards": [{"replicas": null, "zone_placement": null}]}),
    )
    .await;
    let shards = client.get_cluster_shards().await.unwrap().shards;
    assert!(shards[0].replicas.is_empty() && shards[0].zone_placement.is_empty());

    answer(&server, json!({"responses": [{"results": null}]})).await;
    let batch = serde_json::from_value(json!({"queries": [{"query": "q"}]})).unwrap();
    let batch = client.search_batch("i", batch).await.unwrap();
    assert!(batch.responses[0].results.is_empty());

    answer(&server, Value::Null).await;
    assert!(client.license_audit(None).await.unwrap().is_empty());
}

#[test]
fn a_missing_required_list_is_still_an_error() {
    assert!(serde_json::from_value::<generated::ListApiKeysResponse>(json!({})).is_err());
}

/// Covers list fields that no call above reaches, and any that a new spec adds.
#[test]
fn every_generated_collection_accepts_null() {
    let source = include_str!("../src/generated/mod.rs");
    let lines: Vec<_> = source.lines().map(str::trim).collect();
    let mut seen = 0;
    for (i, line) in lines.iter().enumerate() {
        let collection =
            line.contains(": ::std::vec::Vec<") || line.contains(": ::std::collections::HashMap<");
        if !line.starts_with("pub ") || line.starts_with("pub fn") || !collection {
            continue;
        }
        seen += 1;
        let attrs = lines[..i]
            .iter()
            .rev()
            .take_while(|l| l.starts_with('#') || !l.ends_with(','));
        assert!(
            attrs.clone().any(|l| l.contains("null_as_default")),
            "{line}"
        );
    }
    assert!(seen > 50, "found {seen} collection fields");
}
