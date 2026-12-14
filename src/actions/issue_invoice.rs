use laravel::db;
use laravel::errors::Status;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use serde_json::json;

use crate::actions::lock::lock_tenant;
use crate::models::{AuditLog, BillingPeriod, Invoice, InvoiceStatus, Plan, PlatformSetting, Role, Tenant, User};

/// Days a tenant has to pay before an invoice is due.
const DUE_DAYS: i32 = 7;

/// A yearly invoice charges this many months of the plan's monthly price.
const YEARLY_MONTHS_CHARGED: i32 = 10;

#[derive(Debug, thiserror::Error, Status)]
pub enum IssueInvoiceError {
    #[error("Isi rekening tujuan transfer di pengaturan platform sebelum membuat invoice.")]
    #[status(422)]
    NoBankAccount,
    #[error("Tenant ini masih punya invoice yang belum dibayar ({number}). Bayar atau batalkan invoice itu dulu.")]
    #[status(409)]
    HasUnpaidInvoice { number: String },
}

/// Issues an unpaid invoice for `tenant` on `plan`. A tenant has at most one unpaid invoice, whoever asks: the
/// tenant row is locked and the check made under the lock, so a double click cannot issue two. Call it inside a
/// transaction: the invoice number is taken from a yearly counter in the same transaction, so a failure anywhere
/// releases the number.
pub async fn issue_invoice(
    actor: &User,
    tenant: &Tenant,
    plan: &Plan,
    period: BillingPeriod,
) -> laravel::Result<Invoice> {
    let bank = PlatformSetting::current()
        .await?
        .ok_or(IssueInvoiceError::NoBankAccount)?;

    lock_tenant(tenant.id).await?;
    let unpaid = Invoice::query()
        .filter(Invoice::tenant_id.eq(tenant.id) & Invoice::status.eq(InvoiceStatus::Unpaid))
        .first()
        .await?;
    if let Some(unpaid) = unpaid {
        return Err(IssueInvoiceError::HasUnpaidInvoice { number: unpaid.number }.into());
    }

    let issued_at = laravel::now();
    let due_at = issued_at.plus(DUE_DAYS.days());
    let number = next_number(i32::from(issued_at.year())).await?;
    let amount = amount_for(plan, period);

    let invoice = create!(Invoice {
        number,
        tenant_id: tenant.id,
        plan_id: plan.id,
        status: InvoiceStatus::Unpaid,
        period,
        plan_name: &plan.name,
        amount,
        monthly_price: &plan.price,
        max_outlets: plan.max_outlets,
        max_users: plan.max_users,
        max_products: plan.max_products,
        has_members: plan.has_members,
        has_export: plan.has_export,
        has_accounting_reports: plan.has_accounting_reports,
        bank_name: &bank.bank_name,
        bank_account_number: &bank.bank_account_number,
        bank_account_holder: &bank.bank_account_holder,
        payment_notes: &bank.payment_notes,
        issued_at,
        due_at,
    })
    .await?;

    AuditLog::record_for_platform(
        actor,
        "invoice.issued",
        "invoice",
        invoice.id,
        json!({
            "number": invoice.number,
            "tenant_id": tenant.id,
            "plan_id": plan.id,
            "period": invoice.period,
            "amount": invoice.amount.with_scale(2),
            "requested_by_tenant": actor.role != Role::SuperAdmin,
        }),
    )
    .await?;

    Ok(invoice)
}

/// What `plan` costs for `period`: a year is billed as `YEARLY_MONTHS_CHARGED` months.
pub fn amount_for(plan: &Plan, period: BillingPeriod) -> Decimal {
    match period {
        BillingPeriod::Monthly => plan.price.clone(),
        BillingPeriod::Yearly => &plan.price * Decimal::from(YEARLY_MONTHS_CHARGED),
    }
}

/// Formats `INV-2026-000123`. The upsert locks the year's counter row until the transaction ends, so two
/// requests never receive the same number.
async fn next_number(year: i32) -> laravel::Result<String> {
    let last = db::query!(
        "insert into invoice_counters (year, last_number) values ({year}, 1)
         on conflict (year) do update set last_number = invoice_counters.last_number + 1
         returning last_number"
    )
    .scalar::<i32>()
    .await?
    .ok_or_else(|| laravel::Error::new(500, std::io::Error::other("the invoice counter returned no row")))?;

    Ok(format!("INV-{year}-{last:06}"))
}
