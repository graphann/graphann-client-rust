//! Quickstart example.
//!
//! Walks through the full happy path:
//!
//! 1. Build a client
//! 2. Create a tenant
//! 3. Create an index and upsert a resource
//! 4. Ingest 10 documents
//! 5. Search
//! 6. Trigger a hot embedding-model swap
//! 7. Re-search after the swap
//!
//! Run with:
//!
//! ```bash
//! GRAPHANN_BASE_URL=http://localhost:38888 \
//! cargo run --example quickstart
//! ```
//!
//! Set both `GRAPHANN_TENANT_ID` and `GRAPHANN_API_KEY` to use a tenant that
//! has keys. The example then ignores `GRAPHANN_ADMIN_KEY`.
//!
//! Without them the example creates a new tenant. Set `GRAPHANN_ADMIN_KEY` to
//! the node admin token when the server requires one. The example then mints a
//! key for the new tenant and uses only that key.

use std::env;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use graphann::{
    AddDocumentsRequest, ClientBuilder, CreateApiKeyRequest, CreateApiKeyRequestRole,
    CreateIndexRequest, CreateTenantRequest, Document, Error, SearchRequest,
    SwitchEmbeddingModelRequest, SwitchEmbeddingModelRequestEmbeddingBackend,
    UpsertResourceRequest,
};

#[tokio::main]
pub(crate) async fn main() -> Result<(), Error> {
    let base_url =
        env::var("GRAPHANN_BASE_URL").unwrap_or_else(|_| "http://localhost:38888".into());
    let existing = env::var("GRAPHANN_TENANT_ID")
        .ok()
        .zip(env::var("GRAPHANN_API_KEY").ok());

    let admin_token = env::var("GRAPHANN_ADMIN_KEY")
        .ok()
        .filter(|token| !token.is_empty() && existing.is_none());

    let new_builder = || -> Result<ClientBuilder, Error> {
        Ok(ClientBuilder::new()
            .base_url(&base_url)?
            .timeout(Duration::from_secs(30))
            .max_retries(3))
    };
    let mut builder = new_builder()?;
    if let Some((tenant_id, api_key)) = &existing {
        builder = builder.api_key(tenant_id, api_key);
    }
    if let Some(token) = &admin_token {
        builder = builder.admin_token(token);
    }
    let client = builder.build()?;

    println!("checking server health");
    let health = client.health().await?;
    println!("  -> {:?}", health.status);

    println!("resolving tenant");
    let (tenant_id, tenant_name) = match &existing {
        Some((tenant_id, _)) => {
            let tenant = client.get_tenant(tenant_id).await?;
            (tenant.id, tenant.name)
        }
        None => {
            // An existing ID answers 409 without the node admin token.
            let suffix = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis();
            let tenant = client
                .create_tenant(CreateTenantRequest {
                    id: Some(format!("t_quickstart_{suffix}")),
                    name: "quickstart".into(),
                })
                .await?;
            (tenant.id, tenant.name)
        }
    };
    let tenant_id = tenant_id.unwrap_or_default();
    println!("  -> {} ({})", tenant_id, tenant_name.unwrap_or_default());
    let mut client = client.with_tenant_id(&tenant_id);

    if admin_token.is_some() {
        println!("creating API key");
        let minted = client
            .create_api_key(CreateApiKeyRequest {
                name: "quickstart demo".into(),
                user_id: "u_quickstart".into(),
                role: Some(CreateApiKeyRequestRole::Admin),
            })
            .await;
        match minted {
            Ok(key) => {
                println!("  -> {}", key.id);
                client = new_builder()?.api_key(&tenant_id, key.plaintext).build()?;
            }
            Err(e) => println!("  -> {e} (the example continues with the admin token)"),
        }
    }

    println!("creating index");
    let index = client
        .create_index(CreateIndexRequest {
            name: "quickstart-index".into(),
            description: Some("Demo index".into()),
            ..Default::default()
        })
        .await?;
    // Every response field is optional in the spec, so pin the id once and
    // reuse the `&str` for the rest of the walkthrough.
    let index_id = index.id.clone().unwrap_or_default();
    println!("  -> {} ({})", index_id, index.name.unwrap_or_default());

    println!("upserting resource");
    let upserted = client
        .upsert_resource(
            &index_id,
            "resource-quickstart",
            UpsertResourceRequest {
                text: "GraphANN stores graph topology, not embeddings.".into(),
                metadata: [("src".to_string(), "quickstart".into())].into(),
                commit_sha: None,
                external_id: None,
                file_path: None,
                owner_user_id: None,
                repo_id: None,
                source_type: None,
                title: None,
                url: None,
            },
        )
        .await?;
    println!(
        "  -> {} op={:?} added={:?} tombstoned={:?}",
        upserted.resource_id.unwrap_or_default(),
        upserted.operation,
        upserted.chunks_added,
        upserted.chunks_tombstoned
    );

    println!("ingesting 10 documents");
    let docs: Vec<Document> = (0..10)
        .map(|i| Document {
            id: Some(format!("doc-{i}")),
            text: Some(format!(
                "Document number {i} mentions cats, vectors, and storage savings."
            )),
            ..Default::default()
        })
        .collect();
    let added = client
        .add_documents(
            &index_id,
            AddDocumentsRequest {
                documents: docs,
                bulk: false,
                defer_save: false,
            },
        )
        .await?;
    println!("  -> added {:?} chunks", added.added);

    println!("waiting for index to settle");
    tokio::time::sleep(Duration::from_secs(2)).await;

    println!("searching");
    let results = client
        .search(
            &index_id,
            SearchRequest {
                query: Some("cats".into()),
                k: 5,
                ..Default::default()
            },
        )
        .await?;
    println!("  -> {:?} results", results.total);
    for r in &results.results {
        println!(
            "    {} ({:.3})",
            r.id.clone().unwrap_or_default(),
            r.score.unwrap_or_default()
        );
    }

    println!("switching embedding model");
    match client
        .switch_embedding_model(
            &index_id,
            SwitchEmbeddingModelRequest {
                embedding_backend: SwitchEmbeddingModelRequestEmbeddingBackend::Ollama,
                // `model` is pattern-validated by the spec, so it is parsed
                // rather than converted infallibly.
                model: "nomic-embed-text".parse().expect("valid model id"),
                dimension: 768.try_into().expect("768 is non-zero"),
                endpoint_override: None,
                api_key: None,
            },
        )
        .await
    {
        Ok(job) => println!("  -> queued job {:?}", job.job_id),
        Err(e) => println!("  -> swap unavailable: {e}"),
    }

    // Invalidate the SDK's response cache so post-swap searches don't
    // hand back stale embeddings (no-op if caching is disabled).
    client.invalidate_cache();

    println!("re-searching after swap");
    let results = client
        .search(
            &index_id,
            SearchRequest {
                query: Some("storage savings".into()),
                k: 5,
                ..Default::default()
            },
        )
        .await?;
    println!("  -> {:?} results", results.total);

    Ok(())
}
