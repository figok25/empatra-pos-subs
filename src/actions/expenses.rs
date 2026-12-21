use laravel::errors::Status;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::time::civil::Date;
use serde_json::json;

use super::numbered_code::{Document, next_document_number};
use super::payment_methods::PAYMENT_METHODS;
use crate::models::{AuditLog, Expense, ExpenseCategory, Outlet, User, current_tenant_id, within_tenant};

#[derive(Debug, thiserror::Error, Status)]
pub enum ExpenseError {
    #[error("Cara bayar tidak dikenal.")]
    #[status(422)]
    UnknownMethod,
    #[error("Jumlah harus lebih dari nol.")]
    #[status(422)]
    AmountNotPositive,
    #[error("Tanggal pengeluaran tidak boleh di masa depan.")]
    #[status(422)]
    FutureDate,
    #[error("Kategori pengeluaran tidak ditemukan.")]
    #[status(422)]
    UnknownCategory,
    #[error("Kategori pengeluaran ini sudah tidak aktif.")]
    #[status(422)]
    InactiveCategory,
    #[error("Outlet tidak ditemukan.")]
    #[status(422)]
    UnknownOutlet,
    #[error("Outlet ini sudah tidak aktif.")]
    #[status(422)]
    InactiveOutlet,
}

pub struct ExpenseInput {
    /// Empty for a cost of the whole business.
    pub outlet_id: Option<u64>,
    pub category_id: u64,
    pub description: String,
    pub amount: Decimal,
    pub spent_on: Date,
    pub payment_method: String,
}

/// Saves an expense: the document and an audit entry, in one transaction. It is final from now on. The number is
/// taken last, so the counter row stays locked for as short a time as possible; a rolled-back expense gives its
/// number back.
///
/// The date is checked against the calendar in Jakarta, the same clock that gives the year of the number.
pub async fn create_expense(actor: &User, input: ExpenseInput) -> laravel::Result<Expense> {
    if !PAYMENT_METHODS.contains(&input.payment_method.as_str()) {
        return Err(ExpenseError::UnknownMethod.into());
    }
    if input.amount <= Decimal::from(0) {
        return Err(ExpenseError::AmountNotPositive.into());
    }
    if input.spent_on > laravel::now().in_tz("Asia/Jakarta")?.date() {
        return Err(ExpenseError::FutureDate.into());
    }
    let description = input.description.trim().to_string();
    let tenant_id = current_tenant_id().ok_or_else(|| laravel::Error::msg("there is no active tenant"))?;

    within_tenant(async || {
        let category = ExpenseCategory::find(input.category_id)
            .await?
            .ok_or(ExpenseError::UnknownCategory)?;
        if !category.is_active {
            return Err(ExpenseError::InactiveCategory.into());
        }
        if let Some(outlet_id) = input.outlet_id {
            let outlet = Outlet::find(outlet_id).await?.ok_or(ExpenseError::UnknownOutlet)?;
            if !outlet.is_active {
                return Err(ExpenseError::InactiveOutlet.into());
            }
        }

        let number = next_document_number(Document::Expense, tenant_id).await?;
        let expense = create!(Expense {
            tenant_id,
            number,
            outlet_id: input.outlet_id,
            category_id: category.id,
            description: description.clone(),
            amount: input.amount.with_scale(2),
            spent_on: input.spent_on,
            payment_method: input.payment_method.clone(),
            created_by_id: Some(actor.id),
        })
        .await?;

        AuditLog::record(
            actor,
            "expense.created",
            "expense",
            expense.id,
            json!({
                "number": &expense.number,
                "category_id": expense.category_id,
                "outlet_id": expense.outlet_id,
                "amount": expense.amount.to_string(),
                "payment_method": &expense.payment_method,
            }),
        )
        .await?;

        Ok(expense)
    })
    .await
}
