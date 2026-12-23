# Changelog

All notable changes to the `graphann` Rust SDK are documented in this file.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
and the project adheres to [Semantic Versioning](https://semver.org/).

## [0.21.0] - 2026-12-23

### Added

- `delete_chunk_by_uuid` on `Client` and `BlockingClient` deletes one chunk by the UUID from `AddDocumentsResponse::chunk_ids`. Rust needs this name because `get_chunk` takes an `i64`; Python and TypeScript call the method `delete_chunk` and `deleteChunk`. It sends no body. It needs server v4.177.19 or later; an older server answers 400 and deletes nothing. `Error::NotFound` can mean that compaction dropped the UUID (code `chunk_uuid_unknown`). The text can still exist, so delete the document by external id. After a retry, it can also mean that an earlier attempt deleted the chunk.
- `ImportDocumentsResponse::external_ids` names each imported document, in the order of the request. Keep it to list, replace or delete the documents. `document_ids` are numbers of the import queue. Servers before v4.177.19 do not send `external_ids`, and the vector is then empty.
- `ChunkResponse::external_id` is set for an index with more than one shard.
- `ErrorCode::ChunkUuidUnknown` for the code `chunk_uuid_unknown`.
- `Page::shards` holds the new type `ListShardStatus` for a page of `list_documents`. `partial` is true when a shard did not answer.
- `PageStream::resume` continues a stream after an error. The next poll repeats the request with the same cursor.
- `Error::ServiceUnavailable` carries the `details` of the server. For a listing that no shard can continue, they hold the shard status.

### Changed

- **Breaking:** `delete_chunks` no longer sends a request. It always returns `Error::Conflict`.
- **Breaking:** `ImportDocumentsResponse` has the new field `external_ids`, and `ChunkResponse` has the new field `external_id`. A struct literal must set them, for example `external_ids: vec![]` and `external_id: None`.
- **Breaking:** `ErrorCode` has the new variant `ChunkUuidUnknown`. A `match` without a wildcard arm must add it.
- The documentation of `get_chunk`, `get_document`, `delete_document` and `bulk_delete_documents` states that the integer id is for display. From server v4.177.19 these calls return `Error::Conflict` when the id names more than one item, and always on an index with more than one shard.
- `get_chunk_by_uuid` on an index with more than one shard asks every replica from server v4.177.19. It returns `Error::ServiceUnavailable` (503 with `Retry-After`, retried) when a replica did not answer.
- **Breaking:** `Page` has the new field `shards`. A struct literal must set it, for example `shards: None`.
- **Breaking:** `Error::ServiceUnavailable` has the new field `details`. A struct literal must set it, and a pattern that names every field must add it or `..`.
- **Breaking:** `ListDocumentsResponse` has the new fields `partial`, `shards_total`, `shards_ok` and `degraded_shards`. A struct literal must set them.
- The document listing drops an ID that the server sends again after a partial page. From the first partial page on, it keeps the returned IDs in memory. A listing without a partial page keeps none.
- The document listing by prefix now covers every shard of an index. The merged listing needs server v4.174.43 or later. An older server lists only the shard of the node that answers, and it sends no shard status.
- The vendored spec is from server commit `032c3198` (release v4.177.19).

### Deprecated

- `delete_chunks` on `Client` and `BlockingClient`. From server v4.177.19 every delete by integer chunk id answers 409, and on an older server the id can name a chunk of another document. `delete_chunks` now sends no request and returns `Error::Conflict`. The message names `delete_chunk_by_uuid` and `bulk_delete_by_external_ids`.

### Fixed

- An empty `next_cursor` ends `list_documents`. The stream started again from the first page before.

## [0.20.0] - 2026-12-22

### Security

- An ID of `""`, `"."` or `".."` returns `Error::Other`, and the client sends no request. No escape protects these values, because a URL library or a proxy removes such a path segment. The request then had another target.
- `Debug` output of `CreateApiKeyResponse`, `LlmSettings`, `LlmSettingsPatch` and `SwitchEmbeddingModelRequest` shows `<redacted>` for the key. The field and the JSON body keep it.

### Added

- The restore request accepts `apply_later_deletes`. The server then removes from the restored index the document IDs that the source index no longer holds. The SDK sends the field only when you set it, because servers before v4.174.21 answer 400 to it.
- The restore response has the fields `later_deletes`, `warning` and `deleted_ids`.
- `Client::get_chunk_by_uuid` and `BlockingClient::get_chunk_by_uuid` read a chunk by the UUID that ingest returns. `get_chunk` still takes the integer ID. This needs server v4.174.24 or later: an older server answers 400 to a UUID. A UUID stops working after compaction, and the server then answers 404. On a sharded index a UUID can also answer 404 when another node holds the chunk. The response chunk ID stays an integer.
- `examples/quickstart.rs` accepts the node admin token in `GRAPHANN_ADMIN_KEY`. It creates the tenant with the token, mints a tenant key and then uses only that key. If the server refuses the key, it continues with the token.

### Changed

- **Breaking:** `RestoreBackupRequest` has the new field `apply_later_deletes`. A struct literal must set it, for example `apply_later_deletes: None`.
- **Breaking:** `RestoreBackupResponse` has the new fields `deleted_ids`, `later_deletes` and `warning`. A struct literal, for example in a test, must set them.
- The vendored spec is from server commit `dc7f198c` (release v4.174.24). It adds the restore fields and the chunk UUID form of get-chunk.

### Fixed

- `examples/quickstart.rs` runs a second time on the same server. It uses a new tenant ID and a server-generated index ID.
- It sends an API key only when you set `GRAPHANN_TENANT_ID` and `GRAPHANN_API_KEY`.
- The API key snippet in `AGENTS.md` does not print the key.
- The documentation of `ClientBuilder::admin_token` states when the server requires the token: with `--strict-auth`, or when the server has an admin token and any tenant holds a key.
- A `null` list or map in a response reads as empty. The server sends `null` for a list that it does not set. `list_backups`, `process_pending` and other list calls returned `Error::Decode`.

## [0.19.1] - 2026-12-21

### Changed

- The vendored spec is from server commit `5c925133` (release v4.172.49). It adds the 429 `QuotaExceeded` response to two operations.

### Fixed

- The SDK does not retry HTTP 429 with the error code `quota_exceeded`, because a retry cannot clear a quota. It still retries other 429 responses. The error type does not change.
- `Error::is_retryable` still returns `true` for this error, because `Error::RateLimit` does not hold the error code.

## [0.19.0] - 2026-12-20

### Added

- `Client::delete_user` and `BlockingClient::delete_user` call `DELETE /v1/tenants/{tenantID}/users/{userID}`. The call deletes a user and the keys of the user. It returns `Error::NotFound` when the tenant has no record and no key of the user. On HTTP 503 it returns `Error::ServiceUnavailable` with `retry_after`, and a retry finishes the delete.

### Changed

- The vendored spec is from server release v4.167.5 (commit `65f49a70`). It also holds the corrected `reembed_spills` and `Retry-After` text. The only contract change is the new operation `deleteUser`.

## [0.18.0] - 2026-12-19

### Added

- Tests pin the API key behaviour on a cluster: `create_api_key` returns `Error::Conflict` on HTTP 409. `create_api_key` and `revoke_api_key` return `Error::ServiceUnavailable` with `retry_after` on HTTP 503. The client already did both.

### Changed

- The vendored spec is from server commit `15f43538`. The spec text of the two API key operations did not change. A 409 or 503 on them needs a server from v4.154.4 or later.

## [0.17.0] - 2026-12-19

### Added

- `AdminCleanupResponse.reembed_spills`: the abandoned re-embed spill directories that the server sweep removed. Under a dry run it lists the directories the sweep would remove. A response without the field decodes to an empty vector.

### Changed

- The vendored spec is from server commit `c28465a1`. It documents that a backup of an index with no data answers 400.

## [0.16.0] - 2026-12-18

### Added

- `IndexInfo.cluster` (`ClusterIndexCounts`): documents, chunks, bytes, shards total, shards ok and partial. A cluster node sets it on an index read.
- `Client::list_cluster_jobs` and the blocking wrapper send `GET /v1/jobs?scope=cluster` with `ListClusterJobsFilter` and return `ClusterJobsResponse`: the jobs of every node with `node`, plus `nodes_down`, `nodes_total`, `nodes_ok` and `partial`. The filter has no cursor, because the server refuses one.

## [0.15.0] - 2026-12-18

### Added

- `CompactResponse::shards`: the shard keys (`<index_id>#<seq>`) that `compact_index` queued next to the index. The list is empty when the node hosts no sibling shard. The server sends it since v4.159.6.

### Changed

- `generated` follows the server spec at `b69f9a84`. It adds `ClusterIndexCounts`, `ClusterJobs` and the `cluster` field of an index read.

## [0.14.0] - 2026-12-14

### Changed (breaking)

- Four fields change type from `f32` to `f64`, to match the `format: double` in the server spec: `compression_ratio` and `base_deleted_fraction` on `LiveStatsResponse`, and `temperature` on `LLMSettings` and `LLMSettingsPatch`. The wire format does not change. Migration: use `f64` where you set, pass or annotate these fields.

### Added

- Client-side validation before a search is sent, and for each query of a batch: `min_score_on` without `min_score`, `min_score` without a valid `min_score_on`, a non-finite `min_score`, and `context_budget.tokens` outside 1 to 32768 now fail at once. The error is `Error::Other` with an `invalid search request:` message. The SDKs do not check the combinations that need server state.

### Fixed

- Servers before v4.151.90 send `"results": null` for a search, a related search and an org multi-search that find nothing. Batch search is not affected: since server v4.91.35 a failed batch entry has `"results": []`, so the 0.13.0 note about batch `null` was wrong. `search` and `multi_search` now read `null` as an empty `results`. Before, they failed with a decode error. The generated types are unchanged: the client drops a `null` `results` key before it decodes.

### Changed

- AGENTS.md lists the options the server refuses together in one table, and explains `recency.half_life`, `recency.field` and `context`.

## [0.13.0] - 2026-12-14

### Added

- Search request fields `SearchRequest::context_budget`, `min_score`, `min_score_on` and `recency`. Each is sent only when set.
- Search response fields `SearchResponse::answerable`, `min_score_applied`, `recency_applied` and `context`; `SearchResult::tokens` and `cite`.
- `BatchSearchResult::answerable`, `min_score_applied` and `context` in a batch search.
- `Index`, `CreateIndexRequest` and `UpdateIndexRequest` gain `chunker_url`, `chunker_api_key_env`, `chunker_max_chunks`, `chunker_timeout_ms` (milliseconds), `reranker_url`, `reranker_api_key_env` and `reranker_model`. The reranker and chunker are per-index services the server calls.
- `Client::cleanup_orphans_with_options` with `CleanupOrphansOptions::stale_files` sends `stale_files`; `CleanupOrphansResponse::stale_files` carries the sweep result. `cleanup_orphans` is unchanged.
- `ExternalChunkerRequest` and `ExternalChunkerResponse` describe the webhook that the server calls on an index with `chunker_url`. Use them to implement a chunker endpoint.
- `impl Default for CreateIndexRequest`.
- `metadata_filter` accepts operator objects (`$eq`, `$ne`, `$gt`, `$gte`, `$lt`, `$lte`, `$in`, `$nin`, `$exists`).

### Changed

- Fully spelled-out struct literals of `CreateIndexRequest`, `SearchRequest` and `UpdateIndexRequest` stop compiling, because each gained optional fields. Migrate with `..Default::default()`. `SearchRequest` and `UpdateIndexRequest` already had `Default`; `CreateIndexRequest` now has it too (empty `name`, every optional field `None`), so a later field addition does not break such a literal.

### Notes

- The vendored spec comes from server commit `bb69c00c`. The server answers 502 `bad_gateway` for a failed external chunker and 429 `rate_limited` with `Retry-After` for a cluster search over its rate limit.

## [0.12.0] - 2026-11-06

### Added

- `SearchFilter.omit_metadata` drops the `metadata` field from every result. The server refuses it with 400 together with `group_by` or `recency`.

### Notes

- Note: the server spec has further fields (metadata_filter operators, recency, context_budget, min_score) that these SDKs do not yet type.

## [0.11.0] - 2026-11-03

### Added

- Related search: `SearchRequest` gains `related_to`, `hops`, `fanout`,
  `novel_only` and `diversity`. `SearchResult` gains `path` (`Vec<RelatedHop>`),
  `support` and `direct_score`. `SearchResponse` and `BatchSearchResult` gain
  `exhaustive`; `SearchResponse` gains `shards_probed`. New exported type
  `RelatedHop`.
- `ClientBuilder::admin_token` sends the node admin token as
  `X-GraphANN-Admin-Token`. `Debug` output redacts it.
- `tests/spec_coverage.rs` drives one SDK call per operation in the vendored
  spec against a mock server and fails by `operationId` when an operation has
  no call or sends the wrong method or path. `tests/related_search.rs` covers
  the new search and admin-token behaviour.
- Exported the new generated types `SyncDocumentsRequestSourceType`,
  `SyncDocumentsRequestUserId`, `UpdateIndexRequestEmbeddingApiKeyEnv` and
  `UpdateIndexRequestEmbeddingModel`.

### Changed

- Regenerated types from the refreshed spec. `SyncDocumentsRequest::user_id`
  and `source_type` are validated newtypes (build them with `.parse()` or
  `try_from`). `UpdateIndexRequest::embedding_model` and
  `embedding_api_key_env` are validated newtypes. `CreateIndexRequest`
  `chunk_overlap` is `u64`.
- The code generator drops the spec `default:` on `SearchRequest.fanout` and
  `novel_only`, so both are `Option` and omitted when unset. The server
  rejects either one without `related_to`.

### Fixed

- The future returned by `list_all_backups` is `Send` again, so it can run
  under `tokio::spawn`.

## [0.10.1] - 2026-09-30

### Changed

- Regenerated types from the refreshed spec. `TenantQuotaResponse`,
  `APIKeyStatusResponse` and `APIKeyStatusTenantRow` fields are now required,
  so `max_storage_gb`, `used_storage_gb`, `active_keys`, `locked`,
  `strict_auth`, `admin_token_configured`, `metrics_public` and
  `tenant_key_enforcement` are plain values, not `Option`.
- The generated `ApiErrorCode` enum gains `BadGateway` and
  `UnprocessableEntity`. `ErrorCode` already covered both.

### Fixed

- `AGENTS.md` snippets now compile against the real API. They no longer use
  `..Default::default()` on types without `Default` or pass a string where
  `Compression` is required.
- Two `cargo doc` warnings (private `GZIP_THRESHOLD_BYTES` link, unresolved
  `LLMSettingsHandlers` link).

### Added

- Tests: `ErrorCode` maps every generated `ApiErrorCode` variant, and the
  `AGENTS.md` code blocks compile under `cargo test --doc`.

## [0.10.0] - 2026-09-30

### Added

- Tenant quota: `get_tenant_quota` and `update_tenant_quota`
  (`GET`/`PUT /v1/tenants/{tenantID}/quota`, 0 = unlimited). The update needs
  the node admin token.
- Admin routes: `get_api_key_status` (`GET /v1/admin/api-key-status`),
  `list_all_backups` (`GET /v1/admin/backups`, filters `tenant_id` and
  `index_id`, keyset `cursor`/`limit`, `next_cursor` is empty on the last
  page) and `get_backup_status` (`GET /v1/admin/backups/status`). The two
  backup routes exist only when the server runs with `--backup-dir`.
- `BlockingClient` wrappers for the five new methods.
- `list_documents_with_options` and `ListDocumentsOptions` to set the page
  `limit` (server default 100, cap 1000) on document listing.
- New generated fields and types: `chunk_size` and `chunk_overlap` on
  `CreateIndexRequest` and `IndexInfo`, `AddDocumentsResponse::warnings`,
  `SearchRequest::group_by` (`SearchRequestGroupBy`) and `max_per_doc`,
  `CreateApiKeyRequest::role` (`CreateApiKeyRequestRole`),
  `EmbedSpaceIndexRow::num_chunks`, `RestoreBackupRequest::name`,
  `TenantQuotaResponse`, `UpdateTenantQuotaRequest`, `AdminBackupRow`,
  `AdminBackupList`, `BackupScheduleStatus`, `ApiKeyStatusResponse` and
  `ApiKeyStatusTenantRow`. The `empty` value of `embed_space_state` and the
  seven-key `counts` map decode through the regenerated enums.
- `ErrorCode::InsufficientStorage` (HTTP 507, tenant quota exhausted), plus
  `BadGateway` and `UnprocessableEntity`, which the server emits but the spec
  enum omits.

### Changed

- `src/generated/mod.rs` is regenerated from the refreshed spec.
- **Breaking (source):** generated request structs gained fields, so struct
  literals must set them or use `..Default::default()` where the type derives
  `Default`. `CreateIndexRequest` needs `chunk_size` and `chunk_overlap`,
  `CreateApiKeyRequest` needs `role`, `RestoreBackupRequest` needs `name`.
- **Breaking (types):** these methods now return the spec's typed response
  instead of a mismatched or untyped one:
  - `create_tenant` returns `TenantResponse` (was `Tenant`).
  - `delete_tenant` returns `DeleteTenantResponse` (was `()`).
  - `get_document` returns `GetDocumentResponse` (was `serde_json::Value`).
  - `compact_index`, `clear_index`, `process_pending` and `clear_pending`
    return `CompactResponse`, `ClearResponse`, `ProcessPendingResponse` and
    `ClearPendingResponse` (were `serde_json::Value`).
  - `run_admin_gc` returns `AdminGcResponse` (was `GCResponse`).
  - `update_llm_settings` takes `LlmSettingsPatch` (was `LlmSettings`).

## [0.9.1] - 2026-09-07

### Changed

- **Wire types are now generated from the OpenAPI spec.** `api/openapi/spec.yaml`
  is vendored from the server repo and compiled into `src/generated/mod.rs`
  by the committed `codegen/` crate (typify). `graphann::types` is now a thin
  facade re-exporting the generated types plus the two SDK-only types
  (`VersionInfo`, `ListJobsFilter`). Regenerate with
  `scripts/regenerate.sh`; `cargo test` fails if the committed output is
  stale. The hand-written client retains transport, retry, pagination, and
  error handling around the generated wire types.

### Added

- Nine routes that the SDK never exposed:
  - `list_backups`, `create_backup`, `delete_backup`, `restore_backup`
  - `search_batch` (`POST .../search/batch`)
  - `compact_all_indexes` (`POST .../indexes/compact-all`)
  - `license_status`, `license_audit`
  - `embed_space_admin` (`GET /v1/admin/embed-space`)

- Search responses preserve `partial`, `shards_total`, `shards_ok`,
  `degraded_shards`, `rerank_applied`, and arbitrary metadata fields.

### Fixed

- Index response enums accept the server's `pending` and `deleted` statuses;
  removed the unsupported `created` status.

- Successful mutations clear the full response cache. Cache generations prevent
  stale in-flight reads from refilling it or serving new singleflight callers.
- Resource identifiers are escaped as individual URL path segments.
- External-ID deletion returns `BulkDeleteByExternalIDsResponse`, including
  per-ID counts, in both async and blocking clients.
- Installation uses the GitHub `v0.9.1` tag; registry publishing stays disabled.
- Generation and staleness checks resolve the standalone schema first, then
  the shared monorepo schema, with `GRAPHANN_SPEC` as an explicit override.

### Breaking

- **`Compression::None` is removed.** Omit `compression` to use the server default.
- **Optional response fields are now `Option<T>`.** The spec marks almost
  every response field optional, so e.g. `IndexInfo::id`, `SearchResult::id`,
  and `SearchResult::score` are `Option`. Reads need `.unwrap_or_default()`
  or a match.
- **Integers are `i64`, not `u32`/`u64`** (the spec says `type: integer`).
- **Timestamps are `chrono::DateTime<Utc>`, not `String`** (spec
  `format: date-time`). Adds a `chrono` dependency. A malformed timestamp now
  fails to decode where it previously passed through as an opaque string.
- **Closed enums replace free-form strings** where the spec enumerates
  values: `IndexInfo::status`, `Compression`, `LlmSettings::provider`,
  `SwitchEmbeddingModelRequest::embedding_backend`, and the various
  `*Status` fields. An unknown value now fails to decode.
- **`SwitchEmbeddingModelRequest::dimension` is `NonZeroU64`**, and `model`
  is a pattern-validated newtype built with `.parse()`.
- **Request types with spec-required fields no longer implement `Default`**:
  `CreateIndexRequest`, `CreateTenantRequest`, `AddDocumentsRequest`,
  `ImportDocumentsRequest`, `UpsertResourceRequest`, `MultiSearchRequest`,
  `BatchSearchRequest`, `RestoreBackupRequest`,
  `SwitchEmbeddingModelRequest`. `SearchRequest` still does.
- **`AddDocumentsRequest` always serialises `bulk` and `defer_save`.** Both
  default to `false` server-side, so the meaning is unchanged.
- **`BackupSummary` uses Go field names on the wire** (`ID`, `TenantID`,
  `IndexID`, `CreatedAt`, `TotalSize`, `NumChunks`) because the server struct
  carries no JSON tags.
- **Renamed types**, with the old names kept as aliases in `graphann::types`:
  `Health`→`HealthResponse`, `Ready`→`ReadyResponse`, `Index`→`IndexInfo`,
  `IndexStatus`→`IndexStatusResponse`, `LiveIndexStats`→`LiveStatsResponse`,
  `FlushResponse`→`FlushIndexResponse`, `Chunk`→`ChunkResponse`,
  `ApiKey`→`ApiKeyListItem`, `ClusterNode`→`ClusterNodeView`,
  `ClusterShard`→`ClusterShardView`, `ListJobsResponse`→`JobListResponse`,
  `SyncDocument`→`SyncDocumentInput`, and others.
- **`Tenant` now aliases `TenantDetailResponse`** (the `GET` shape).
  `create_tenant` returns `TenantResponse`, a distinct generated type.

## [0.8.0] - 2026-06-17

### Fixed

- **API-key wire contract corrected** to match the server. The create response now decodes
  the one-time secret from the `plaintext` JSON key (was `plaintext_key`),
  the list response reads the `api_keys` wrapper, and the key label rides
  the `name` field (was `description`). `CreateApiKeyRequest` now sends
  `{ user_id, name }` (both as plain strings; `user_id` may be empty) and
  `ApiKey` carries `{ id, user_id, name, created_at, last_used_at }`. The
  invented `prefix` / `expires_at` fields and the `total` list field are
  removed. **Mildly breaking** for code that read `CreateApiKeyResponse::key`
  / `plaintext_key`, `ApiKey::description` / `prefix` / `expires_at`, or
  `CreateApiKeyRequest::description`: switch to the new field names.

### Added

- `MultiSearchRequest::distance_threshold: Option<f32>` — drop org-search
  hits whose distance to the query exceeds the threshold. Omitted from the
  wire by default.
- `AGENTS.md` — an LLM-usage guide for coding agents driving the SDK.

## [0.7.0] - 2026-06-10

### Added

- **Precomputed-vector ingest**: `Document::vector: Option<Vec<f32>>`.
  When every document in an `add_documents` batch carries a non-empty
  vector, the server skips embedding and ingests the vectors directly.
  Mixed batches (some with, some without) are rejected with HTTP 400.
  Vector length must match the index dimension once fixed; a fresh
  index (dimension 0) accepts any length and the first ingest fixes it.
  Precomputed inserts are idempotent by external id server-side, so the
  per-document `upsert` pre-delete pass does not run on this path. The
  16 MB request-body cap applies (≈1700 docs per precomputed batch).
- **Bulk-load ingest options**: `AddDocumentsRequest::defer_save` and
  `AddDocumentsRequest::bulk` (both default `false` — wire shape for
  default requests is unchanged). `defer_save` skips the per-batch
  full-delta save; data stays in memory (still searchable) until a
  flush. `bulk` implies `defer_save` and additionally defers the
  per-node HNSW insert — the delta graph is built once, concurrently,
  at flush. Bulk-ingested data is not searchable until then, except
  that the first search against a pending deferred build transparently
  triggers it server-side (build-on-read).
- `Client::flush_index(index_id)` / `BlockingClient::flush_index` —
  `POST .../flush`. Persists the live index's in-memory delta and
  builds any pending bulk-deferred graph in the same call. Sends `{}`
  with `Content-Type: application/json` (required by the server's
  middleware on every POST). Returns the new `FlushResponse`
  (`flushed: bool`).
- `Client::rebuild_graph(index_id)` / `BlockingClient::rebuild_graph`
  — `POST .../rebuild-graph`. In-place delta-HNSW rebuild; migration
  endpoint for indexes ingested before the 2026-06 neighbor-selection
  fix (fragmented delta graphs / reduced recall). Returns the new
  `RebuildGraphResponse` (`rebuilt`, `chunks`, `wall_ms`); 409 while a
  compaction is in flight maps to `Error::Conflict` — retry after a
  back-off.
- **Per-query search expansion factor**:
  `SearchRequest::ef_search: Option<u32>`. `None` (or `Some(0)`) uses
  the server default (`--search-ef`, 64 unless overridden). The server
  clamps rather than rejects (cap 2000); the identical clamp applies on
  the cluster shard-query bridge. Binary/PQ flat scans ignore ef;
  scalar-quant and guided-recompute paths may raise the effective ef
  via mode-local floors.
- **Sharded-search response fields** on `SearchResponse` (all optional;
  present only on the cluster scatter-gather path when an index spans
  more than one shard): `partial: Option<bool>`,
  `shards_total: Option<u32>`, `shards_ok: Option<u32>`, and
  `degraded_shards: Option<Vec<String>>` (present only when
  non-empty). Single-node deployments keep the byte-identical
  `{results, total}` shape. Sharded caveats: `rerank` / `candidate_k`
  / `rerank_k` are not applied on the sharded path; results are
  deduplicated by external id keeping the highest score.
- `AddDocumentsResponse::external_ids: Option<Vec<String>>` — one
  entry per submitted document, positionally aligned. Present only
  when the server minted at least one external id (sharded ingest of
  id-less documents); carries all ids (minted + client-supplied) when
  present. `None` on unsharded deployments and older servers.

### Changed

- `AddDocumentsRequest` gained fields; exact struct-literal
  construction (`AddDocumentsRequest { documents }`) needs
  `..Default::default()`, same as the `SearchRequest` field additions
  in 0.6.0. Wire behaviour of existing requests is unchanged — the new
  fields are skipped during serialisation at their defaults, so
  pre-0.7 servers (which reject unknown JSON fields) are unaffected.

### Unchanged

- Request-body gzip stays **opt-in** (`ClientBuilder::compress_requests`,
  default `false`) per 0.5.1 — no regression.
- `update_index` already supported `compression` / `approximate`
  (since 0.3.0); `compact_index` already sends `{}` with
  `Content-Type: application/json` and maps 409 to `Error::Conflict`;
  `cleanup_orphans` already takes `min_age` / `dry_run` (since 0.5.0).

## [0.6.0] - 2026-05-01

### Added

- `SearchRequest::rerank`, `SearchRequest::candidate_k`, and
  `SearchRequest::rerank_k` fields wire the optional cross-encoder
  reranker. When the server has a reranker configured (via
  `--reranker-url`), set `rerank: true` to rescore the top-`candidate_k`
  HNSW candidates with the reranker and return the top-`rerank_k` (or
  top-`k`). Defaults: `candidate_k = max(4*k, 50)` (server clamps to
  `[k, 1000]`), `rerank_k = k`. No-op against non-rerank-aware servers
  — safe to roll out unconditionally.
- `SearchResult::rerank_score: Option<f32>` — `Some(_)` only when the
  server actually reranked this entry. Carries the cross-encoder's
  native relevance score (different scale from cosine, typically
  -10..10 for bge-reranker-v2-m3) and reflects the result ordering.
  `None` means: server has no reranker, the request didn't ask for
  rerank, or the reranker errored and the server fell back to
  first-stage results.

### Unchanged

- `SearchResult::score` is still always the first-stage cosine
  similarity, regardless of rerank state. Existing client code that
  only reads `score` keeps working — even when accidentally hitting
  a rerank-enabled endpoint.

## [0.5.1] - 2026-04-30

### Fixed

- Request-body gzip is now opt-in. Versions ≤0.5.0 transparently
  gzipped any request body ≥64 KiB and emitted `Content-Encoding: gzip`,
  but the graphann HTTP server does not decode gzipped request bodies.
  The result was silent 400 "Invalid JSON body" errors on `add_documents`
  / `import_documents` batches that crossed the threshold (a single
  50-document batch was enough to trigger it), surfaced by callers as
  intermittent failure modes that depended on payload size. Default
  builders now skip gzip regardless of body size; opt back in via
  `ClientBuilder::compress_requests(true)` when targeting an environment
  that decodes gzip (e.g. behind a proxy that decompresses before
  forwarding to graphann).

### Added

- `ClientBuilder::compress_requests(bool)` to opt into the previous
  auto-gzip behaviour when needed.

## [0.5.0] - 2026-04-30

### Changed (BREAKING)

- `Client::cleanup_orphans` / `BlockingClient::cleanup_orphans` now take
  `min_age: Duration` and `dry_run: bool` parameters. Pass
  `Duration::ZERO, false` to preserve the previous behaviour (server
  defaults: 1h min-age, real sweep). Server enforces a 5-minute floor on
  positive `min_age` values.
- `CleanupOrphansResponse` gains `min_age: String` (Go duration string
  echoed by the server) and `dry_run: bool` fields. Both default to
  empty/false on older servers.

## [0.3.0] - 2026-04-28

### Removed (BREAKING)

- `Client::search_text` / `BlockingClient::search_text` — endpoint deleted
  server-side. Use `Client::search` with `SearchRequest { query: Some(...),
  ..Default::default() }` instead.
- `Client::search_vector` / `BlockingClient::search_vector` — endpoint deleted
  server-side. Use `Client::search` with `SearchRequest { vector: Some(...),
  ..Default::default() }` instead.
- `Client::build_index` / `BlockingClient::build_index` — was a no-op stub;
  endpoint removed server-side.

### Added

- `Client::upsert_resource(index_id, resource_id, req)` /
  `BlockingClient::upsert_resource` — `PUT
  .../resources/{resourceID}`. Atomic create-or-replace: chunks, embeds, and
  swaps prior resource chunks in one request. Returns `UpsertResourceResponse`
  with `resource_id`, `chunks_added`, `chunks_tombstoned`, `operation`
  (`"create"` | `"update"`).
- New types: `UpsertResourceRequest`, `UpsertResourceResponse`.

### Changed

- `CreateIndexRequest` and `UpdateIndexRequest` gain optional
  `compression: Option<String>` and `approximate: Option<bool>`.
- `Index` gains optional `compression: Option<String>` and
  `approximate: Option<bool>`.
- `SearchFilter` gains `equals: HashMap<String, String>` for generic metadata
  pre-filtering. `SearchFilter::is_empty` updated accordingly.
- `compact_index` docstring documents that a 409 response maps to
  `Error::Conflict` (compaction already running — retry after back-off).
- `update_index` docstring drops the outdated "returns 501" note.

## [0.2.0] - 2026-04-25

### Changed (BREAKING)
- Method names on `Client` and `BlockingClient` standardized with the
  Go, Python, and TypeScript SDKs. Wire protocol unchanged — this is a
  source-only break, no behavior change. Migration table:

  | Old (`0.1.x`)        | New (`0.2.0`)            |
  | -------------------- | ------------------------ |
  | `pending_status`     | `get_pending_status`     |
  | `cluster_health`     | `get_cluster_health`     |
  | `cluster_nodes`      | `get_cluster_nodes`      |
  | `cluster_shards`     | `get_cluster_shards`     |
  | `live_index_stats`   | `get_live_stats`         |

- `delete_chunk(index_id, chunk_id: i64) -> DeleteChunkResponse` is
  replaced by `delete_chunks(index_id, chunk_ids: Vec<i64>) ->
  DeleteChunksResponse`. The server route is still
  `DELETE /v1/tenants/{tenantID}/indexes/{indexID}/chunks/{chunkID}`,
  but the handler reads `{"chunk_ids": [...]}` from the body and
  ignores the path id; the SDK now sends a single batched request with
  a sentinel `0` in the path, matching the Go and Python SDKs'
  `DeleteChunks` semantics. To migrate `client.delete_chunk(idx, id)`,
  use `client.delete_chunks(idx, vec![id])`.

### Added
- `DeleteChunksRequest` and `DeleteChunksResponse` in `types`. The
  former wraps `chunk_ids: Vec<i64>`; the latter mirrors the existing
  `DeleteChunkResponse` shape (`{deleted, index_id}`).

## [0.1.1] - 2026-04-25

### Added
- `Client::get_chunk(index_id, chunk_id)` and `Client::delete_chunk(index_id,
  chunk_id)` — per-chunk read + tombstone via
  `GET/DELETE /v1/tenants/{tenantID}/indexes/{indexID}/chunks/{chunkID}`.
  No batch chunk-delete endpoint exists server-side; loop on the per-chunk
  call when you need to drop several at once.
- `Client::sync_documents(org_id, req)` — unified org-scoped ingestion via
  `POST /v1/orgs/{orgID}/documents`. Routes to a shared dedup index when
  `req.shared` is true, otherwise to the user's personal index.
- `Client::list_user_indexes(org_id, user_id)` and
  `Client::list_shared_indexes(org_id)` — org-scoped index discovery via
  `GET /v1/orgs/{orgID}/users/{userID}/indexes` and
  `GET /v1/orgs/{orgID}/shared/indexes`.
- New types: `Chunk`, `DeleteChunkResponse`, `ListUserIndexesResponse`,
  `ListSharedIndexesResponse`. The `Index` struct gained optional `path`,
  `created_by`, and `metadata` fields populated by the org-scoped
  listings (omitted on tenant-scoped routes — backward compatible with
  0.1.0 deserialization).
- New `org` module groups the org-scoped methods alongside the existing
  per-domain modules.
- Blocking parity: `BlockingClient::{get_chunk, delete_chunk,
  sync_documents, list_user_indexes, list_shared_indexes}`.

### Changed
- **LLM settings path + method (server-side migration in lockstep):**
  `get_llm_settings`, `update_llm_settings`, and `delete_llm_settings`
  now hit `/v1/orgs/{orgID}/llm-settings` (was
  `/v1/orgs/{orgID}/settings/llm`, never wired in the default router).
  `update_llm_settings` is `PATCH` (partial merge) — was `PUT`.
- `update_llm_settings` and `delete_llm_settings` return `LlmSettings`
  (was `serde_json::Value`). PATCH responses carry the merged + masked
  settings; DELETE responses carry the package defaults.

### Removed (BREAKING)
- `Client::get_api_key(key_id)` / `BlockingClient::get_api_key(key_id)`.
  The route `GET /v1/tenants/{tenantID}/api-keys/{keyID}` is **not**
  registered server-side; the method
  always returned `Error::NotFound`. Use `Client::list_api_keys` and
  filter client-side when you need a single key's metadata.

## [0.1.0] - 2026-04-25

### Added
- First public release of the Rust SDK.
- Async `Client` + `ClientBuilder` over `reqwest`.
- Optional sync `BlockingClient` behind the `blocking` feature.
- Cargo features: `rustls` (default), `native-tls`, `blocking`, `metrics`.
- Methods covering the GraphANN HTTP API:
  - Health: `health`, `ready`, `version`
  - Tenants: `list_tenants`, `create_tenant`, `get_tenant`, `delete_tenant`
  - Indexes: `list_indexes`, `create_index`, `get_index`, `delete_index`,
    `update_index`, `clear_index`, `build_index`, `compact_index`,
    `live_index_stats`, `get_index_status`
  - Documents: `add_documents`, `import_documents`, `pending_status`,
    `process_pending`, `clear_pending`, `get_document`, `delete_document`,
    `bulk_delete_documents`, `bulk_delete_by_external_ids`,
    `list_documents` (`Stream<Item=Page<DocumentEntry>>`),
    `cleanup_orphans`
  - Search: `search`, `search_text`, `search_vector`, `multi_search`
  - Jobs: `switch_embedding_model`, `get_job`, `list_jobs`,
    `list_tenant_jobs`
  - Cluster: `cluster_nodes`, `cluster_shards`, `cluster_health`
  - LLM settings: `get_llm_settings`, `update_llm_settings`,
    `delete_llm_settings`
  - API keys: `create_api_key`, `list_api_keys`, `get_api_key`,
    `revoke_api_key`
- Hardened transport defaults: connect timeout, idle pool TTL,
  `tcp_nodelay`, configurable `https_only`, custom user agent.
- Honours `Retry-After` on 429/503 and applies exponential backoff
  with deterministic jitter on retryable failures.
- gzip request bodies above 64 KiB.
- Pluggable LRU + TTL response cache (opt-in via builder).
- Tokio-backed singleflight coalescing for concurrent identical
  search calls.
- `tracing`-based internal logging.

### Notes
- The server does not yet expose dedicated `/version` or
  `/v1/tenants/.../api-keys` routes — those SDK methods will surface
  `Error::NotFound` until the corresponding routes ship server-side.
- `update_index` currently returns `501 Not Implemented` from the
  server; the SDK method is provided for forward-compatibility.
