//! A tenant admin asks for an invoice of their own, or withdraws one that is still unpaid (blueprint 5.5).
//! The tenant always comes from the signed-in user, never from the request.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;
use serde_json::json;

use crate::actions::{self, Requested};
use crate::http::handlers::billing;
use crate::models::{
    AreaPolicy, BillingPeriod, Invoice, InvoiceStatus, Plan, PlatformSetting, Tenant, TenantAccess, User,
    current_tenant_id,
};

#[laravel::input]
pub struct StoreInvoiceRequest {
    #[validate(required.message(":Attribute wajib diisi."), exists(Plan::id, filter = Plan::is_active.eq(true)).message(":Attribute yang dipilih tidak valid."), invalid = ":Attribute tidak valid.", label = "paket")]
    plan_id: u64,
    #[validate(invalid = ":Attribute tidak valid.", label = "periode")]
    period: BillingPeriod,
}

impl ValidatesRequest for StoreInvoiceRequest {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(AreaPolicy::admin_panel, ()).await
    }
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let tenant = active_tenant().await?;
    let access = TenantAccess::of(&tenant).await?;
    let plans = Plan::query()
        .filter(Plan::is_active.eq(true))
        .order_by(Plan::price.asc())
        .get()
        .await?
        .iter()
        .map(|plan| {
            json!({
                "id": plan.id,
                "name": &plan.name,
                "price": &plan.price,
                "yearly_price": actions::amount_for(plan, BillingPeriod::Yearly),
                "max_outlets": plan.max_outlets,
                "max_users": plan.max_users,
                "max_products": plan.max_products,
                "has_members": plan.has_members,
                "has_export": plan.has_export,
                "has_accounting_reports": plan.has_accounting_reports,
            })
        })
        .collect::<Vec<_>>();
    let unpaid = Invoice::query()
        .filter(Invoice::tenant_id.eq(tenant.id) & Invoice::status.eq(InvoiceStatus::Unpaid))
        .first()
        .await?;

    Ok(inertia::render(
        "admin/billing/Request",
        props! {
            "name" => &user.name,
            "tenant" => &tenant.name,
            "access" => access,
            "plans" => plans,
            "hasBankAccount" => PlatformSetting::current().await?.is_some(),
            "unpaidInvoiceId" => unpaid.map(|invoice| invoice.id),
        },
    ))
}

pub async fn store(actor: Authenticated<User>, Valid(form): Valid<StoreInvoiceRequest>) -> laravel::Result<Redirect> {
    let tenant = active_tenant().await?;
    let plan = Plan::find_or_fail(form.plan_id).await?;

    let (invoice, message) = match actions::request_invoice(&actor, &tenant, &plan, form.period).await? {
        Requested::Issued(invoice) => (
            invoice,
            "Invoice berhasil dibuat. Transfer sesuai nominal, lalu kirim bukti pembayaran.",
        ),
        Requested::Existing(invoice) => (
            invoice,
            "Masih ada invoice yang belum dibayar. Bayar atau batalkan invoice ini dulu.",
        ),
    };

    Ok(Redirect::to(format!("/admin/billing/{}", invoice.id)).with("status", message))
}

pub async fn destroy(actor: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Redirect> {
    actor.authorize(AreaPolicy::admin_panel, ()).await?;

    let tenant = active_tenant().await?;
    let invoice = billing::tenant_invoice(tenant.id, id).await?;

    actions::void_invoice(&actor, &invoice).await?;

    Ok(Redirect::to("/admin/billing").with("status", "Invoice dibatalkan."))
}

async fn active_tenant() -> laravel::Result<Tenant> {
    Tenant::find_or_fail(current_tenant_id().or_abort(404)?).await
}
