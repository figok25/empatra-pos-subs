//! The three areas. The admin and cashier pages are placeholders that grow with the modules of later phases.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde_json::json;

use super::tenant_context::tenant_context;
use crate::models::{
    AreaPolicy, Invoice, InvoiceStatus, Outlet, PaymentStatus, PlatformPayment, Role, Subscription, SubscriptionStatus,
    Tenant, TenantAccess, User, UserOutlet, current_tenant_id, within_tenant,
};

/// A subscription that ends within this many days is listed as ending soon (the same as the grace period).
const ENDING_SOON_DAYS: i32 = 7;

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

    let open_subscriptions = Subscription::query()
        .filter(
            (Subscription::status.eq(SubscriptionStatus::Trialing)
                | Subscription::status.eq(SubscriptionStatus::Active))
                & Subscription::ends_at.gt(laravel::now()),
        )
        .order_by(Subscription::ends_at.asc())
        .get()
        .await?;

    // MRR: the monthly plan price of every running paid subscription. A yearly subscription counts its monthly
    // price in full, although the tenant pays ten months for twelve.
    let mrr = open_subscriptions
        .iter()
        .filter(|subscription| subscription.status == SubscriptionStatus::Active)
        .fold(Decimal::from(0), |total, subscription| {
            total + subscription.price.clone()
        });

    let ending_before: Timestamp = laravel::now().plus(ENDING_SOON_DAYS.days()).into();
    let ending_soon: Vec<_> = open_subscriptions
        .iter()
        .filter(|subscription| subscription.ends_at <= ending_before)
        .filter_map(|subscription| {
            let tenant = tenants.iter().find(|tenant| tenant.id == subscription.tenant_id)?;

            Some(json!({
                "tenant_id": tenant.id,
                "tenant_name": &tenant.name,
                "plan_name": &subscription.plan_name,
                "trialing": subscription.status == SubscriptionStatus::Trialing,
                "ends_at": subscription.ends_at,
            }))
        })
        .collect();

    Ok(inertia::render(
        "platform/Dashboard",
        props! {
            "name" => &user.name,
            "tenants" => tenants,
            "access" => access,
            "waitingPayments" => waiting_payments,
            "unpaidInvoices" => unpaid_invoices,
            "mrr" => mrr,
            "endingSoon" => ending_soon,
            "endingSoonDays" => ENDING_SOON_DAYS,
        },
    ))
}

pub async fn admin(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    tenant_page("admin/Dashboard", &user).await
}

pub async fn cashier(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::cashier_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;

    // A cashier sells at the outlets assigned to them; an admin may sell at any active outlet. An assignment to
    // a deactivated outlet is kept but does not count here (D80), so `assigned` tells "none assigned" from "all
    // of them switched off".
    let (outlets, assigned) = within_tenant(async || {
        let active = Outlet::query()
            .filter(Outlet::is_active.eq(true))
            .order_by(Outlet::name.asc())
            .order_by(Outlet::id.asc())
            .get()
            .await?;

        if user.role == Role::TenantAdmin {
            let total = active.len();
            return Ok((active, total));
        }

        let rows = UserOutlet::query()
            .filter(UserOutlet::user_id.eq(user.id))
            .get()
            .await?;
        let mine: Vec<Outlet> = active
            .into_iter()
            .filter(|outlet| rows.iter().any(|row| row.outlet_id == outlet.id))
            .collect();

        Ok((mine, rows.len()))
    })
    .await?;

    Ok(inertia::render(
        "cashier/Home",
        props! {
            "name" => &user.name,
            "role" => user.role,
            "tenant" => &tenant.name,
            "tenantId" => tenant.id,
            "access" => access,
            "outlets" => outlets
                .iter()
                .map(|outlet| json!({ "id": outlet.id, "code": &outlet.code, "name": &outlet.name }))
                .collect::<Vec<_>>(),
            "assigned" => assigned,
        },
    ))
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
