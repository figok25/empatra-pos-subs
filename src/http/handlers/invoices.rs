//! Subscription invoices issued by the Super Admin (blueprint 5.5). An invoice is voided, never deleted.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;

use crate::actions;
use crate::models::{AreaPolicy, BillingPeriod, Invoice, Plan, PlatformSetting, Tenant, User};

#[laravel::input]
pub struct StoreInvoice {
    #[validate(required.message(":Attribute wajib diisi."), exists(Tenant::id).message(":Attribute yang dipilih tidak valid."), invalid = ":Attribute tidak valid.", label = "tenant")]
    tenant_id: u64,
    #[validate(required.message(":Attribute wajib diisi."), exists(Plan::id, filter = Plan::is_active.eq(true)).message(":Attribute yang dipilih tidak valid."), invalid = ":Attribute tidak valid.", label = "paket")]
    plan_id: u64,
    #[validate(invalid = ":Attribute tidak valid.", label = "periode")]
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

/// Only an unpaid invoice can be voided, and not while a proof is waiting for review (see `actions::void_invoice`).
pub async fn void(actor: Authenticated<User>, invoice: Invoice) -> laravel::Result<Redirect> {
    actor.authorize(AreaPolicy::platform, ()).await?;

    actions::void_invoice(&actor, &invoice).await?;

    Ok(Redirect::to("/platform/invoices").with("status", "Invoice dibatalkan."))
}
