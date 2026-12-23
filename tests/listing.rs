//! Document listing over several shards: cursors, repeats, refusals.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use futures::{StreamExt, TryStreamExt};
use graphann::{Client, ClientBuilder, DocumentEntry, Error, Page};
use serde_json::{json, Value};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

const UNIQUE_IDS: [&str; 6] = ["a", "b", "c", "d", "bb", "e"];

/// A listing that loses shard-1 on its second page. The later pages are
/// empty, repeat an ID and are short. The last page has an empty cursor.
fn page(cursor: &str) -> Value {
    match cursor {
        "" => json!({"documents": [{"id": "a"}, {"id": "b"}], "next_cursor": "c1",
            "partial": false, "shards_total": 2, "shards_ok": 2}),
        "c1" => json!({"documents": [{"id": "c"}, {"id": "d"}], "next_cursor": "c2",
            "partial": true, "shards_total": 2, "shards_ok": 1, "degraded_shards": ["shard-1"]}),
        "c2" => json!({"documents": [], "next_cursor": "c3",
            "partial": false, "shards_total": 2, "shards_ok": 2}),
        "c3" => json!({"documents": [{"id": "bb"}, {"id": "c"}], "next_cursor": "c4",
            "partial": false, "shards_total": 2, "shards_ok": 2}),
        "c4" => json!({"documents": [{"id": "e"}], "next_cursor": "",
            "partial": false, "shards_total": 2, "shards_ok": 2}),
        other => panic!("unexpected cursor {other:?}"),
    }
}

fn stalled() -> Value {
    json!({"partial": true, "shards_total": 2, "shards_ok": 0,
        "degraded_shards": ["shard-0", "shard-1"]})
}

fn refusal(status: u16, retry_after: &str) -> ResponseTemplate {
    let error = if status == 503 {
        json!({"code": "service_unavailable", "message": "refused", "details": stalled()})
    } else {
        json!({"code": "rate_limited", "message": "refused"})
    };
    ResponseTemplate::new(status)
        .insert_header("Retry-After", retry_after)
        .set_body_json(json!({ "error": error }))
}

/// Serves [`page`] and records the cursors. `refused` maps a request number,
/// from 1, to its answer.
struct Listing {
    cursors: Arc<Mutex<Vec<String>>>,
    refused: HashMap<usize, ResponseTemplate>,
}

impl Respond for Listing {
    fn respond(&self, request: &Request) -> ResponseTemplate {
        let cursor = request
            .url
            .query_pairs()
            .find(|(key, _)| key == "cursor")
            .map(|(_, value)| value.into_owned())
            .unwrap_or_default();
        let mut cursors = self.cursors.lock().unwrap();
        cursors.push(cursor.clone());
        // A client that ignores the end would otherwise never stop.
        assert!(cursors.len() < 20, "too many requests: {cursors:?}");
        self.refused
            .get(&cursors.len())
            .cloned()
            .unwrap_or_else(|| ResponseTemplate::new(200).set_body_json(page(&cursor)))
    }
}

async fn serve(
    max_retries: u32,
    refused: impl IntoIterator<Item = (usize, ResponseTemplate)>,
) -> (MockServer, Client, Arc<Mutex<Vec<String>>>) {
    let server = MockServer::start().await;
    let cursors = Arc::new(Mutex::new(Vec::new()));
    Mock::given(method("GET"))
        .and(path("/v1/tenants/t_test/indexes/i_abc/documents"))
        .respond_with(Listing {
            cursors: cursors.clone(),
            refused: refused.into_iter().collect(),
        })
        .mount(&server)
        .await;
    let client = ClientBuilder::new()
        .base_url(server.uri())
        .unwrap()
        .api_key("t_test", "ak_test")
        .max_retries(max_retries)
        .retry_base(Duration::from_millis(1))
        .build()
        .unwrap();
    (server, client, cursors)
}

fn ids(pages: &[Page<DocumentEntry>]) -> Vec<&str> {
    pages
        .iter()
        .flat_map(|p| &p.items)
        .filter_map(|d| d.id.as_deref())
        .collect()
}

#[tokio::test]
async fn follows_the_cursor_past_an_empty_page_and_drops_repeats() {
    let (_server, client, cursors) = serve(0, []).await;
    let pages: Vec<_> = client
        .list_documents("i_abc")
        .take(10)
        .try_collect()
        .await
        .unwrap();
    assert_eq!(ids(&pages), UNIQUE_IDS);
    assert_eq!(*cursors.lock().unwrap(), ["", "c1", "c2", "c3", "c4"]);
}

#[tokio::test]
async fn repeats_the_cursor_after_retry_after() {
    for status in [429, 503] {
        let (_server, client, cursors) = serve(1, [(2, refusal(status, "1"))]).await;
        let start = Instant::now();
        let pages: Vec<_> = client
            .list_documents("i_abc")
            .take(10)
            .try_collect()
            .await
            .unwrap();
        assert!(start.elapsed() >= Duration::from_secs(1), "status {status}");
        assert_eq!(ids(&pages), UNIQUE_IDS);
        assert_eq!(*cursors.lock().unwrap(), ["", "c1", "c1", "c2", "c3", "c4"]);
    }
}

#[tokio::test]
async fn a_dropped_listing_stops_the_retry_after_wait() {
    let (_server, client, cursors) = serve(3, [(1, refusal(503, "30"))]).await;
    let mut pages = client.list_documents("i_abc");
    let wait = tokio::time::timeout(Duration::from_millis(200), pages.next()).await;
    assert!(wait.is_err());
    drop(pages);
    assert_eq!(cursors.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn reports_the_shards_of_each_page() {
    let (_server, client, _cursors) = serve(0, []).await;
    let pages: Vec<_> = client.list_documents("i_abc").try_collect().await.unwrap();
    let partial: Vec<_> = pages
        .iter()
        .map(|p| p.shards.as_ref().map(|s| s.partial))
        .collect();
    assert_eq!(
        partial,
        [
            Some(false),
            Some(true),
            Some(false),
            Some(false),
            Some(false)
        ]
    );
    let lost = pages[1].shards.as_ref().unwrap();
    assert_eq!((lost.shards_total, lost.shards_ok), (2, 1));
    assert_eq!(lost.degraded_shards, ["shard-1"]);
}

#[tokio::test]
async fn an_index_with_one_shard_has_no_shard_status() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"documents": [{"id": "a"}]})))
        .mount(&server)
        .await;
    let client = ClientBuilder::new()
        .base_url(server.uri())
        .unwrap()
        .api_key("t_test", "ak_test")
        .build()
        .unwrap();
    let pages: Vec<_> = client.list_documents("i_abc").try_collect().await.unwrap();
    assert_eq!(ids(&pages), ["a"]);
    assert!(pages[0].shards.is_none());
}

#[tokio::test]
async fn resume_continues_with_the_same_cursor() {
    let (_server, client, cursors) =
        serve(0, [(1, refusal(429, "1")), (4, refusal(503, "1"))]).await;
    let mut stream = client.list_documents("i_abc");
    let mut pages = Vec::new();
    let mut errors = Vec::new();
    loop {
        match stream.try_next().await {
            Ok(Some(page)) => pages.push(page),
            Ok(None) => break,
            Err(err) => {
                assert!(
                    stream.next().await.is_none(),
                    "the stream ends until resume"
                );
                errors.push(err);
                stream.resume();
            }
        }
    }
    assert!(matches!(errors[0], Error::RateLimit { .. }));
    assert_eq!(errors[1].retry_after(), Some(Duration::from_secs(1)));
    let Error::ServiceUnavailable { details, .. } = &errors[1] else {
        panic!("got {:?}", errors[1]);
    };
    assert_eq!(details.as_ref(), Some(&stalled()));
    assert_eq!(ids(&pages), UNIQUE_IDS);
    assert_eq!(
        *cursors.lock().unwrap(),
        ["", "", "c1", "c2", "c2", "c3", "c4"]
    );

    stream.resume();
    assert!(
        stream.next().await.is_none(),
        "a complete listing stays complete"
    );
}
