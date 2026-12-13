use laravel::db::{self, col};
use laravel::errors::Status;
use laravel::prelude::*;

use crate::actions::issue_invoice;
use crate::models::{BillingPeriod, Invoice, InvoiceStatus, Plan, PlatformSetting, Tenant, User};

#[derive(Debug, thiserror::Error, Status)]
pub enum RequestInvoiceError {
    #[error("Pembayaran belum bisa diproses. Hubungi Empatra.")]
    #[status(422)]
    PaymentUnavailable,
}

/// What a tenant's request led to: a new invoice, or the unpaid one it already had.
pub enum Requested {
    Issued(Invoice),
    Existing(Invoice),
}

/// A tenant asks for an invoice of its own (blueprint 5.5). A tenant has at most one unpaid invoice, so an
/// existing one is returned instead of a second. The tenant row is locked until the transaction ends: two
/// requests at the same moment queue up here, and the second one finds the invoice the first one issued.
pub async fn request_invoice(
    actor: &User,
    tenant: &Tenant,
    plan: &Plan,
    period: BillingPeriod,
) -> laravel::Result<Requested> {
    db::transaction(async |_| {
        db::table("tenants")
            .filter(col("id").eq(tenant.id as i64))
            .lock_for_update()
            .value::<i64>("id")
            .await?
            .or_abort(404)?;

        let unpaid = Invoice::query()
            .filter(Invoice::tenant_id.eq(tenant.id) & Invoice::status.eq(InvoiceStatus::Unpaid))
            .first()
            .await?;
        if let Some(invoice) = unpaid {
            return Ok(Requested::Existing(invoice));
        }

        if PlatformSetting::current().await?.is_none() {
            return Err(RequestInvoiceError::PaymentUnavailable.into());
        }

        Ok(Requested::Issued(issue_invoice(actor, tenant, plan, period).await?))
    })
    .await
}
