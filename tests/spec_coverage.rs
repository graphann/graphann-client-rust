//! Every operation in the vendored OpenAPI spec must have an SDK method that
//! sends the spec's HTTP method and path. The table below holds one explicit
//! entry per `operationId`; a spec operation without an entry fails the test
//! by name, as does an entry whose operation left the spec.

use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

use futures::TryStreamExt;
use graphann::{Client, ListAllBackupsOptions, ListJobsFilter};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, ResponseTemplate};

const SPEC_PATHS: [&str; 2] = ["../api/openapi/spec.yaml", "api/openapi/spec.yaml"];
const HTTP_METHODS: [&str; 5] = ["get", "post", "put", "patch", "delete"];

const TENANT: &str = "t_test";
const OTHER_TENANT: &str = "t_other";
const INDEX: &str = "idx1";
const ORG: &str = "org1";
const USER: &str = "u1";
const DOC: i64 = 7;
const CHUNK: i64 = 9;

type Call = Pin<Box<dyn Future<Output = ()> + Send>>;

struct Entry {
    operation_id: &'static str,
    /// Path-parameter values this call sends, by spec parameter name.
    params: Vec<(&'static str, String)>,
    call: Box<dyn Fn(Client) -> Call>,
}

fn entry<F, Fut>(operation_id: &'static str, params: &[(&'static str, &str)], f: F) -> Entry
where
    F: Fn(Client) -> Fut + 'static,
    Fut: Future<Output = ()> + Send + 'static,
{
    Entry {
        operation_id,
        params: params.iter().map(|(k, v)| (*k, v.to_string())).collect(),
        call: Box::new(move |c| Box::pin(f(c))),
    }
}

fn body<T: DeserializeOwned>(v: Value) -> T {
    serde_json::from_value(v).expect("valid request body")
}

fn entries() -> Vec<Entry> {
    let t = ("tenantID", TENANT);
    let ot = ("tenantID", OTHER_TENANT);
    let i = ("indexID", INDEX);
    let o = ("orgID", ORG);
    let u = ("userID", USER);
    vec![
        entry("healthCheck", &[], |c| async move {
            let _ = c.health().await;
        }),
        entry("readinessCheck", &[], |c| async move {
            let _ = c.ready().await;
        }),
        entry("getLicenseStatus", &[], |c| async move {
            let _ = c.license_status().await;
        }),
        entry("getLicenseAudit", &[], |c| async move {
            let _ = c.license_audit(Some(5)).await;
        }),
        entry("listTenants", &[], |c| async move {
            let _ = c.list_tenants().await;
        }),
        entry("createTenant", &[], |c| async move {
            let _ = c.create_tenant(body(json!({"name": "New"}))).await;
        }),
        entry("getTenantQuota", &[ot], |c| async move {
            let _ = c.get_tenant_quota(OTHER_TENANT).await;
        }),
        entry("updateTenantQuota", &[ot], |c| async move {
            let _ = c
                .update_tenant_quota(OTHER_TENANT, body(json!({"max_storage_gb": 5})))
                .await;
        }),
        entry("getTenant", &[ot], |c| async move {
            let _ = c.get_tenant(OTHER_TENANT).await;
        }),
        entry("deleteTenant", &[ot], |c| async move {
            let _ = c.delete_tenant(OTHER_TENANT).await;
        }),
        entry("listIndexes", &[t], |c| async move {
            let _ = c.list_indexes().await;
        }),
        entry("createIndex", &[t], |c| async move {
            let _ = c.create_index(body(json!({"name": "idx"}))).await;
        }),
        entry("getIndex", &[t, i], |c| async move {
            let _ = c.get_index(INDEX).await;
        }),
        entry("deleteIndex", &[t, i], |c| async move {
            let _ = c.delete_index(INDEX).await;
        }),
        entry("updateIndex", &[t, i], |c| async move {
            let _ = c.update_index(INDEX, body(json!({}))).await;
        }),
        entry("getIndexStatus", &[t, i], |c| async move {
            let _ = c.get_index_status(INDEX).await;
        }),
        entry("listDocumentsByPrefix", &[t, i], |c| async move {
            let mut s = c.list_documents_with_prefix(INDEX, "p_");
            let _ = s.try_next().await;
        }),
        entry("addDocuments", &[t, i], |c| async move {
            let _ = c
                .add_documents(INDEX, body(json!({"documents": [{"text": "a"}]})))
                .await;
        }),
        entry("bulkDeleteDocuments", &[t, i], |c| async move {
            let _ = c.bulk_delete_documents(INDEX, vec![1, 2]).await;
        }),
        entry("bulkDeleteByExternalIDs", &[t, i], |c| async move {
            let _ = c.bulk_delete_by_external_ids(INDEX, vec!["a".into()]).await;
        }),
        entry(
            "upsertResource",
            &[t, i, ("resourceID", "r1")],
            |c| async move {
                let _ = c
                    .upsert_resource(INDEX, "r1", body(json!({"text": "a"})))
                    .await;
            },
        ),
        entry("getDocument", &[t, i, ("docID", "7")], |c| async move {
            let _ = c.get_document(INDEX, DOC).await;
        }),
        entry("deleteDocument", &[t, i, ("docID", "7")], |c| async move {
            let _ = c.delete_document(INDEX, DOC).await;
        }),
        entry("getChunk", &[t, i, ("chunkID", "9")], |c| async move {
            let _ = c.get_chunk(INDEX, CHUNK).await;
        }),
        // The server reads chunk_ids from the body and ignores the path id;
        // the SDK sends 0 as a placeholder.
        entry("deleteChunk", &[t, i, ("chunkID", "0")], |c| async move {
            let _ = c.delete_chunks(INDEX, vec![CHUNK]).await;
        }),
        entry("search", &[t, i], |c| async move {
            let _ = c.search(INDEX, body(json!({"query": "q"}))).await;
        }),
        entry("batchSearch", &[t, i], |c| async move {
            let _ = c
                .search_batch(INDEX, body(json!({"queries": [{"query": "q"}]})))
                .await;
        }),
        entry("compactIndex", &[t, i], |c| async move {
            let _ = c.compact_index(INDEX).await;
        }),
        entry("compactAllIndexes", &[t], |c| async move {
            let _ = c.compact_all_indexes().await;
        }),
        entry("clearIndex", &[t, i], |c| async move {
            let _ = c.clear_index(INDEX).await;
        }),
        entry("getLiveIndexStats", &[t, i], |c| async move {
            let _ = c.get_live_stats(INDEX).await;
        }),
        entry("flushIndex", &[t, i], |c| async move {
            let _ = c.flush_index(INDEX).await;
        }),
        entry("rebuildIndexGraph", &[t, i], |c| async move {
            let _ = c.rebuild_graph(INDEX).await;
        }),
        entry("importDocuments", &[t, i], |c| async move {
            let _ = c
                .import_documents(INDEX, body(json!({"documents": [{"text": "a"}]})))
                .await;
        }),
        entry("getPendingStatus", &[t, i], |c| async move {
            let _ = c.get_pending_status(INDEX).await;
        }),
        entry("clearPending", &[t, i], |c| async move {
            let _ = c.clear_pending(INDEX).await;
        }),
        entry("processPending", &[t, i], |c| async move {
            let _ = c.process_pending(INDEX).await;
        }),
        entry("syncDocuments", &[o], |c| async move {
            let _ = c
                .sync_documents(
                    ORG,
                    body(json!({
                        "user_id": USER,
                        "source_type": "github",
                        "documents": [{"resource_id": "r1", "text": "a"}]
                    })),
                )
                .await;
        }),
        entry("searchMultiIndex", &[o, u], |c| async move {
            let _ = c.multi_search(ORG, USER, body(json!({"query": "q"}))).await;
        }),
        entry("listUserIndexes", &[o, u], |c| async move {
            let _ = c.list_user_indexes(ORG, USER).await;
        }),
        entry("listSharedIndexes", &[o], |c| async move {
            let _ = c.list_shared_indexes(ORG).await;
        }),
        entry("switchEmbeddingModel", &[t, i], |c| async move {
            let _ = c
                .switch_embedding_model(INDEX, body(json!({"embedding_backend": "local_onnx", "model": "bge-small-en-v1.5", "dimension": 384})))
                .await;
        }),
        entry("listAllJobs", &[], |c| async move {
            let _ = c.list_jobs(ListJobsFilter::default()).await;
        }),
        entry("getJob", &[("jobID", "j1")], |c| async move {
            let _ = c.get_job("j1").await;
        }),
        entry("listTenantJobs", &[t], |c| async move {
            let _ = c.list_tenant_jobs(TENANT, ListJobsFilter::default()).await;
        }),
        entry("runIndexGC", &[t, i], |c| async move {
            let _ = c.run_index_gc(INDEX).await;
        }),
        entry("runGlobalGC", &[], |c| async move {
            let _ = c.run_admin_gc().await;
        }),
        entry("cleanupOrphans", &[], |c| async move {
            let _ = c.cleanup_orphans(Duration::from_secs(3600), true).await;
        }),
        entry("getEmbedSpaceAdmin", &[], |c| async move {
            let _ = c.embed_space_admin().await;
        }),
        entry("getAPIKeyStatus", &[], |c| async move {
            let _ = c.get_api_key_status().await;
        }),
        entry("listAllBackups", &[], |c| async move {
            let _ = c.list_all_backups(ListAllBackupsOptions::default()).await;
        }),
        entry("getBackupStatus", &[], |c| async move {
            let _ = c.get_backup_status().await;
        }),
        entry("listClusterNodes", &[], |c| async move {
            let _ = c.get_cluster_nodes().await;
        }),
        entry("listClusterShards", &[], |c| async move {
            let _ = c.get_cluster_shards().await;
        }),
        entry("clusterHealth", &[], |c| async move {
            let _ = c.get_cluster_health().await;
        }),
        entry("createBackup", &[t, i], |c| async move {
            let _ = c.create_backup(INDEX).await;
        }),
        entry("listBackups", &[t], |c| async move {
            let _ = c.list_backups().await;
        }),
        entry("restoreBackup", &[t, ("backupID", "b1")], |c| async move {
            let _ = c
                .restore_backup("b1", body(json!({"dest_index": "idx2"})))
                .await;
        }),
        entry("deleteBackup", &[t, ("backupID", "b1")], |c| async move {
            let _ = c.delete_backup("b1").await;
        }),
        entry("createAPIKey", &[t], |c| async move {
            let _ = c
                .create_api_key(body(json!({"name": "k", "user_id": USER})))
                .await;
        }),
        entry("listAPIKeys", &[t], |c| async move {
            let _ = c.list_api_keys().await;
        }),
        entry("revokeAPIKey", &[t, ("keyID", "k1")], |c| async move {
            let _ = c.revoke_api_key("k1").await;
        }),
        entry("deleteUser", &[t, ("userID", "u1")], |c| async move {
            let _ = c.delete_user("u1").await;
        }),
        entry("getLLMSettings", &[o], |c| async move {
            let _ = c.get_llm_settings(ORG).await;
        }),
        entry("updateLLMSettings", &[o], |c| async move {
            let _ = c.update_llm_settings(ORG, body(json!({}))).await;
        }),
        entry("deleteLLMSettings", &[o], |c| async move {
            let _ = c.delete_llm_settings(ORG).await;
        }),
    ]
}

/// operationId -> (METHOD, path template), read from the vendored spec.
fn spec_operations() -> BTreeMap<String, (String, String)> {
    let text = SPEC_PATHS
        .iter()
        .find_map(|p| std::fs::read_to_string(p).ok())
        .expect("vendored spec not found");
    let spec: Value = serde_yaml::from_str(&text).expect("spec parses");
    let mut ops = BTreeMap::new();
    for (path, item) in spec["paths"].as_object().expect("paths") {
        for method in HTTP_METHODS {
            if let Some(op) = item.get(method) {
                let id = op["operationId"].as_str().expect("operationId").to_string();
                let prev = ops.insert(id.clone(), (method.to_uppercase(), path.clone()));
                assert!(prev.is_none(), "duplicate operationId {id}");
            }
        }
    }
    ops
}

fn substitute(template: &str, params: &[(&'static str, String)]) -> String {
    let mut out = template.to_string();
    for (name, value) in params {
        out = out.replace(&format!("{{{name}}}"), value);
    }
    assert!(
        !out.contains('{'),
        "unsubstituted parameter in {out}; add it to the entry's params"
    );
    out
}

async fn mock_client() -> (MockServer, Client) {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({})))
        .mount(&server)
        .await;
    let client = Client::builder()
        .base_url(server.uri())
        .unwrap()
        .api_key(TENANT, "ak_test")
        .max_retries(0)
        .timeout(Duration::from_secs(5))
        .build()
        .unwrap();
    (server, client)
}

#[tokio::test]
async fn every_spec_operation_has_an_sdk_call_with_matching_method_and_path() {
    let spec = spec_operations();
    let entries = entries();

    let mut seen = BTreeSet::new();
    for e in &entries {
        assert!(
            seen.insert(e.operation_id),
            "duplicate entry for {}",
            e.operation_id
        );
    }
    let covered: BTreeSet<String> = seen.iter().map(|s| s.to_string()).collect();
    let in_spec: BTreeSet<String> = spec.keys().cloned().collect();
    let missing: Vec<_> = in_spec.difference(&covered).collect();
    let stale: Vec<_> = covered.difference(&in_spec).collect();
    assert!(
        missing.is_empty(),
        "spec operations without an SDK call: {missing:?}"
    );
    assert!(
        stale.is_empty(),
        "entries for operations not in the spec: {stale:?}"
    );

    for e in entries {
        let (method, template) = &spec[e.operation_id];
        let (server, client) = mock_client().await;
        (e.call)(client).await;

        let got = server.received_requests().await.expect("recording on");
        assert_eq!(
            got.len(),
            1,
            "{}: expected exactly one request, got {}",
            e.operation_id,
            got.len()
        );
        assert_eq!(
            got[0].method.as_str(),
            method,
            "{}: wrong HTTP method",
            e.operation_id
        );
        assert_eq!(
            got[0].url.path(),
            substitute(template, &e.params),
            "{}: path does not match template {template}",
            e.operation_id
        );
    }
}

#[tokio::test]
async fn spec_covers_the_expected_operation_count() {
    // Guards the loader itself: a parse that silently drops operations would
    // otherwise shrink both sides of the set comparison together.
    assert_eq!(spec_operations().len(), 66);
}
