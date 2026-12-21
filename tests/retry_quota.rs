mod common;

use graphann::Error;
use wiremock::matchers::{method, path};
use wiremock::{Mock, ResponseTemplate};

async fn requests_for(code: &str) -> usize {
    let (server, client) = common::fixture().await;
    Mock::given(method("GET"))
        .and(path("/v1/tenants"))
        .respond_with(ResponseTemplate::new(429).set_body_json(serde_json::json!({
            "error": {"code": code, "message": "refused"}
        })))
        .mount(&server)
        .await;

    let err = client.list_tenants().await.unwrap_err();
    assert!(matches!(err, Error::RateLimit { .. }), "{err:?}");
    server.received_requests().await.unwrap().len()
}

#[tokio::test]
async fn quota_429_is_sent_once() {
    assert_eq!(requests_for("quota_exceeded").await, 1);
}

#[tokio::test]
async fn rate_limit_429_is_retried() {
    assert_eq!(requests_for("rate_limited").await, 3);
}
