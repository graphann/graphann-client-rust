# graphann

Official Rust client SDK for the [GraphANN](https://graphann.com) vector
database.

GraphANN is a storage-efficient vector database; this crate is the
public client surface for the same HTTP API the official Go, Python,
and TypeScript SDKs speak. Pick whichever language fits the host
service.

## Install

Install the v0.20.0 GitHub release with a tagged Git dependency. This crate
is distributed through GitHub, not crates.io.

```toml
[dependencies]
graphann = { git = "https://github.com/graphann/graphann-client-rust", tag = "v0.20.0" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

The crate ships with `rustls`-backed TLS by default; if you prefer the
host's native stack, pull in the `native-tls` feature instead. Add the
`blocking` feature when you need a sync client and `metrics` to plumb
in a metrics hook.

## Quickstart

```rust,no_run
use std::time::Duration;

use graphann::{ClientBuilder, SearchRequest};

#[tokio::main]
async fn main() -> Result<(), graphann::Error> {
    let client = ClientBuilder::new()
        .base_url("https://api.graphann.com")?
        .api_key("t_xyz789", "ak_demo")
        .timeout(Duration::from_secs(30))
        .max_retries(3)
        .build()?;

    let _health = client.health().await?;

    let req = SearchRequest {
        query: Some("hello".into()),
        k: 10,
        ..Default::default()
    };
    let _results = client.search("i_abc123", req).await?;

    // Optional cross-encoder reranking. No-op against servers without
    // a `--reranker-url` configured; safe to set unconditionally.
    let req = SearchRequest {
        query: Some("what does the standard say about audit trails?".into()),
        k: 10,
        rerank: true,                  // opt in per query
        candidate_k: Some(50),         // HNSW pool size before rerank (default max(4*k, 50))
        rerank_k: Some(10),            // post-rerank result count (default k)
        ..Default::default()
    };
    let response = client.search("i_abc123", req).await?;
    for hit in &response.results {
        // hit.score is always cosine similarity. hit.rerank_score is
        // Some only when the server actually reranked this entry.
        // Response fields are optional in the OpenAPI spec, so they arrive
        // as `Option`.
        let id = hit.id.clone().unwrap_or_default();
        let cosine = hit.score.unwrap_or_default();
        match hit.rerank_score {
            Some(s) => println!("{id}: rerank={s:.3} cosine={cosine:.3}"),
            None    => println!("{id}: cosine={cosine:.3}"),
        }
    }

    Ok(())
}
```

A more substantial example — tenant + index + ingest + search + hot
model swap — lives in [`examples/quickstart.rs`](examples/quickstart.rs).
Run it against a local server with:

```bash
GRAPHANN_BASE_URL=http://localhost:38888 \
GRAPHANN_ADMIN_KEY=<node admin token> \
cargo run --example quickstart
```

Set `GRAPHANN_ADMIN_KEY` when the server requires the node admin token to
create a tenant. This is the case with `--strict-auth`, or when an admin token
is configured and any tenant has a key. The example creates the tenant
with the token, mints a tenant key and then uses only that key. It ignores the
token when you set both `GRAPHANN_TENANT_ID` and `GRAPHANN_API_KEY`.

The node admin token passes every tenant check on the node, so it reads and
changes the data of all tenants. Keep it with the operator, and give
applications a tenant key. The server answers 401 to a wrong token.

## Cargo features

| Feature      | Default | Description                                          |
|--------------|---------|------------------------------------------------------|
| `rustls`     | yes     | TLS via rustls (no OpenSSL).                         |
| `native-tls` | no      | TLS via the host's native stack.                     |
| `blocking`   | no      | Synchronous `BlockingClient` alongside the async API.|
| `metrics`    | no      | Pluggable metrics hook (see `MetricsHook`).          |

## API surface

```text
Health        health, ready, version
Tenants       list_tenants, create_tenant, get_tenant, delete_tenant,
              get_tenant_quota, update_tenant_quota
Indexes       list_indexes, create_index, get_index, delete_index, update_index,
              clear_index, compact_index, compact_all_indexes, flush_index,
              rebuild_graph, get_live_stats, get_index_status
Documents     add_documents, import_documents, get_pending_status, process_pending,
              clear_pending, get_document, delete_document, bulk_delete_documents,
              bulk_delete_by_external_ids, get_chunk, get_chunk_by_uuid,
              delete_chunks,
              list_documents / list_documents_with_prefix /
              list_documents_with_options (Stream), cleanup_orphans
Search        search (text via `query`, vector via `vector`), search_batch, multi_search
Jobs          switch_embedding_model, get_job, list_jobs, list_cluster_jobs, list_tenant_jobs
Cluster       get_cluster_nodes, get_cluster_shards, get_cluster_health
LLM Settings  get_llm_settings, update_llm_settings, delete_llm_settings
API Keys      create_api_key, list_api_keys, revoke_api_key, delete_user
Backups       list_backups, create_backup, delete_backup, restore_backup,
              list_all_backups (admin, keyset cursor), get_backup_status (admin)
License       license_status, license_audit
Admin         embed_space_admin, get_api_key_status, cleanup_orphans, run_admin_gc
```

Set the node admin token with `ClientBuilder::admin_token(...)`; it is sent as
`X-GraphANN-Admin-Token`.

Admin routes (`get_api_key_status`, `list_all_backups`, `get_backup_status`,
`update_tenant_quota`) need the node admin token. `list_all_backups` and
`get_backup_status` exist only when the server runs with `--backup-dir` or
`--backup-s3-bucket`.
`list_all_backups` pages by keyset: pass the previous page's `next_cursor`
in `ListAllBackupsOptions::cursor` until it comes back empty.

```rust,no_run
use graphann::{Client, ListAllBackupsOptions};

# async fn run(client: Client) -> Result<(), graphann::Error> {
let mut opts = ListAllBackupsOptions { limit: Some(100), ..Default::default() };
loop {
    let page = client.list_all_backups(opts.clone()).await?;
    for row in &page.backups {
        println!("{} {} {} bytes", row.id, row.index_name, row.total_size);
    }
    if page.next_cursor.is_empty() {
        break;
    }
    opts.cursor = Some(page.next_cursor);
}
# Ok(())
# }
```

`SearchRequest` accepts `group_by: Some(SearchRequestGroupBy::Document)` with
`max_per_doc` (at least 1) to cap chunks per source document. For related
search, set `related_to` (no `query` or `vector`) plus optional `hops`,
`fanout`, `novel_only` and `diversity`; walk results carry `path`, `support`
and `direct_score`. See `AGENTS.md` for an example.
`CreateIndexRequest` accepts `chunk_size` and `chunk_overlap` (supply both),
and `CreateApiKeyRequest` accepts an optional `role`.

`list_documents` returns a `futures::Stream<Item = Result<Page<T>, Error>>`
so you can iterate cursors with the standard streams toolkit:

```rust,no_run
use futures::TryStreamExt;
# async fn run(client: graphann::Client) -> Result<(), graphann::Error> {
let mut stream = client.list_documents("i_abc123");
while let Some(page) = stream.try_next().await? {
    for doc in page.items {
        println!("{}", doc.id.unwrap_or_default());
    }
}
# Ok(()) }
```

## Generated types

Every request/response type in [`graphann::types`](src/types.rs) is generated
from the OpenAPI spec vendored at `api/openapi/spec.yaml`
into [`src/generated/mod.rs`](src/generated/mod.rs). That file is **not
hand-edited** — the hand-written ergonomics (client, transport, retry,
cache, single-flight, pagination, error taxonomy) live alongside it and are
never regenerated.

The generator and staleness tests prefer `api/openapi/spec.yaml` in this
crate root, then the shared `../api/openapi/spec.yaml` in the SDK monorepo.
Set `GRAPHANN_SPEC` to override the input path. Generated headers use the
same portable schema name in either layout.

```bash
scripts/regenerate.sh           # regenerate from the vendored spec
scripts/regenerate.sh --sync    # re-vendor the spec from the server repo first
scripts/regenerate.sh --check   # fail if the committed output is stale
```

`cargo test` runs the same check by default via
`tests/generated_staleness.rs`, which re-runs the generator in-process and
byte-compares the result. It fails if the generated file was hand-edited or
the spec changed without regenerating.

## Reliability and back-pressure

- Connection pooling, `tcp_nodelay`, configurable connect timeout and
  pool idle TTL out of the box.
- Honours `Retry-After` on `429 Too Many Requests` and `503 Service
  Unavailable`.
- Does not retry a 429 with the code `quota_exceeded`.
- Falls back to exponential backoff with deterministic jitter on
  retryable transport / status errors.
- Optional request-body gzip above 64 KiB, **opt-in** via
  `ClientBuilder::compress_requests(true)` (off by default — the stock
  graphann server does not decode gzipped request bodies).
- Optional LRU + TTL response cache. Successful mutations invalidate all entries;
  pre-mutation searches cannot refill the cache or serve later callers through
  singleflight. Read-only search POSTs do not invalidate it. Use
  `client.invalidate_cache()` after changes made outside this client.
- Optional Tokio-backed singleflight coalesces identical concurrent
  search calls into one HTTP roundtrip.
- All HTTP requests carry the SDK user-agent
  `graphann-rust/<version> (rustc/<rustc>; <os>/<arch>)`.

## Logging

Internal events are emitted via [`tracing`]. Install a subscriber in
your binary (the SDK does not).

```rust
tracing_subscriber::fmt::init();
```

## License

Commercial — see [`LICENSE`](LICENSE) at the repo root for terms.

[`tracing`]: https://docs.rs/tracing
