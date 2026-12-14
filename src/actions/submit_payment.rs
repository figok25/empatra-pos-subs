use laravel::db;
use laravel::errors::Status;
use laravel::http::UploadedFile;
use laravel::model::create;
use laravel::storage;
use serde_json::json;

use crate::actions::lock::lock_invoice;
use crate::models::{AuditLog, Invoice, InvoiceStatus, PaymentStatus, PlatformPayment, User};

#[derive(Debug, thiserror::Error, Status)]
pub enum SubmitPaymentError {
    #[error("Invoice ini sudah tidak bisa dibayar.")]
    #[status(409)]
    InvoiceNotPayable,
    #[error("Bukti pembayaran untuk invoice ini sudah dikirim dan sedang menunggu verifikasi.")]
    #[status(409)]
    AlreadySubmitted,
}

/// Records a tenant's proof of transfer for `invoice` and stores the file on the private disk. It does not mark
/// the invoice paid or extend the subscription: only the Super Admin's verification does (blueprint 5.5).
pub async fn submit_payment(
    actor: &User,
    invoice: &Invoice,
    proof: UploadedFile,
    note: Option<String>,
) -> laravel::Result<PlatformPayment> {
    // A quick look first, so a refused request does not store a file. The same checks run again below under the
    // invoice lock, which is the one that counts.
    ensure_payable(invoice).await?;

    let proof_name = proof.client_name().to_string();
    let proof_size = i32::try_from(proof.size()).unwrap_or(i32::MAX);
    let proof_mime = proof.content_type().unwrap_or("application/octet-stream").to_string();
    let proof_path = proof.store(format!("billing-proofs/{}", invoice.tenant_id)).await?;

    let saved = db::transaction(async |_| {
        lock_invoice(invoice.id).await?;
        let invoice = Invoice::find_or_fail(invoice.id).await?;
        ensure_payable(&invoice).await?;

        let payment = create!(PlatformPayment {
            invoice_id: invoice.id,
            tenant_id: invoice.tenant_id,
            submitted_by: actor.id,
            status: PaymentStatus::Submitted,
            note,
            proof_path: &proof_path,
            proof_name,
            proof_mime,
            proof_size,
            submitted_at: laravel::now(),
        })
        .await?;

        AuditLog::record_for_platform(
            actor,
            "payment.submitted",
            "payment",
            payment.id,
            json!({ "tenant_id": invoice.tenant_id, "invoice_id": invoice.id, "invoice_number": invoice.number }),
        )
        .await?;

        Ok(payment)
    })
    .await;

    if saved.is_err() {
        let _ = storage::delete(&proof_path).await;
    }

    saved
}

/// The invoice must still be unpaid, with no proof waiting for review or already accepted.
async fn ensure_payable(invoice: &Invoice) -> laravel::Result<()> {
    if invoice.status != InvoiceStatus::Unpaid {
        return Err(SubmitPaymentError::InvoiceNotPayable.into());
    }

    let open = PlatformPayment::query()
        .filter(PlatformPayment::invoice_id.eq(invoice.id))
        .filter(
            PlatformPayment::status.eq(PaymentStatus::Submitted) | PlatformPayment::status.eq(PaymentStatus::Verified),
        )
        .first()
        .await?;
    if open.is_some() {
        return Err(SubmitPaymentError::AlreadySubmitted.into());
    }

    Ok(())
}
