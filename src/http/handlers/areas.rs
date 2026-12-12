//! The three areas. The admin and cashier pages are placeholders that grow with the modules of later phases.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{
    AreaPolicy, Invoice, InvoiceStatus, PaymentStatus, PlatformPayment, Tenant, TenantAccess, User, current_tenant_id,
};

pub async fn platform(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::platform, ()).await?;

    let tenants = Tenant::query().latest(Tenant::created_at).get().await?;

    let mut access = Vec::with_capacity(tenants.len());
    for tenant in &tenants {
        access.push(json!({ "tenant_id": tenant.id, "access": TenantAccess::of(tenant).await? }));
    }

    let waiting_payments = PlatformPayment::query()
        .filter(PlatformPayment::status.eq(PaymentStatus::Submitted))
        .count()
        .await?;
    let unpaid_invoices = Invoice::query()
        .filter(Invoice::status.eq(InvoiceStatus::Unpaid))
        .count()
        .await?;

    Ok(inertia::render(
        "platform/Dashboard",
        props! {
            "name" => &user.name,
            "tenants" => tenants,
            "access" => access,
            "waitingPayments" => waiting_payments,
            "unpaidInvoices" => unpaid_invoices,
        },
    ))
}

pub async fn admin(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    tenant_page("admin/Dashboard", &user).await
}

pub async fn cashier(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::cashier_panel, ()).await?;

    tenant_page("cashier/Home", &user).await
}

async fn tenant_page(component: &str, user: &User) -> laravel::Result<Page> {
    let tenant_id = current_tenant_id().ok_or_else(|| laravel::Error::msg("there is no active tenant"))?;
    let tenant = Tenant::find_or_fail(tenant_id).await?;
    let access = TenantAccess::of(&tenant).await?;

    Ok(inertia::render(
        component,
        props! {
            "name" => &user.name,
            "role" => user.role,
            "tenant" => &tenant.name,
            "tenantId" => tenant.id,
            "access" => access,
        },
    ))
}
