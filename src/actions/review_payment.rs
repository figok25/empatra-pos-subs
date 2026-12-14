use laravel::db;
use laravel::errors::Status;
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::lock::lock_invoice;
use crate::models::{
    AuditLog, Invoice, InvoiceStatus, PaymentStatus, PlatformPayment, Subscription, SubscriptionStatus, User,
};

#[derive(Debug, thiserror::Error, Status)]
pub enum ReviewPaymentError {
    #[error("Pembayaran ini sudah diperiksa atau tidak lagi menunggu verifikasi.")]
    #[status(409)]
    NotWaiting,
    #[error("Invoice ini sudah tidak bisa dibayar, jadi pembayarannya tidak bisa disetujui.")]
    #[status(409)]
    InvoiceNotPayable,
}

/// Accepts a payment: marks the invoice paid and gives the tenant a new `active` subscription built from the
/// invoice, all in one transaction.
///
/// The new period begins now. A subscription that is still running is closed now and its remaining time is
/// added to the new one, so paying early loses no days. A trial ends now and its remaining days are not carried.
pub async fn approve_payment(actor: &User, payment_id: u64) -> laravel::Result<Subscription> {
    db::transaction(async |_| {
        let mut payment = lock_payment_invoice(payment_id).await?;
        if payment.status != PaymentStatus::Submitted {
            return Err(ReviewPaymentError::NotWaiting.into());
        }

        let mut invoice = Invoice::find_or_fail(payment.invoice_id).await?;
        if invoice.status != InvoiceStatus::Unpaid {
            return Err(ReviewPaymentError::InvoiceNotPayable.into());
        }

        let now = laravel::now();
        let mut counted_from = now.timestamp();
        let mut closed_subscription_id = None;

        let open = Subscription::query()
            .filter(Subscription::tenant_id.eq(invoice.tenant_id))
            .filter(
                Subscription::status.eq(SubscriptionStatus::Trialing)
                    | Subscription::status.eq(SubscriptionStatus::Active),
            )
            .first()
            .await?;

        if let Some(mut current) = open {
            closed_subscription_id = Some(current.id);

            if current.ends_at.is_future() {
                if current.status == SubscriptionStatus::Active {
                    counted_from = current.ends_at;
                }

                update!(current {
                    status: SubscriptionStatus::Expired,
                    ends_at: now.clone()
                })
                .await?;
            } else {
                update!(current {
                    status: SubscriptionStatus::Expired
                })
                .await?;
            }
        }

        let ends_at = counted_from.plus(invoice.period.months().months());

        let subscription = create!(Subscription {
            tenant_id: invoice.tenant_id,
            plan_id: invoice.plan_id,
            status: SubscriptionStatus::Active,
            plan_name: &invoice.plan_name,
            price: &invoice.monthly_price,
            max_outlets: invoice.max_outlets,
            max_users: invoice.max_users,
            max_products: invoice.max_products,
            has_members: invoice.has_members,
            has_export: invoice.has_export,
            has_accounting_reports: invoice.has_accounting_reports,
            starts_at: now.clone(),
            ends_at,
        })
        .await?;

        update!(payment {
            status: PaymentStatus::Verified,
            reviewed_by: actor.id,
            reviewed_at: now
        })
        .await?;
        update!(invoice {
            status: InvoiceStatus::Paid
        })
        .await?;

        AuditLog::record(
            actor,
            "payment.verified",
            "payment",
            payment.id,
            json!({
                "tenant_id": invoice.tenant_id,
                "invoice_id": invoice.id,
                "invoice_number": invoice.number,
                "subscription_id": subscription.id,
                "closed_subscription_id": closed_subscription_id,
                "ends_at": subscription.ends_at,
            }),
        )
        .await?;

        Ok(subscription)
    })
    .await
}

/// Refuses a payment with a reason the tenant will see. The invoice stays unpaid, so the tenant can upload a new
/// proof.
pub async fn reject_payment(actor: &User, payment_id: u64, reason: String) -> laravel::Result<()> {
    db::transaction(async |_| {
        let mut payment = lock_payment_invoice(payment_id).await?;
        if payment.status != PaymentStatus::Submitted {
            return Err(ReviewPaymentError::NotWaiting.into());
        }

        update!(payment {
            status: PaymentStatus::Rejected,
            rejection_reason: &reason,
            reviewed_by: actor.id,
            reviewed_at: laravel::now(),
        })
        .await?;

        AuditLog::record(
            actor,
            "payment.rejected",
            "payment",
            payment.id,
            json!({ "tenant_id": payment.tenant_id, "invoice_id": payment.invoice_id, "reason": reason }),
        )
        .await
    })
    .await
}

/// Locks the invoice a payment belongs to, then reads the payment again. Approving and rejecting the same payment
/// at once (two tabs, two admins) therefore take turns, and the second one sees the first one's result.
async fn lock_payment_invoice(payment_id: u64) -> laravel::Result<PlatformPayment> {
    let invoice_id = PlatformPayment::find_or_fail(payment_id).await?.invoice_id;
    lock_invoice(invoice_id).await?;

    PlatformPayment::find_or_fail(payment_id).await
}
