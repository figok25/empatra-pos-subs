use laravel::errors::Status;
use laravel::http::{Next, Request, Response, middleware};

use crate::models::{Tenant, TenantAccess, current_tenant_id};

/// What a route needs from the tenant's subscription.
#[derive(Clone, Copy)]
pub enum Needs {
    /// Any tenant that is not suspended, so admins can still sign in and see their subscription.
    Billing,
    /// Day-to-day work such as selling, which stops once the subscription and its grace period are over.
    Operations,
}

#[derive(Debug, thiserror::Error, Status)]
pub enum TenantBlocked {
    #[error("Akun usaha ini sedang ditangguhkan. Hubungi Empatra untuk bantuan.")]
    #[status(403)]
    Suspended,
    #[error("Langganan usaha ini sudah berakhir. Perpanjang langganan untuk melanjutkan transaksi.")]
    #[status(402)]
    Lapsed,
}

/// Blueprint 9.5 step 4. Register it after `resolve_tenant`; requests without an active tenant pass through.
#[middleware]
pub async fn check_subscription(request: Request, next: Next, needs: Needs) -> laravel::Result<Response> {
    let Some(tenant_id) = current_tenant_id() else {
        return Ok(next.run(request).await);
    };

    let tenant = Tenant::find_or_fail(tenant_id).await?;

    match TenantAccess::of(&tenant).await? {
        TenantAccess::Suspended => Err(TenantBlocked::Suspended.into()),
        TenantAccess::Lapsed { .. } if matches!(needs, Needs::Operations) => Err(TenantBlocked::Lapsed.into()),
        _ => Ok(next.run(request).await),
    }
}
