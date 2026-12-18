//! `Index.cluster` totals and the cluster scope of the job list.

mod common;

use graphann::{JobStatus, ListClusterJobsFilter};
use serde_json::json;
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, ResponseTemplate};

use common::fixture;

fn index_body() -> serde_json::Value {
    json!({
        "id": "i_abc",
        "tenant_id": "t_test",
        "name": "docs",
        "status": "ready",
        "num_docs": 120,
        "num_chunks": 900,
        "dimension": 384
    })
}

#[tokio::test]
async fn get_index_decodes_cluster_totals() {
    let (server, client) = fixture().await;
    let mut body = index_body();
    body["cluster"] = json!({
        "documents": 240, "chunks": 1800, "bytes": 73400320,
        "shards_total": 2, "shards_ok": 1, "partial": true
    });
    Mock::given(method("GET"))
        .and(path("/v1/tenants/t_test/indexes/i_abc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .mount(&server)
        .await;

    let got = client.get_index("i_abc").await.unwrap();
    let cluster = got.cluster.expect("cluster totals");
    assert_eq!(cluster.documents, 240);
    assert_eq!(cluster.chunks, 1800);
    assert_eq!(cluster.bytes, 73_400_320);
    assert_eq!((cluster.shards_total, cluster.shards_ok), (2, 1));
    assert!(cluster.partial);
}

#[tokio::test]
async fn get_index_cluster_absent_on_older_server() {
    let (server, client) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/v1/tenants/t_test/indexes/i_abc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(index_body()))
        .mount(&server)
        .await;

    let got = client.get_index("i_abc").await.unwrap();
    assert!(got.cluster.is_none());
}

#[tokio::test]
async fn list_cluster_jobs_sends_scope_and_decodes_nodes() {
    let (server, client) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/v1/jobs"))
        .and(query_param("scope", "cluster"))
        .and(query_param("status", "running"))
        .and(query_param("limit", "25"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "jobs": [
                {"job_id": "j2", "kind": "compaction", "status": "running", "node": "node-b"},
                {"job_id": "j1", "kind": "backup", "status": "completed", "node": "node-a"}
            ],
            "nodes_down": ["node-c"],
            "total": 2, "nodes_total": 3, "nodes_ok": 2, "partial": true
        })))
        .mount(&server)
        .await;

    let got = client
        .list_cluster_jobs(ListClusterJobsFilter {
            status: Some(JobStatus::Running),
            limit: Some(25),
        })
        .await
        .unwrap();
    assert_eq!(got.jobs.len(), 2);
    assert_eq!(got.jobs[0].node.as_deref(), Some("node-b"));
    assert_eq!(got.nodes_down, vec!["node-c"]);
    assert_eq!((got.total, got.nodes_total, got.nodes_ok), (2, 3, 2));
    assert!(got.partial);

    let requests = server.received_requests().await.unwrap();
    assert!(requests[0]
        .url
        .query()
        .is_some_and(|q| !q.contains("cursor")));
}

#[tokio::test]
async fn list_cluster_jobs_single_node_local_list() {
    let (server, client) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/v1/jobs"))
        .and(query_param("scope", "cluster"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "jobs": [], "nodes_down": [], "total": 0, "nodes_total": 0, "nodes_ok": 0, "partial": false
        })))
        .mount(&server)
        .await;

    let got = client
        .list_cluster_jobs(ListClusterJobsFilter::default())
        .await
        .unwrap();
    assert!(got.jobs.is_empty());
    assert!(!got.partial);
}
