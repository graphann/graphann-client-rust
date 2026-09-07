//! Admin-only methods on [`crate::Client`].
//!
//! The other admin routes (`cleanup-orphans`, global GC) live next to the
//! document methods they sweep, in [`crate::documents`].

use reqwest::Method;

use crate::client::Client;
use crate::error::Error;
use crate::types::EmbedSpaceAdminResponse;

impl Client {
    /// `GET /v1/admin/embed-space` — admin-only.
    ///
    /// Reports the server's embedding-space policy and one row per index
    /// describing how that index sits against it. Use it to find indexes
    /// whose embedding space has drifted from the server default before
    /// switching models or rebuilding.
    pub async fn embed_space_admin(&self) -> Result<EmbedSpaceAdminResponse, Error> {
        self.request_json(Method::GET, "v1/admin/embed-space", Option::<&()>::None)
            .await
    }
}
