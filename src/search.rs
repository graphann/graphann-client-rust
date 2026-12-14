//! Search methods on [`crate::Client`].
//!
//! This module wires the cache + single-flight optimisations on top of
//! the per-endpoint HTTP send. Both layers are opt-in via builder hooks
//! ([`crate::ClientBuilder::cache`] and [`crate::ClientBuilder::singleflight`]).

use std::sync::Arc;

use reqwest::Method;
use tracing::trace;

use crate::client::{path_segment, Client};
use crate::error::Error;
use crate::types::{
    BatchSearchRequest, BatchSearchResponse, MultiSearchRequest, MultiSearchResponse,
    SearchRequest, SearchResponse,
};

/// Largest `context_budget.tokens` the server accepts. The smallest is 1, which
/// `NonZeroU64` already enforces.
const MAX_CONTEXT_BUDGET_TOKENS: u64 = 32768;

/// Repeats the server checks that need only the request: `min_score` and
/// `min_score_on` go together, `min_score` is finite, and `context_budget.tokens`
/// is within bounds. Returns [`Error::Other`] before anything is sent.
pub(crate) fn validate_search_request(req: &SearchRequest) -> Result<(), Error> {
    let invalid = |msg: &str| Error::Other(format!("invalid search request: {msg}"));
    match (req.min_score, req.min_score_on) {
        (None, Some(_)) => return Err(invalid("min_score_on requires min_score")),
        (Some(v), _) if !v.is_finite() => return Err(invalid("min_score must be a finite number")),
        (Some(_), None) => {
            return Err(invalid(
                "min_score requires min_score_on (\"score\" or \"rerank_score\")",
            ))
        }
        _ => {}
    }
    if let Some(budget) = &req.context_budget {
        if budget.tokens.get() > MAX_CONTEXT_BUDGET_TOKENS {
            return Err(invalid("context_budget.tokens must be between 1 and 32768"));
        }
    }
    Ok(())
}

impl Client {
    /// `POST /v1/tenants/{tenantID}/indexes/{indexID}/search`.
    ///
    /// Honours the optional response cache and singleflight coalescer.
    pub async fn search(
        &self,
        index_id: &str,
        req: SearchRequest,
    ) -> Result<SearchResponse, Error> {
        validate_search_request(&req)?;
        let tenant = self.require_tenant()?;
        let path = format!(
            "v1/tenants/{}/indexes/{}/search",
            path_segment(tenant),
            path_segment(index_id)
        );
        self.cached_search(&path, req).await
    }

    /// `POST /v1/tenants/{tenantID}/indexes/{indexID}/search/batch`.
    ///
    /// Runs every query in [`BatchSearchRequest::queries`] against one index
    /// in a single round trip, amortising request overhead and letting the
    /// server share work across the batch. Results come back in request
    /// order.
    ///
    /// `recency` is refused in a batch: the server answers 400 for the whole
    /// batch. When an entry has `error` set, its `results` is empty.
    ///
    /// Deliberately **not** cached or coalesced: a batch is keyed by its
    /// whole query set, so hit rates collapse while the cache entries stay
    /// large. Use [`Client::search`] when you want the cache.
    pub async fn search_batch(
        &self,
        index_id: &str,
        req: BatchSearchRequest,
    ) -> Result<BatchSearchResponse, Error> {
        for (i, query) in req.queries.iter().enumerate() {
            validate_search_request(query)
                .map_err(|e| Error::Other(format!("queries[{i}]: {e}")))?;
        }
        let tenant = self.require_tenant()?;
        let path = format!(
            "v1/tenants/{}/indexes/{}/search/batch",
            path_segment(tenant),
            path_segment(index_id)
        );
        self.request_json(Method::POST, &path, Some(&req)).await
    }

    /// `POST /v1/orgs/{orgID}/users/{userID}/search` — multi-source
    /// search across an org's indexes with RBAC filtering.
    pub async fn multi_search(
        &self,
        org_id: &str,
        user_id: &str,
        req: MultiSearchRequest,
    ) -> Result<MultiSearchResponse, Error> {
        let path = format!(
            "v1/orgs/{}/users/{}/search",
            path_segment(org_id),
            path_segment(user_id)
        );
        self.request_results_json(Method::POST, &path, Some(&req))
            .await
    }

    /// Like `request_json`, for the responses whose `results` older servers
    /// send as `null` when nothing matches. The generated `Vec` field accepts an
    /// absent key but not `null`, and the generated file must not be edited.
    async fn request_results_json<B, T>(
        &self,
        method: Method,
        path: &str,
        body: Option<&B>,
    ) -> Result<T, Error>
    where
        B: serde::Serialize + ?Sized,
        T: serde::de::DeserializeOwned,
    {
        let bytes = self.send_json(method, path, body).await?;
        let mut value: serde_json::Value = serde_json::from_slice(&bytes)?;
        if let Some(obj) = value.as_object_mut() {
            if obj.get("results").is_some_and(serde_json::Value::is_null) {
                obj.remove("results");
            }
        }
        Ok(serde_json::from_value(value)?)
    }

    async fn cached_search(&self, path: &str, req: SearchRequest) -> Result<SearchResponse, Error> {
        let cache_key = format!(
            "{path}|{}",
            serde_json::to_string(&req).map_err(Error::Decode)?
        );

        // Serialize lookup with invalidation; never hold the lock over an await.
        let (generation, hit) = {
            let generation = self.inner.cache_generation.lock();
            (
                *generation,
                self.cache().and_then(|cache| cache.get(&cache_key)),
            )
        };
        if let Some(hit) = hit {
            trace!(%path, "search cache hit");
            #[cfg(feature = "metrics")]
            self.report_cache(true);
            return Ok((*hit).clone());
        }
        #[cfg(feature = "metrics")]
        if self.cache().is_some() {
            self.report_cache(false);
        }

        // Coalesce concurrent identical calls.
        if let Some(sf) = self.singleflight() {
            let key = format!("{generation}|{cache_key}");
            let client = self.clone();
            let req_for_call = req.clone();
            let path_owned = path.to_string();
            let result = sf
                .do_call(key, || async move {
                    client
                        .request_results_json::<_, SearchResponse>(
                            Method::POST,
                            &path_owned,
                            Some(&req_for_call),
                        )
                        .await
                        .map(Arc::new)
                        .map_err(|e| e.to_string())
                })
                .await;
            return match result {
                Ok(arc) => {
                    self.cache_search(generation, cache_key, arc.clone());
                    Ok((*arc).clone())
                }
                Err(msg) => Err(Error::Other(msg)),
            };
        }

        let resp: SearchResponse = self
            .request_results_json(Method::POST, path, Some(&req))
            .await?;
        if self.cache().is_some() {
            self.cache_search(generation, cache_key, Arc::new(resp.clone()));
        }
        Ok(resp)
    }

    #[cfg(feature = "metrics")]
    fn report_cache(&self, hit: bool) {
        if let Some(hook) = self.inner.metrics.read().clone() {
            hook.on_cache(hit);
        }
    }
}
