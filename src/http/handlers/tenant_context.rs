//! What every page of the tenant's admin panel needs: the active tenant and what its subscription allows.

use crate::models::{Tenant, TenantAccess, current_tenant_id};

pub(super) async fn tenant_context() -> laravel::Result<(Tenant, TenantAccess)> {
    let tenant_id = current_tenant_id().ok_or_else(|| laravel::Error::msg("there is no active tenant"))?;
    let tenant = Tenant::find_or_fail(tenant_id).await?;
    let access = TenantAccess::of(&tenant).await?;

    Ok((tenant, access))
}
