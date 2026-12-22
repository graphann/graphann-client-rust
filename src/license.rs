//! License methods on [`crate::Client`].
//!
//! Both routes are server-global — they are not tenant-scoped and do not
//! need a tenant id on the client.

use reqwest::Method;

use crate::client::Client;
use crate::error::Error;
use crate::types::{LicenseAuditEvent, LicenseStatus};

impl Client {
    /// `GET /v1/license/status`.
    ///
    /// Reports the active license, its state, and the entitlements it
    /// grants (tenant, memory, CPU and disk ceilings).
    pub async fn license_status(&self) -> Result<LicenseStatus, Error> {
        self.request_json(Method::GET, "v1/license/status", Option::<&()>::None)
            .await
    }

    /// `GET /v1/license/audit`.
    ///
    /// Returns the license audit trail, newest first. `limit` caps the
    /// number of events; pass `None` for the server default.
    pub async fn license_audit(&self, limit: Option<u32>) -> Result<Vec<LicenseAuditEvent>, Error> {
        let path = match limit {
            Some(n) => format!("v1/license/audit?limit={n}"),
            None => "v1/license/audit".to_string(),
        };
        let events: Option<Vec<LicenseAuditEvent>> = self
            .request_json(Method::GET, &path, Option::<&()>::None)
            .await?;
        Ok(events.unwrap_or_default())
    }
}
