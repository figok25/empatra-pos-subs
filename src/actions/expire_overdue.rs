use std::collections::HashSet;

use laravel::db;
use laravel::model::update;
use serde_json::json;

use crate::actions::lock::lock_invoice;
use crate::models::{
    AuditLog, Invoice, InvoiceStatus, PaymentStatus, PlatformPayment, Subscription, SubscriptionStatus,
};

/// What one run of `expire_overdue` changed.
#[derive(Debug, PartialEq, Eq)]
pub struct Expired {
    pub invoices: usize,
    pub subscriptions: usize,
}

/// Marks overdue invoices and finished subscriptions as `expired`. It only tidies the status: a tenant's access is
/// worked out from the dates (`TenantAccess`), so nothing depends on this running on time. Running it again changes
/// nothing, which makes it safe to retry.
///
/// An unpaid invoice with a proof waiting for review stays `unpaid`, so a tenant who paid on time is never
/// expired while the Super Admin has not looked at the proof yet.
pub async fn expire_overdue() -> laravel::Result<Expired> {
    db::transaction(async |_| {
        let now = laravel::now().timestamp();

        let overdue = Invoice::query()
            .filter(Invoice::status.eq(InvoiceStatus::Unpaid) & Invoice::due_at.lt(now))
            .get()
            .await?;
        let waiting = invoices_with_a_proof_waiting(&overdue).await?;

        let mut invoices = 0;
        for invoice in overdue.into_iter().filter(|invoice| !waiting.contains(&invoice.id)) {
            // A proof may have arrived, or the invoice been voided, since the list was read.
            lock_invoice(invoice.id).await?;
            let mut invoice = Invoice::find_or_fail(invoice.id).await?;
            if invoice.status != InvoiceStatus::Unpaid
                || !invoices_with_a_proof_waiting(&[invoice.clone()]).await?.is_empty()
            {
                continue;
            }

            update!(invoice {
                status: InvoiceStatus::Expired
            })
            .await?;

            AuditLog::record_by_system(
                "invoice.expired",
                "invoice",
                invoice.id,
                json!({ "tenant_id": invoice.tenant_id, "number": invoice.number }),
            )
            .await?;
            invoices += 1;
        }

        let finished = Subscription::query()
            .filter(
                (Subscription::status.eq(SubscriptionStatus::Trialing)
                    | Subscription::status.eq(SubscriptionStatus::Active))
                    & Subscription::ends_at.lt(now),
            )
            .get()
            .await?;

        let mut subscriptions = 0;
        for mut subscription in finished {
            update!(subscription {
                status: SubscriptionStatus::Expired
            })
            .await?;

            AuditLog::record_by_system(
                "subscription.expired",
                "subscription",
                subscription.id,
                json!({ "tenant_id": subscription.tenant_id, "plan_name": subscription.plan_name }),
            )
            .await?;
            subscriptions += 1;
        }

        Ok(Expired {
            invoices,
            subscriptions,
        })
    })
    .await
}

async fn invoices_with_a_proof_waiting(invoices: &[Invoice]) -> laravel::Result<HashSet<u64>> {
    if invoices.is_empty() {
        return Ok(HashSet::new());
    }

    let ids: Vec<u64> = invoices.iter().map(|invoice| invoice.id).collect();

    Ok(PlatformPayment::query()
        .filter(PlatformPayment::invoice_id.is_in(ids) & PlatformPayment::status.eq(PaymentStatus::Submitted))
        .get()
        .await?
        .into_iter()
        .map(|payment| payment.invoice_id)
        .collect())
}
