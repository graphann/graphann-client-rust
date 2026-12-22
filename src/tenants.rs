//! Tenant CRUD methods on [`crate::Client`].

use reqwest::Method;

use crate::client::{path_segment, Client};
use crate::error::Error;
use crate::types::{
    CreateTenantRequest, DeleteTenantResponse, ListTenantsResponse, Tenant, TenantQuotaResponse,
    TenantResponse, UpdateTenantQuotaRequest,
};

impl Client {
    /// `GET /v1/tenants`. Lists every tenant the caller can see.
    pub async fn list_tenants(&self) -> Result<ListTenantsResponse, Error> {
        self.request_json(Method::GET, "v1/tenants", Option::<&()>::None)
            .await
    }

    /// `POST /v1/tenants`. Creates a new tenant. An existing `id` returns that
    /// tenant to a node admin and `Error::Conflict` to other callers.
    pub async fn create_tenant(&self, req: CreateTenantRequest) -> Result<TenantResponse, Error> {
        self.request_json(Method::POST, "v1/tenants", Some(&req))
            .await
    }

    /// `GET /v1/tenants/{tenantID}`.
    pub async fn get_tenant(&self, tenant_id: &str) -> Result<Tenant, Error> {
        let path = format!("v1/tenants/{}", path_segment(tenant_id));
        self.request_json(Method::GET, &path, Option::<&()>::None)
            .await
    }

    /// `DELETE /v1/tenants/{tenantID}`. Removes the tenant and all its
    /// indexes. Idempotent at the route level — returns `Error::NotFound`
    /// if the tenant does not exist.
    pub async fn delete_tenant(&self, tenant_id: &str) -> Result<DeleteTenantResponse, Error> {
        let path = format!("v1/tenants/{}", path_segment(tenant_id));
        self.request_json(Method::DELETE, &path, Option::<&()>::None)
            .await
    }

    /// `GET /v1/tenants/{tenantID}/quota`. Reports the tenant's storage
    /// quota and current usage. A `max_storage_gb` of 0 means unlimited.
    pub async fn get_tenant_quota(&self, tenant_id: &str) -> Result<TenantQuotaResponse, Error> {
        let path = format!("v1/tenants/{}/quota", path_segment(tenant_id));
        self.request_json(Method::GET, &path, Option::<&()>::None)
            .await
    }

    /// `PUT /v1/tenants/{tenantID}/quota`. Sets the tenant's storage quota
    /// (0 = unlimited) and returns the updated quota.
    ///
    /// Operator control: the server requires the node admin token whenever
    /// one is configured, so a tenant API key alone gets
    /// [`Error::Authorization`].
    pub async fn update_tenant_quota(
        &self,
        tenant_id: &str,
        req: UpdateTenantQuotaRequest,
    ) -> Result<TenantQuotaResponse, Error> {
        let path = format!("v1/tenants/{}/quota", path_segment(tenant_id));
        self.request_json(Method::PUT, &path, Some(&req)).await
    }
}
