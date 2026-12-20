//! API key operations on a cluster: 409 and 503 with `Retry-After`.

use std::time::Duration;

use graphann::{ClientBuilder, CreateApiKeyRequest, Error};
use serde_json::json;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

async fn no_retry_client() -> (MockServer, graphann::Client) {
    let server = MockServer::start().await;
    let client = ClientBuilder::new()
        .base_url(server.uri())
        .unwrap()
        .api_key("t_test", "ak_test")
        .timeout(Duration::from_secs(5))
        .max_retries(0)
        .build()
        .unwrap();
    (server, client)
}

fn refusal(status: u16, code: &str) -> ResponseTemplate {
    ResponseTemplate::new(status).set_body_json(json!({
        "error": {"code": code, "message": "refused"}
    }))
}

fn create_request() -> CreateApiKeyRequest {
    CreateApiKeyRequest {
        user_id: "u_alice".into(),
        name: "ci-key".into(),
        role: None,
    }
}

#[tokio::test]
async fn create_api_key_conflict_maps_to_conflict() {
    let (server, client) = no_retry_client().await;
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/api-keys"))
        .respond_with(refusal(409, "conflict"))
        .mount(&server)
        .await;

    let err = client.create_api_key(create_request()).await.unwrap_err();
    assert!(matches!(err, Error::Conflict(_)), "got {err:?}");
}

#[tokio::test]
async fn create_api_key_unavailable_keeps_retry_after() {
    let (server, client) = no_retry_client().await;
    Mock::given(method("POST"))
        .and(path("/v1/tenants/t_test/api-keys"))
        .respond_with(refusal(503, "service_unavailable").insert_header("Retry-After", "3"))
        .mount(&server)
        .await;

    let err = client.create_api_key(create_request()).await.unwrap_err();
    assert!(
        matches!(err, Error::ServiceUnavailable { .. }),
        "got {err:?}"
    );
    assert_eq!(err.retry_after(), Some(Duration::from_secs(3)));
    assert!(err.is_retryable());
}

#[tokio::test]
async fn delete_user_sends_delete_and_returns_unit() {
    let (server, client) = no_retry_client().await;
    Mock::given(method("DELETE"))
        .and(path("/v1/tenants/t_test/users/u_alice"))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&server)
        .await;

    client.delete_user("u_alice").await.unwrap();
}

#[tokio::test]
async fn delete_user_not_found_maps_to_not_found() {
    let (server, client) = no_retry_client().await;
    Mock::given(method("DELETE"))
        .and(path("/v1/tenants/t_test/users/u_gone"))
        .respond_with(refusal(404, "not_found"))
        .mount(&server)
        .await;

    let err = client.delete_user("u_gone").await.unwrap_err();
    assert!(matches!(err, Error::NotFound(_)), "got {err:?}");
}

#[tokio::test]
async fn delete_user_unavailable_keeps_retry_after() {
    let (server, client) = no_retry_client().await;
    Mock::given(method("DELETE"))
        .and(path("/v1/tenants/t_test/users/u_alice"))
        .respond_with(refusal(503, "service_unavailable").insert_header("Retry-After", "3"))
        .mount(&server)
        .await;

    let err = client.delete_user("u_alice").await.unwrap_err();
    assert!(
        matches!(err, Error::ServiceUnavailable { .. }),
        "got {err:?}"
    );
    assert_eq!(err.retry_after(), Some(Duration::from_secs(3)));
}

#[tokio::test]
async fn revoke_api_key_unavailable_keeps_retry_after() {
    let (server, client) = no_retry_client().await;
    Mock::given(method("DELETE"))
        .and(path("/v1/tenants/t_test/api-keys/k_abc"))
        .respond_with(refusal(503, "service_unavailable").insert_header("Retry-After", "3"))
        .mount(&server)
        .await;

    let err = client.revoke_api_key("k_abc").await.unwrap_err();
    assert!(
        matches!(err, Error::ServiceUnavailable { .. }),
        "got {err:?}"
    );
    assert_eq!(err.retry_after(), Some(Duration::from_secs(3)));
}
