//! Subscription invoices issued by the Super Admin (blueprint 5.5). An invoice is voided, never deleted.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;
use serde_json::json;

use crate::actions;
use crate::models::{
    AreaPolicy, AuditLog, BillingPeriod, Invoice, InvoiceStatus, PaymentStatus, Plan, PlatformPayment, PlatformSetting,
    Tenant, User,
};

#[laravel::input]
pub struct StoreInvoice {
    #[validate(required, exists(Tenant::id))]
    tenant_id: u64,
    #[validate(required, exists(Plan::id, filter = Plan::is_active.eq(true)))]
    plan_id: u64,
    period: BillingPeriod,
}

impl ValidatesRequest for StoreInvoice {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(AreaPolicy::platform, ()).await
    }
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::platform, ()).await?;

    let invoices = Invoice::query().latest(Invoice::issued_at).limit(200).get().await?;
    let tenants = Tenant::query().order_by(Tenant::name.asc()).get().await?;

    Ok(inertia::render(
        "platform/invoices/Index",
        props! { "name" => &user.name, "invoices" => invoices, "tenants" => tenants },
    ))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::platform, ()).await?;

    let tenants = Tenant::query().order_by(Tenant::name.asc()).get().await?;
    let plans = Plan::query()
        .filter(Plan::is_active.eq(true))
        .order_by(Plan::price.asc())
        .get()
        .await?;
    let has_bank_account = PlatformSetting::current().await?.is_some();

    Ok(inertia::render(
        "platform/invoices/Create",
        props! {
            "name" => &user.name,
            "tenants" => tenants,
            "plans" => plans,
            "hasBankAccount" => has_bank_account,
        },
    ))
}

pub async fn store(actor: Authenticated<User>, Valid(form): Valid<StoreInvoice>) -> laravel::Result<Redirect> {
    let tenant = Tenant::find_or_fail(form.tenant_id).await?;
    let plan = Plan::find_or_fail(form.plan_id).await?;

    db::transaction(async |_| {
        actions::issue_invoice(&actor, &tenant, &plan, form.period).await?;

        Ok(())
    })
    .await?;

    Ok(Redirect::to("/platform/invoices").with("status", "Invoice berhasil dibuat."))
}

/// Only an unpaid invoice can be voided, so a paid one never disappears from the books. An invoice with a proof
/// waiting for review cannot be voided either: the tenant's payment has to be reviewed first.
pub async fn void(actor: Authenticated<User>, mut invoice: Invoice) -> laravel::Result<Redirect> {
    actor.authorize(AreaPolicy::platform, ()).await?;
    laravel::abort_unless(invoice.status == InvoiceStatus::Unpaid, 409)?;

    let waiting = PlatformPayment::query()
        .filter(PlatformPayment::invoice_id.eq(invoice.id) & PlatformPayment::status.eq(PaymentStatus::Submitted))
        .first()
        .await?;
    laravel::abort_unless(waiting.is_none(), 409)?;

    db::transaction(async |_| {
        update!(invoice {
            status: InvoiceStatus::Voided
        })
        .await?;

        AuditLog::record(
            &actor,
            "invoice.voided",
            "invoice",
            invoice.id,
            json!({ "number": invoice.number, "tenant_id": invoice.tenant_id }),
        )
        .await
    })
    .await?;

    Ok(Redirect::to("/platform/invoices").with("status", "Invoice dibatalkan."))
}
