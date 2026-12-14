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

impl Client {
    /// `POST /v1/tenants/{tenantID}/indexes/{indexID}/search`.
    ///
    /// Honours the optional response cache and singleflight coalescer.
    pub async fn search(
        &self,
        index_id: &str,
        req: SearchRequest,
    ) -> Result<SearchResponse, Error> {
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
    /// batch. When an entry has `error` set, its `results` is null or absent.
    ///
    /// Deliberately **not** cached or coalesced: a batch is keyed by its
    /// whole query set, so hit rates collapse while the cache entries stay
    /// large. Use [`Client::search`] when you want the cache.
    pub async fn search_batch(
        &self,
        index_id: &str,
        req: BatchSearchRequest,
    ) -> Result<BatchSearchResponse, Error> {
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
        self.request_json(Method::POST, &path, Some(&req)).await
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
                        .request_json::<_, SearchResponse>(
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

        let resp: SearchResponse = self.request_json(Method::POST, path, Some(&req)).await?;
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
