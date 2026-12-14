//! Billing for a tenant's admin: its own invoices, the bank account to pay into, and proof-of-transfer uploads.
//! Invoices and payments are platform tables, so every query here filters by the active tenant itself.

use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::storage::{self, FileResponse};
use laravel::validation::ValidatesRequest;

use crate::actions;
use crate::models::{
    AreaPolicy, Invoice, InvoiceStatus, PaymentStatus, PlatformPayment, Tenant, TenantAccess, User, current_tenant_id,
};

#[laravel::input]
pub struct StorePayment {
    #[validate(required.message(":Attribute wajib diisi."), mimes("image/jpeg", "image/png", "application/pdf").message(":Attribute harus berupa berkas JPEG, PNG, atau PDF."), max_kilobytes(2048).message(":Attribute maksimal 2 MB."), invalid = ":Attribute tidak valid.", label = "bukti transfer")]
    proof: UploadedFile,
    #[validate(max_length(500).message(":Attribute maksimal :max karakter."), label = "keterangan")]
    note: Option<String>,
}

impl ValidatesRequest for StorePayment {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(AreaPolicy::admin_panel, ()).await
    }
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = context().await?;
    let invoices = Invoice::query()
        .filter(Invoice::tenant_id.eq(tenant.id))
        .latest(Invoice::issued_at)
        .limit(100)
        .get()
        .await?;
    let payments = PlatformPayment::query()
        .filter(PlatformPayment::tenant_id.eq(tenant.id))
        .latest(PlatformPayment::submitted_at)
        .limit(300)
        .get()
        .await?;

    Ok(inertia::render(
        "admin/billing/Index",
        props! {
            "name" => &user.name,
            "tenant" => &tenant.name,
            "access" => access,
            "invoices" => invoices,
            "payments" => payments,
        },
    ))
}

pub async fn show(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = context().await?;
    let invoice = tenant_invoice(tenant.id, id).await?;
    let payments = PlatformPayment::query()
        .filter(PlatformPayment::invoice_id.eq(invoice.id))
        .latest(PlatformPayment::submitted_at)
        .get()
        .await?;
    let waiting_or_accepted = payments
        .iter()
        .any(|payment| matches!(payment.status, PaymentStatus::Submitted | PaymentStatus::Verified));
    let can_pay = invoice.status == InvoiceStatus::Unpaid && !waiting_or_accepted;
    let waiting_for_review = payments
        .iter()
        .any(|payment| payment.status == PaymentStatus::Submitted);
    let can_cancel = invoice.status == InvoiceStatus::Unpaid && !waiting_for_review;

    Ok(inertia::render(
        "admin/billing/Show",
        props! {
            "name" => &user.name,
            "tenant" => &tenant.name,
            "access" => access,
            "invoice" => invoice,
            "payments" => payments,
            "canPay" => can_pay,
            "canCancel" => can_cancel,
        },
    ))
}

pub async fn store(
    actor: Authenticated<User>,
    Params(id): Params<u64>,
    Valid(form): Valid<StorePayment>,
) -> laravel::Result<Redirect> {
    let tenant_id = active_tenant_id()?;
    let invoice = tenant_invoice(tenant_id, id).await?;

    actions::submit_payment(&actor, &invoice, form.proof, form.note).await?;

    Ok(Redirect::to(format!("/admin/billing/{}", invoice.id))
        .with("status", "Bukti pembayaran terkirim dan menunggu verifikasi."))
}

/// Streams a proof back, but only to the admin of the tenant that uploaded it.
pub async fn proof(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<FileResponse> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let payment = PlatformPayment::query()
        .filter(PlatformPayment::id.eq(id) & PlatformPayment::tenant_id.eq(active_tenant_id()?))
        .first_or_fail()
        .await?;

    storage::response(&payment.proof_path)
}

fn active_tenant_id() -> laravel::Result<u64> {
    current_tenant_id().ok_or_else(|| laravel::Error::msg("there is no active tenant"))
}

async fn context() -> laravel::Result<(Tenant, TenantAccess)> {
    let tenant = Tenant::find_or_fail(active_tenant_id()?).await?;
    let access = TenantAccess::of(&tenant).await?;

    Ok((tenant, access))
}

/// An invoice of another tenant is a `404`, the same as one that does not exist.
pub(super) async fn tenant_invoice(tenant_id: u64, id: u64) -> laravel::Result<Invoice> {
    Invoice::query()
        .filter(Invoice::id.eq(id) & Invoice::tenant_id.eq(tenant_id))
        .first_or_fail()
        .await
}
