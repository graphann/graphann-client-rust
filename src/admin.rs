//! Admin-only methods on [`crate::Client`].
//!
//! The other admin routes (`cleanup-orphans`, global GC) live next to the
//! document methods they sweep, in [`crate::documents`].

use reqwest::Method;

use crate::client::Client;
use crate::error::Error;
use crate::types::{
    AdminBackupList, ApiKeyStatusResponse, BackupScheduleStatus, EmbedSpaceAdminResponse,
    ListAllBackupsOptions,
};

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

    /// `GET /v1/admin/api-key-status` — admin-only.
    ///
    /// Per-tenant active-key counts and lock state plus the node's auth
    /// posture. Never returns key material.
    pub async fn get_api_key_status(&self) -> Result<ApiKeyStatusResponse, Error> {
        self.request_json(Method::GET, "v1/admin/api-key-status", Option::<&()>::None)
            .await
    }

    /// `GET /v1/admin/backups` — admin-only, keyset-paginated.
    ///
    /// Lists backups across tenants, newest first. Feed
    /// [`AdminBackupList::next_cursor`] back through
    /// [`ListAllBackupsOptions::cursor`] until it comes back empty. Only
    /// routed when the server has backup storage (`--backup-dir` or
    /// `--backup-s3-bucket`); otherwise the call returns [`Error::NotFound`].
    pub async fn list_all_backups(
        &self,
        opts: ListAllBackupsOptions,
    ) -> Result<AdminBackupList, Error> {
        // Scoped so the non-`Send` serializer is not held across the await.
        let query = {
            let mut query = url::form_urlencoded::Serializer::new(String::new());
            if let Some(tenant_id) = &opts.tenant_id {
                query.append_pair("tenant_id", tenant_id);
            }
            if let Some(index_id) = &opts.index_id {
                query.append_pair("index_id", index_id);
            }
            if let Some(limit) = opts.limit {
                query.append_pair("limit", &limit.to_string());
            }
            if let Some(cursor) = &opts.cursor {
                query.append_pair("cursor", cursor);
            }
            query.finish()
        };
        let path = if query.is_empty() {
            "v1/admin/backups".to_string()
        } else {
            format!("v1/admin/backups?{query}")
        };
        self.request_json(Method::GET, &path, Option::<&()>::None)
            .await
    }

    /// `GET /v1/admin/backups/status` — admin-only.
    ///
    /// State of the scheduled-backup loop; `enabled` is false when no
    /// `--backup-cron` schedule is configured. Only routed when the server
    /// has backup storage configured.
    pub async fn get_backup_status(&self) -> Result<BackupScheduleStatus, Error> {
        self.request_json(Method::GET, "v1/admin/backups/status", Option::<&()>::None)
            .await
    }
}
