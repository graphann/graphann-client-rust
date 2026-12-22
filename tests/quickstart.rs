//! The quickstart runs as printed against a mocked server.

use std::sync::Mutex;

use serde_json::{json, Value};
use wiremock::matchers::{method, path, path_regex};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[path = "../examples/quickstart.rs"]
mod quickstart;

async fn mount(server: &MockServer, verb: &str, route: &str, status: u16, body: Value) {
    Mock::given(method(verb))
        .and(path_regex(route))
        .respond_with(ResponseTemplate::new(status).set_body_json(body))
        .mount(server)
        .await;
}

const ADMIN_TOKEN: &str = "node-admin-token";
const TENANT_KEY: &str = "ak_quickstart_secret_0123456789";
const CHILD: &str = "QUICKSTART_OUTPUT_CHILD";

/// The quickstart reads process-wide environment variables.
static ENV: Mutex<()> = Mutex::new(());

fn start_server(runtime: &tokio::runtime::Runtime, mint_status: u16) -> MockServer {
    let minted = if mint_status == 201 {
        json!({
            "id": "key_1", "name": "quickstart demo", "user_id": "u_quickstart",
            "plaintext": TENANT_KEY, "created_at": "2026-12-22T00:00:00Z"
        })
    } else {
        json!({"error": {"code": "forbidden", "message": "node admin required"}})
    };
    runtime.block_on(async {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/health"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"status": "healthy"})))
            .mount(&server)
            .await;
        mount(&server, "POST", "^/v1/tenants$", 201, json!({"id": "t_1"})).await;
        mount(&server, "POST", "/api-keys$", mint_status, minted).await;
        mount(&server, "POST", "/indexes$", 201, json!({"id": "i_1"})).await;
        mount(&server, "PUT", "/resources/", 200, json!({})).await;
        mount(&server, "POST", "/documents$", 200, json!({"added": 10})).await;
        mount(&server, "POST", "/search$", 200, json!({"results": []})).await;
        mount(
            &server,
            "PATCH",
            "/embedding-model$",
            202,
            json!({"job_id": "j"}),
        )
        .await;
        server
    })
}

/// Returns the (admin token, API key) headers of the last request to `route`.
fn auth_headers(requests: &[wiremock::Request], route: &str) -> (Option<String>, Option<String>) {
    let request = requests
        .iter()
        .rfind(|r| r.url.path().ends_with(route))
        .unwrap();
    let header = |name: &str| {
        request
            .headers
            .get(name)
            .map(|v| v.to_str().unwrap().to_string())
    };
    (header("x-graphann-admin-token"), header("x-api-key"))
}

fn run_with_admin_token(mint_status: u16) -> Vec<wiremock::Request> {
    let _env = ENV.lock().unwrap_or_else(|e| e.into_inner());
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let server = start_server(&runtime, mint_status);
    std::env::set_var("GRAPHANN_BASE_URL", server.uri());
    std::env::set_var("GRAPHANN_ADMIN_KEY", ADMIN_TOKEN);
    std::env::remove_var("GRAPHANN_TENANT_ID");
    std::env::remove_var("GRAPHANN_API_KEY");
    quickstart::main().unwrap();
    runtime.block_on(server.received_requests()).unwrap()
}

#[test]
fn admin_token_creates_the_tenant_and_its_key_does_the_rest() {
    let requests = run_with_admin_token(201);
    let token = Some(ADMIN_TOKEN.to_string());
    assert_eq!(auth_headers(&requests, "/v1/tenants"), (token, None));
    assert_eq!(
        auth_headers(&requests, "/search"),
        (None, Some(TENANT_KEY.into()))
    );
}

#[test]
fn admin_token_stays_in_use_when_the_key_is_refused() {
    let requests = run_with_admin_token(403);
    let token = Some(ADMIN_TOKEN.to_string());
    assert_eq!(auth_headers(&requests, "/search"), (token, None));
}

#[test]
fn second_run_does_not_collide() {
    let _env = ENV.lock().unwrap_or_else(|e| e.into_inner());
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let server = start_server(&runtime, 201);

    std::env::set_var("GRAPHANN_BASE_URL", server.uri());
    std::env::remove_var("GRAPHANN_ADMIN_KEY");
    std::env::remove_var("GRAPHANN_TENANT_ID");
    std::env::remove_var("GRAPHANN_API_KEY");
    quickstart::main().unwrap();
    std::thread::sleep(std::time::Duration::from_millis(5));
    quickstart::main().unwrap();

    let requests = runtime.block_on(server.received_requests()).unwrap();
    assert!(requests
        .iter()
        .all(|r| !r.headers.contains_key("x-api-key")));
    let bodies = |route: &str| -> Vec<Value> {
        requests
            .iter()
            .filter(|r| r.method.as_str() == "POST" && r.url.path().ends_with(route))
            .map(|r| serde_json::from_slice(&r.body).unwrap())
            .collect()
    };
    let tenants = bodies("/v1/tenants");
    assert_eq!(tenants.len(), 2);
    assert_ne!(tenants[0]["id"], tenants[1]["id"]);
    assert!(bodies("/indexes").iter().all(|b| b.get("id").is_none()));
}

/// `println!` output is not visible in-process, so the test runs itself as a child.
#[test]
fn output_holds_no_credentials() {
    if std::env::var_os(CHILD).is_some() {
        quickstart::main().unwrap();
        return;
    }
    let runtime = tokio::runtime::Runtime::new().unwrap();
    for mint_status in [201, 403] {
        let server = start_server(&runtime, mint_status);
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "output_holds_no_credentials", "--nocapture"])
            .env(CHILD, "1")
            .env("GRAPHANN_BASE_URL", server.uri())
            .env("GRAPHANN_ADMIN_KEY", ADMIN_TOKEN)
            .env_remove("GRAPHANN_TENANT_ID")
            .env_remove("GRAPHANN_API_KEY")
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&output.stdout).into_owned()
            + &String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{text}");
        assert!(text.contains("re-searching after swap"), "{text}");
        assert!(!text.contains(ADMIN_TOKEN), "{text}");
        assert!(!text.contains(TENANT_KEY), "{text}");
    }
}
