# AGENTS.md — graphann Rust SDK

LLM-usage guide for coding agents driving the `graphann` crate. Every
snippet below uses real method names and field names from `src/`. Do not
invent methods. When unsure, check `src/types.rs` (wire types) and the
per-module method files (`src/{tenants,indexes,documents,search,apikey}.rs`).

## Install

```toml
[dependencies]
graphann = { git = "https://github.com/graphann/graphann-client-rust", tag = "v0.21.0" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

Default TLS is `rustls`. Use the `native-tls` feature for the host stack,
`blocking` for `BlockingClient`, `metrics` for the `MetricsHook`.

## Client construction and auth

`ClientBuilder` is the only constructor. `base_url` is fallible (URL
parse); `api_key(tenant_id, api_key)` sets the tenant scope used by every
tenant-scoped call plus the `X-Tenant-ID` / `X-API-Key` headers.
`admin_token(token)` sets the `X-GraphANN-Admin-Token` header for node-level
routes (the server's `--admin-token`).

```rust
use std::time::Duration;
use graphann::{ClientBuilder, Client, Error};

async fn build() -> Result<Client, Error> {
    let client = ClientBuilder::new()
        .base_url("https://api.graphann.com")?
        .api_key("t_xyz789", "ak_demo")
        .timeout(Duration::from_secs(30))
        .max_retries(3)
        .build()?;
    Ok(client)
}
```

Tenant-scoped methods (`create_index`, `add_documents`, `search`, the
api-key calls, ...) read the tenant from `api_key(...)`. Calling one
without a tenant set returns an error from `require_tenant`. Org-scoped
methods (`multi_search`, `list_user_indexes`, `sync_documents`) take the
org/user ids as explicit arguments instead.

## Create tenant -> index -> ingest -> search

```rust
use graphann::{
    AddDocumentsRequest, Compression, CreateIndexRequest, CreateTenantRequest, Document,
    SearchRequest,
};

# async fn run(client: graphann::Client) -> Result<(), graphann::Error> {
// Tenant (id optional; an existing id is a Conflict without the node admin token).
let tenant = client
    .create_tenant(CreateTenantRequest { id: None, name: "demo".into() })
    .await?;

// Index. `Compression`: X (uncompressed, wire "") | Scalar | Binary | Pq | Recompute.
let index = client
    .create_index(CreateIndexRequest {
        name: "docs".into(),
        compression: Some(Compression::Pq),
        approximate: Some(true),
        ..Default::default()
    })
    .await?;
let index_id = index.id.unwrap_or_default();

// Ingest text. The server embeds each document.
let resp = client
    .add_documents(
        &index_id,
        AddDocumentsRequest {
            documents: vec![Document {
                id: Some("doc-1".into()),
                text: Some("GraphANN stores graph topology, not embeddings.".into()),
                ..Default::default()
            }],
            defer_save: false,
            bulk: false,
        },
    )
    .await?;
println!("added {:?} chunks", resp.added);

// Search by text.
let hits = client
    .search(&index_id, SearchRequest {
        query: Some("storage savings".into()),
        k: 10,
        ..Default::default()
    })
    .await?;
for r in &hits.results {
    println!("{:?} score={:?}", r.id, r.score);
}
# Ok(()) }
```

## Ingest precomputed vectors

Set `Document::vector`. When **every** document in the batch carries a
non-empty vector the server skips embedding and ingests the vectors
directly. Mixed batches (some with a vector, some without) are rejected
with HTTP 400 (`Error::Server` / validation). Vector length must match the
index dimension once it is fixed; a fresh index (dimension 0) accepts any
length and the first ingest fixes it.

```rust
use graphann::{AddDocumentsRequest, Document};

# async fn run(client: graphann::Client, index_id: &str) -> Result<(), graphann::Error> {
let resp = client
    .add_documents(index_id, AddDocumentsRequest {
        documents: vec![Document {
            id: Some("doc-1".into()),
            text: Some("alpha".into()),
            vector: vec![0.5, 0.25, -1.0],
            ..Default::default()
        }],
        defer_save: false,
        bulk: false,
    })
    .await?;
# let _ = resp; Ok(()) }
```

Search also accepts a precomputed query vector via `SearchRequest::vector`.
Set `query` or `vector`, not both; the server rejects both with 400.

## Search: rerank and ef_search

Reranking opts in per query via `rerank` / `candidate_k` / `rerank_k`. It
is a no-op against servers without a `--reranker-url`, and only applies
when `query` (text) is supplied. `score` is always cosine similarity;
`rerank_score` is `Some(_)` only when the server actually reranked that
entry. `ef_search` is the per-query HNSW expansion factor; `None` (or
`Some(0)`) uses the server default.

```rust
use graphann::SearchRequest;

# async fn run(client: graphann::Client, index_id: &str) -> Result<(), graphann::Error> {
let resp = client
    .search(index_id, SearchRequest {
        query: Some("what does the standard say about audit trails?".into()),
        k: 10,
        rerank: true,
        candidate_k: Some(50), // HNSW pool before rerank (default max(4*k, 50))
        rerank_k: Some(10),    // post-rerank count (default k)
        ef_search: Some(128),
        ..Default::default()
    })
    .await?;
for hit in &resp.results {
    match hit.rerank_score {
        Some(s) => println!("{:?} rerank={s:.3} cosine={:?}", hit.id, hit.score),
        None => println!("{:?} cosine={:?}", hit.id, hit.score),
    }
}
# Ok(()) }
```

## Search: related documents

A related search finds documents like an existing one. Send `related_to` (the
external ID of the source document) with no `query`, `vector`, `hybrid`,
`rerank` or `group_by`, and `k` of at most 100. The server returns 400 on a
sharded index. `hops` (1 to 3) lengthens the walk. `fanout` (1 to 50),
`novel_only` and `diversity` (0 to 1) need `hops` of 2 or 3; leave all five
`None` on a plain search, since the server rejects them without `related_to`.
Walk results carry `path` (a chain of `RelatedHop`), `support` and
`direct_score`; the response sets `exhaustive`, and a sharded response sets
`shards_probed`. Each query in a batch accepts the same fields.

```rust
use std::num::NonZeroU64;
use graphann::SearchRequest;

# async fn run(client: graphann::Client, index_id: &str) -> Result<(), graphann::Error> {
let resp = client
    .search(index_id, SearchRequest {
        related_to: Some("doc-1".into()),
        hops: NonZeroU64::new(2),
        fanout: NonZeroU64::new(10),
        novel_only: Some(true),
        diversity: Some(0.3),
        ..Default::default()
    })
    .await?;
for hit in &resp.results {
    let hops: Vec<_> = hit.path.iter().filter_map(|h| h.id.as_deref()).collect();
    println!("{:?} support={:?} via {hops:?}", hit.id, hit.support);
}
# Ok(()) }
```

Sharded (cluster) responses additionally populate `partial`,
`shards_total`, `shards_ok`, and `degraded_shards`; all are `None` on
single-node / single-shard deployments. Sharded text searches can rerank on
the coordinator; check `rerank_applied`.

## Search: context budget, min_score, recency, citations

Answer-grounding options (each sent only when set):

- `context_budget` returns the passages of the `k`-result pool that fit a token budget (1 to 32768), with exact duplicates dropped. Each kept result gains `tokens` and, for a text query, `cite` (up to 2 best-matching sentences with UTF-8 byte offsets). The response gains `context`.
- `min_score` drops results below a score; `min_score_on` (`score` or `rerank_score`) is required with it. The response gains `answerable` (false when nothing reached the threshold) and `min_score_applied` (false when `rerank_score` was asked but the reranker did not run, so results are unfiltered).
- `recency` boosts fresh documents: `weight * 2^(-age/half_life)` is added to the score, where `age` comes from an RFC3339 string in the sidecar `field`. The response sets `recency_applied`.

Options the server refuses together (each row is a 400 from the server; wire names are shown):

| Option | Refused with | Rule |
|---|---|---|
| `context_budget` | `related_to` | not supported with related search |
| `context_budget` | `group_by` | cannot be combined |
| `context_budget` | `filter.omit_text` | needs passage text |
| `context_budget` | a sharded index | not supported on sharded indexes yet |
| `context_budget.tokens` | outside 1 to 32768 | must be between 1 and 32768 |
| `min_score_on` | no `min_score` | requires `min_score` |
| `min_score` | no `min_score_on`, or a value other than `score` or `rerank_score` | `min_score_on` must be `score` or `rerank_score`; `min_score` must be finite |
| `min_score_on: "score"` | `hybrid: true` | the hybrid order is RRF, not the order of `score`; use `rerank_score` with `rerank` |
| `min_score_on: "rerank_score"` | `rerank` not true | requires `rerank=true` |
| `min_score` | `related_to` | not supported with related search |
| `recency` | `related_to` | not supported with related search |
| `recency` | a sharded index | not supported on sharded indexes yet |
| `recency` | `search/batch` | not supported in a batch; the whole batch gets 400 |
| `recency` | `filter.omit_metadata` | `omit_metadata` cannot be combined with `recency` |
| `recency.half_life` | not a positive Go duration | for example `"720h"` |
| `recency.weight` | not a finite number above 0 | must be positive |
| `recency.field` | empty | required |
| `group_by` | a sharded index | not supported on sharded indexes yet |
| `filter.omit_metadata` | `group_by` | `chunk_count` is reported in the metadata |
| `search/batch` | a sharded index | send each query to `/search` |

The SDK returns `Error::Other` with an `invalid search request:` message before it sends a request for `min_score_on` without `min_score`, `min_score` without a valid `min_score_on`, a non-finite `min_score`, and `context_budget.tokens` outside 1 to 32768. For a batch, the error names the query index. It does not check the other rows, which need server state.

`recency.half_life` is a Go `time.ParseDuration` string such as `"720h"` or `"90m"`; units are `ns`, `us`, `ms`, `s`, `m` and `h` (there is no day unit). `recency.field` is a key of the document's metadata (the sidecar metadata you ingest) whose value is an RFC3339 timestamp such as `"2026-11-03T00:00:00Z"`. A row whose field is missing or not RFC3339 keeps its score.

`context` (response, set with `context_budget`) has `token_count_source` (`local_tokenizer`, `byte_bound` or `mixed`), `budget`, `tokens_used` (at most `budget`), `candidates` (the pool size), `dropped_duplicates` and `dropped_over_budget`.

Limits: a request with `context_budget` or `recency` skips the server's result cache. The `tokens` counts come from the server's tokenizer (`context.token_count_source` says which), not from your model, so leave headroom.

Compatibility: an older server returns 400 for an option it does not know, because it decodes requests with `DisallowUnknownFields`. The SDKs do not send unset options. The options below need server v4.151.81 or later, the first tag that contains `bb69c00c`.

```rust
use std::num::NonZeroU64;
use graphann::{ContextBudget, RecencyBoost, SearchRequest, SearchRequestMinScoreOn};

# async fn run(client: graphann::Client, index_id: &str) -> Result<(), graphann::Error> {
let resp = client
    .search(index_id, SearchRequest {
        query: Some("refund policy".into()),
        k: 20,
        context_budget: Some(ContextBudget { tokens: NonZeroU64::new(2000).unwrap() }),
        min_score: Some(0.35),
        min_score_on: Some(SearchRequestMinScoreOn::Score),
        recency: Some(RecencyBoost {
            field: "published_at".into(),
            half_life: "720h".into(),
            weight: 0.05,
        }),
        ..Default::default()
    })
    .await?;
if resp.answerable == Some(false) {
    // nothing relevant by this measure: do not answer from this index
}
for hit in &resp.results {
    for c in &hit.cite {
        println!("{:?} {:?} {} [{}, {})", hit.id, hit.tokens, c.text, c.start, c.end);
    }
}
# Ok(()) }
```

### Per-index chunker and reranker

Set them on `CreateIndexRequest` at create, or change them with `UpdateIndexRequest`. Setting `chunker_url` or `reranker_url` to `""` clears that whole group. `*_api_key_env` is the NAME of an environment variable on the server, never the key. `chunker_timeout_ms` (milliseconds, 0 = 10000, max 120000) and `chunker_max_chunks` (0 = 2000, max 100000) bound one chunker call. Index create is admin-only, and changing these fields on update needs the admin role. Operators should set the server flag `--embedding-key-env-allowlist` to limit which env vars a caller can name. A chunker endpoint built from the exported `ExternalChunkerRequest` and `ExternalChunkerResponse` types must authenticate the server's key and must not trust the request body.

```rust
use graphann::CreateIndexRequest;

# async fn run(client: graphann::Client) -> Result<(), graphann::Error> {
let index = client
    .create_index(CreateIndexRequest {
        name: "docs".into(),
        chunker_url: Some("https://chunker.internal/split".into()),
        chunker_api_key_env: Some("CHUNKER_KEY".parse().unwrap()), // env var NAME on the server
        chunker_timeout_ms: Some(5000),
        ..Default::default()
    })
    .await?;
# Ok(()) }
```

### Orphan sweep: stale files

The orphan sweep also removes stale `.part` and `.tmp.<digits>` files that are at least 24 h old. The server default is on; pass `stale_files=false` to skip it. Call `cleanup_orphans_with_options` with `stale_files: Some(false)` to skip it. The result `stale_files` has `removed`, `freed_bytes`, `failed`, `protected` and `error`.

## Bulk ingest: defer_save / bulk + flush_index

`defer_save` skips the per-batch full-delta save (data stays in memory,
still searchable) until a flush. `bulk` implies `defer_save` and also
defers the per-node HNSW insert — the delta graph is built once,
concurrently, at flush. Bulk-ingested data is not searchable until then,
except the first search against a pending deferred build transparently
triggers it server-side (build-on-read).

```rust
use graphann::{AddDocumentsRequest, Document};

# async fn run(client: graphann::Client, index_id: &str, docs: Vec<Document>) -> Result<(), graphann::Error> {
client
    .add_documents(index_id, AddDocumentsRequest {
        documents: docs,
        defer_save: true,
        bulk: true,
    })
    .await?;

// Persist the in-memory delta and build the deferred graph.
let flushed = client.flush_index(index_id).await?;
assert_eq!(flushed.flushed, Some(true));
# Ok(()) }
```

`rebuild_graph(index_id)` rebuilds a fragmented delta graph (migration for
pre-2026-06 indexes); a concurrent compaction surfaces as `Error::Conflict`.

## API keys: create / list / revoke

Create sends `{ user_id, name, role? }`. The server requires `user_id` and
`name`, and `role` when `user_id` names no existing user. The create response carries the
secret in `plaintext` and it is returned **exactly once** — persist it
immediately; the server stores only an argon2id hash. List returns the
`api_keys` wrapper; each item is `{ id, user_id, name, created_at,
last_used_at }`.

```rust
use graphann::{CreateApiKeyRequest, CreateApiKeyRequestRole};

# async fn run(client: graphann::Client) -> Result<(), graphann::Error> {
let created = client
    .create_api_key(CreateApiKeyRequest {
        user_id: "u_alice".into(),
        name: "ci-key".into(),
        role: Some(CreateApiKeyRequestRole::Editor),
    })
    .await?;
// Store this NOW — it is never returned again. Do not print it.
let secret = created.plaintext;

let keys = client.list_api_keys().await?;
for k in &keys.api_keys {
    println!("{} name={:?} last_used={:?}", k.id, k.name, k.last_used_at);
}

client.revoke_api_key(&created.id).await?;

// Delete a user and all of the user's API keys. 404 if the tenant has neither.
client.delete_user("u_alice").await?;
# Ok(()) }
```

These calls require Admin RBAC server-side. There is no per-key GET.

## List documents

```rust,no_run
use futures::TryStreamExt;
# async fn run(client: graphann::Client) -> Result<(), graphann::Error> {
let mut stream = client.list_documents("i_abc123");
loop {
    match stream.try_next().await {
        Ok(Some(page)) => {
            if let Some(shards) = page.shards.filter(|s| s.partial) {
                eprintln!("missing for now: {:?}", shards.degraded_shards);
            }
            for doc in page.items {
                println!("{}", doc.id.unwrap_or_default());
            }
        }
        Ok(None) => break,
        Err(err) => match err.retry_after() {
            Some(wait) => {
                tokio::time::sleep(wait).await;
                stream.resume(); // repeats the same cursor
            }
            None => return Err(err),
        },
    }
}
# Ok(()) }
```

- **End.** Only an absent `next_cursor` ends a listing. A page can be short or empty before that. The cursor is opaque: do not build one from an external ID.
- **Partial pages.** `Page::shards` is the shard status of the page. It is `None` for an index with one shard. `partial` is true when a shard did not answer. The documents of the missing shard come on a later page, possibly after higher IDs. A listing that reaches its end is complete.
- **Repeats.** After a partial page the server can send an ID again. The stream drops it. It holds no IDs before the first partial page. After it, the memory grows with the number of IDs that the listing returns.
- **429 and 503.** The client waits for `Retry-After` and repeats the same cursor, up to its retry limit. After that the stream returns the error and ends. `details` of `Error::ServiceUnavailable` can hold the shard status. Call `PageStream::resume` to continue with the same cursor.
- **Server upgrade.** Start a listing again if it ran during a server upgrade. An older node can end it early without an error.
- **Server version.** The merged listing needs server v4.174.43 or later. An older server lists only the shard of the node that answers, and it sends no shard status.

## Error handling idioms

Every fallible method returns `Result<T, graphann::Error>`. Server statuses
map to typed variants so you can branch without parsing codes; transport /
decode failures wrap the underlying error. `Error::is_retryable()` is
`true` for `RateLimit`, `ServiceUnavailable`, and `Network` (the builder's
`max_retries` already retries these with `Retry-After` honoured). The client
does not retry a 429 with the code `quota_exceeded`, although
`is_retryable()` returns `true` for it.

```rust
use graphann::{Error, SearchRequest};

# async fn run(client: graphann::Client, index_id: &str) {
match client.search(index_id, SearchRequest { k: 10, ..Default::default() }).await {
    Ok(resp) => println!("{:?} hits", resp.total),
    Err(Error::NotFound(msg)) => eprintln!("missing: {msg}"),
    Err(Error::Conflict(msg)) => eprintln!("conflict: {msg}"),
    Err(Error::PayloadTooLarge(msg)) => eprintln!("too big: {msg}"),
    Err(Error::RateLimit { retry_after, .. }) => eprintln!("slow down: {retry_after:?}"),
    Err(e) if e.is_retryable() => eprintln!("transient: {e}"),
    Err(e) => eprintln!("fatal: {e}"),
}
# }
```

## Key gotchas

- **Plaintext key returned ONCE.** `CreateApiKeyResponse::plaintext` is the
  only time the secret is exposed. Lose it and you must revoke and recreate.
- **16 MB request-body cap.** The server caps request bodies at 16 MB, so
  precomputed-vector batches top out around ~1700 docs. Oversized bodies
  surface as `Error::PayloadTooLarge`. Split large ingests.
- **Chunk UUIDs are temporary.** `get_chunk` takes the integer id.
  `get_chunk_by_uuid` takes a UUID from `AddDocumentsResponse::chunk_ids`. A
  UUID stops working after compaction: the server then answers 404
  (`Error::NotFound`). The response `chunk_id` is always the integer id.
  Servers before v4.174.24 answer 400 to a UUID.
- **Integer ids are for display.** The server gives a chunk id or a document
  id to another chunk or document after a compaction, a delete or a restart.
  From server v4.177.19, `get_chunk`, `get_document`, `delete_document` and
  `bulk_delete_documents` return `Error::Conflict` (409) when the id names
  more than one item, and always on an index with more than one shard. Store
  the external id and use `list_documents_with_prefix` or
  `bulk_delete_by_external_ids`.
- `get_chunk_by_uuid` on an index with more than one shard asks every replica
  and sets `external_id`. It returns `Error::ServiceUnavailable` (503,
  retried) when a replica did not answer.
- **Chunk delete by UUID.** `delete_chunk_by_uuid` deletes one chunk by the
  UUID from ingest. It sends no body. `Error::NotFound` can mean that
  compaction dropped the UUID (code `chunk_uuid_unknown`, which
  `Error::NotFound` does not carry); the text can still exist, so delete the
  document by external id. After a retry, it can also mean that an earlier
  attempt deleted the chunk. The server returns `Error::Conflict` on an index
  with more than one shard. It needs server v4.177.19 or later.
- `delete_chunks` is deprecated. It sends no request and returns
  `Error::Conflict`, because the server refuses every delete by integer chunk
  id.
- The `document_ids` of `import_documents` are numbers of the import queue.
  Keep `external_ids` (server v4.177.19 or later) to find the documents.
- **No request gzip by default.** The stock server does not decode gzipped
  request bodies, so the SDK only gzips when you opt in with
  `ClientBuilder::compress_requests(true)`.
- **Tenant must be set** before tenant-scoped calls; `api_key(tenant, key)`
  sets it. Org-scoped calls take ids as arguments instead.
- **Blocking client.** With the `blocking` feature, `BlockingClient`
  mirrors the async surface (`create_index`, `add_documents`, `search`,
  `flush_index`, `create_api_key`, ...) with sync signatures.
