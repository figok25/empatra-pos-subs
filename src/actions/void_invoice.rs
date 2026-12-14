use laravel::db;
use laravel::errors::Status;
use laravel::model::update;
use serde_json::json;

use crate::actions::lock::lock_invoice;
use crate::models::{AuditLog, Invoice, InvoiceStatus, PaymentStatus, PlatformPayment, Role, User};

#[derive(Debug, thiserror::Error, Status)]
pub enum VoidInvoiceError {
    #[error("Hanya invoice yang belum dibayar yang bisa dibatalkan.")]
    #[status(409)]
    NotUnpaid,
    #[error("Invoice ini punya bukti pembayaran yang sedang menunggu verifikasi, jadi belum bisa dibatalkan.")]
    #[status(409)]
    PaymentWaiting,
}

/// Voids an unpaid invoice for the Super Admin or for the tenant that owns it. A paid invoice never disappears
/// from the books, and one with a proof waiting for review stays until that proof is reviewed. The invoice row
/// is locked while the checks run.
pub async fn void_invoice(actor: &User, invoice: &Invoice) -> laravel::Result<()> {
    db::transaction(async |_| {
        lock_invoice(invoice.id).await?;

        let mut invoice = Invoice::find_or_fail(invoice.id).await?;
        if invoice.status != InvoiceStatus::Unpaid {
            return Err(VoidInvoiceError::NotUnpaid.into());
        }

        let waiting = PlatformPayment::query()
            .filter(PlatformPayment::invoice_id.eq(invoice.id) & PlatformPayment::status.eq(PaymentStatus::Submitted))
            .first()
            .await?;
        if waiting.is_some() {
            return Err(VoidInvoiceError::PaymentWaiting.into());
        }

        update!(invoice {
            status: InvoiceStatus::Voided
        })
        .await?;

        AuditLog::record_for_platform(
            actor,
            "invoice.voided",
            "invoice",
            invoice.id,
            json!({
                "number": invoice.number,
                "tenant_id": invoice.tenant_id,
                "voided_by_tenant": actor.role != Role::SuperAdmin,
            }),
        )
        .await
    })
    .await
}
