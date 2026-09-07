//! Backup management methods on [`crate::Client`].
//!
//! Backups are tenant-scoped: they are *created* from a single index but
//! *listed*, *deleted*, and *restored* at the tenant level. Restoring always
//! targets a destination index, which may differ from the source — that is
//! how a backup is cloned into a new index.

use reqwest::Method;
use serde_json::json;

use crate::client::{path_segment, Client};
use crate::error::Error;
use crate::types::{
    CreateBackupResponse, DeleteBackupResponse, ListBackupsResponse, RestoreBackupRequest,
    RestoreBackupResponse,
};

impl Client {
    /// `GET /v1/tenants/{tenantID}/backups` (uses the default tenant).
    pub async fn list_backups(&self) -> Result<ListBackupsResponse, Error> {
        let tenant = self.require_tenant()?;
        self.list_backups_in_tenant(tenant).await
    }

    /// `GET /v1/tenants/{tenantID}/backups` for an explicit tenant id.
    pub async fn list_backups_in_tenant(
        &self,
        tenant_id: &str,
    ) -> Result<ListBackupsResponse, Error> {
        let path = format!("v1/tenants/{}/backups", path_segment(tenant_id));
        self.request_json(Method::GET, &path, Option::<&()>::None)
            .await
    }

    /// `POST /v1/tenants/{tenantID}/indexes/{indexID}/backups`.
    ///
    /// Snapshots `index_id` into a new backup and returns its metadata
    /// (HTTP 201). The handler reads no body; the SDK sends `{}` because the
    /// server requires `Content-Type: application/json` on every POST.
    pub async fn create_backup(&self, index_id: &str) -> Result<CreateBackupResponse, Error> {
        let tenant = self.require_tenant()?;
        let path = format!(
            "v1/tenants/{}/indexes/{}/backups",
            path_segment(tenant),
            path_segment(index_id)
        );
        self.request_json(Method::POST, &path, Some(&json!({})))
            .await
    }

    /// `DELETE /v1/tenants/{tenantID}/backups/{backupID}`.
    pub async fn delete_backup(&self, backup_id: &str) -> Result<DeleteBackupResponse, Error> {
        let tenant = self.require_tenant()?;
        let path = format!(
            "v1/tenants/{}/backups/{}",
            path_segment(tenant),
            path_segment(backup_id)
        );
        self.request_json(Method::DELETE, &path, Option::<&()>::None)
            .await
    }

    /// `POST /v1/tenants/{tenantID}/backups/{backupID}/restore`.
    ///
    /// Restores `backup_id` into [`RestoreBackupRequest::dest_index`], which
    /// is required. Restoring into an index id that differs from the backup's
    /// source clones the backup rather than rolling it back in place.
    pub async fn restore_backup(
        &self,
        backup_id: &str,
        req: RestoreBackupRequest,
    ) -> Result<RestoreBackupResponse, Error> {
        let tenant = self.require_tenant()?;
        let path = format!(
            "v1/tenants/{}/backups/{}/restore",
            path_segment(tenant),
            path_segment(backup_id)
        );
        self.request_json(Method::POST, &path, Some(&req)).await
    }
}
