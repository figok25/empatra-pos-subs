use std::collections::HashMap;

use laravel::db;
use laravel::errors::Status;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde_json::json;

use super::payment_methods::PAYMENT_METHODS;
use super::purchases::lock_purchase;
use crate::models::{AuditLog, Purchase, PurchasePayment, User, current_tenant_id, within_tenant};

#[derive(Debug, thiserror::Error, Status)]
pub enum PaymentError {
    #[error("Cara bayar tidak dikenal.")]
    #[status(422)]
    UnknownMethod,
    #[error("Jumlah pembayaran harus lebih dari nol.")]
    #[status(422)]
    AmountNotPositive,
    #[error("Tanggal bayar tidak boleh di masa depan.")]
    #[status(422)]
    FutureDate,
    #[error("Tanggal bayar tidak boleh sebelum tanggal pembelian.")]
    #[status(422)]
    BeforePurchase,
    #[error("Pembayaran hanya bisa dicatat untuk pembelian yang sudah diterima.")]
    #[status(422)]
    NotReceived,
    #[error("Jumlah melebihi sisa tagihan.")]
    #[status(422)]
    Overpayment,
    #[error("Alasan pembatalan wajib diisi.")]
    #[status(422)]
    ReasonRequired,
    #[error("Pembayaran ini sudah dibatalkan.")]
    #[status(422)]
    AlreadyCancelled,
}

pub struct PaymentInput {
    pub amount: Decimal,
    pub paid_on: Date,
    pub payment_method: String,
    pub note: Option<String>,
}

/// Whether a received purchase is paid, from what has been paid. Not stored: it follows the active payments.
pub fn payment_status(total: &Decimal, paid: &Decimal) -> &'static str {
    if *paid <= Decimal::from(0) {
        "unpaid"
    } else if paid >= total {
        "paid"
    } else {
        "partially_paid"
    }
}

/// What has been paid toward each of the given purchases (active payments only). A purchase with none is absent.
/// Run inside `within_tenant`.
pub async fn paid_by_purchase(purchase_ids: &[u64]) -> laravel::Result<HashMap<u64, Decimal>> {
    let payments = PurchasePayment::query()
        .filter(PurchasePayment::purchase_id.is_in(purchase_ids.to_vec()))
        .filter(PurchasePayment::status.eq("active"))
        .get()
        .await?;
    let mut paid: HashMap<u64, Decimal> = HashMap::new();
    for payment in payments {
        *paid.entry(payment.purchase_id).or_insert_with(|| Decimal::from(0)) += &payment.amount;
    }

    Ok(paid)
}

/// What the tenant still owes its suppliers: the total of every received purchase minus its active payments.
/// Run inside `within_tenant`.
pub async fn outstanding_total() -> laravel::Result<Decimal> {
    let text = db::query!(
        "SELECT (COALESCE((SELECT SUM(total) FROM purchases WHERE status = 'received'), 0) \
               - COALESCE((SELECT SUM(pp.amount) FROM purchase_payments pp \
                           JOIN purchases p ON p.tenant_id = pp.tenant_id AND p.id = pp.purchase_id \
                           WHERE pp.status = 'active' AND p.status = 'received'), 0))::text"
    )
    .scalar::<String>()
    .await?;

    text.unwrap_or_else(|| "0".to_string())
        .parse::<Decimal>()
        .map_err(|_| laravel::Error::msg("the outstanding total is not a number"))
}

/// Records a payment toward a received purchase. The purchase row is locked first, and what has been paid is added
/// up inside that lock, so two payments at once cannot together go past what is owed.
pub async fn record_purchase_payment(
    actor: &User,
    purchase_id: u64,
    input: PaymentInput,
) -> laravel::Result<PurchasePayment> {
    if !PAYMENT_METHODS.contains(&input.payment_method.as_str()) {
        return Err(PaymentError::UnknownMethod.into());
    }
    if input.amount <= Decimal::from(0) {
        return Err(PaymentError::AmountNotPositive.into());
    }
    if input.paid_on > laravel::now().in_tz("Asia/Jakarta")?.date() {
        return Err(PaymentError::FutureDate.into());
    }
    let note = input
        .note
        .as_ref()
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty());
    let tenant_id = current_tenant_id().ok_or_else(|| laravel::Error::msg("there is no active tenant"))?;

    within_tenant(async || {
        let purchase: Purchase = lock_purchase(purchase_id).await?;
        if purchase.status != "received" {
            return Err(PaymentError::NotReceived.into());
        }
        if input.paid_on < purchase.purchased_on {
            return Err(PaymentError::BeforePurchase.into());
        }
        let paid = paid_by_purchase(&[purchase_id])
            .await?
            .remove(&purchase_id)
            .unwrap_or_else(|| Decimal::from(0));
        if &paid + &input.amount > purchase.total {
            return Err(PaymentError::Overpayment.into());
        }

        let payment = create!(PurchasePayment {
            tenant_id,
            purchase_id,
            amount: input.amount.with_scale(2),
            paid_on: input.paid_on,
            payment_method: input.payment_method.clone(),
            note,
            created_by_id: Some(actor.id),
        })
        .await?;

        AuditLog::record(
            actor,
            "purchase.payment_recorded",
            "purchase",
            purchase_id,
            json!({
                "payment_id": payment.id,
                "amount": payment.amount.to_string(),
                "payment_method": &payment.payment_method,
            }),
        )
        .await?;

        Ok(payment)
    })
    .await
}

/// Cancels one payment, with the reason. A cancelled payment is not counted any more; it stays on record.
pub async fn cancel_purchase_payment(
    actor: &User,
    purchase_id: u64,
    payment_id: u64,
    reason: &str,
) -> laravel::Result<PurchasePayment> {
    let reason = reason.trim().to_string();
    if reason.is_empty() {
        return Err(PaymentError::ReasonRequired.into());
    }

    within_tenant(async || {
        lock_purchase(purchase_id).await?;
        let mut payment = PurchasePayment::find(payment_id)
            .await?
            .filter(|payment| payment.purchase_id == purchase_id)
            .or_abort(404)?;
        if payment.status != "active" {
            return Err(PaymentError::AlreadyCancelled.into());
        }

        update!(payment {
            status: "cancelled".to_string(),
            cancelled_by_id: Some(actor.id),
            cancelled_at: Some(laravel::now().timestamp()),
            cancel_reason: Some(reason.clone()),
        })
        .await?;

        AuditLog::record(
            actor,
            "purchase.payment_cancelled",
            "purchase",
            purchase_id,
            json!({ "payment_id": payment.id, "amount": payment.amount.to_string(), "reason": &reason }),
        )
        .await?;

        Ok(payment)
    })
    .await
}
