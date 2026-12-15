//! The Super Admin reviews the proofs of transfer that tenants send (blueprint 5.5). Approving a payment is what
//! makes an invoice paid and extends the tenant's subscription; uploading a proof never does.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::storage::{self, FileResponse};
use laravel::validation::ValidatesRequest;

use crate::actions;
use crate::models::{AreaPolicy, Invoice, InvoiceStatus, PaymentStatus, PlatformPayment, Tenant, User};

#[laravel::input]
pub struct RejectPayment {
    #[validate(required.message(":Attribute wajib diisi."), max_length(500).message(":Attribute maksimal :max karakter."), label = "alasan penolakan")]
    reason: String,
}

impl ValidatesRequest for RejectPayment {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(AreaPolicy::platform, ()).await
    }
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::platform, ()).await?;

    let payments = PlatformPayment::query()
        .latest(PlatformPayment::submitted_at)
        .limit(200)
        .get()
        .await?;
    let invoice_ids: Vec<u64> = payments.iter().map(|payment| payment.invoice_id).collect();
    let invoices = Invoice::query().filter(Invoice::id.is_in(invoice_ids)).get().await?;
    let tenants = Tenant::query().order_by(Tenant::name.asc()).get().await?;

    Ok(inertia::render(
        "platform/payments/Index",
        props! { "name" => &user.name, "payments" => payments, "invoices" => invoices, "tenants" => tenants },
    ))
}

pub async fn show(user: Authenticated<User>, payment: PlatformPayment) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::platform, ()).await?;

    let invoice = Invoice::find_or_fail(payment.invoice_id).await?;
    let tenant = Tenant::find_or_fail(payment.tenant_id).await?;
    // A proof can only be approved while its invoice is still unpaid; otherwise it can only be rejected.
    let can_approve = payment.status == PaymentStatus::Submitted && invoice.status == InvoiceStatus::Unpaid;

    Ok(inertia::render(
        "platform/payments/Show",
        props! {
            "name" => &user.name,
            "payment" => &payment,
            "invoice" => invoice,
            "tenant" => &tenant.name,
            "canApprove" => can_approve,
        },
    ))
}

pub async fn proof(user: Authenticated<User>, payment: PlatformPayment) -> laravel::Result<FileResponse> {
    user.authorize(AreaPolicy::platform, ()).await?;

    storage::response(&payment.proof_path)
}

pub async fn approve(actor: Authenticated<User>, payment: PlatformPayment) -> laravel::Result<Redirect> {
    actor.authorize(AreaPolicy::platform, ()).await?;

    actions::approve_payment(&actor, payment.id).await?;

    Ok(Redirect::to("/platform/payments").with("status", "Pembayaran disetujui. Langganan tenant sudah diperpanjang."))
}

pub async fn reject(
    actor: Authenticated<User>,
    payment: PlatformPayment,
    Valid(form): Valid<RejectPayment>,
) -> laravel::Result<Redirect> {
    actions::reject_payment(&actor, payment.id, form.reason).await?;

    Ok(Redirect::to("/platform/payments").with("status", "Pembayaran ditolak. Tenant bisa mengirim bukti baru."))
}
