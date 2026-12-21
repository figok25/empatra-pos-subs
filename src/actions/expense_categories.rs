use laravel::db;
use laravel::errors::Status;
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::lock::lock_tenant;
use crate::actions::unique_text::{Unique, taken};
use crate::models::{AuditLog, ExpenseCategory, ExpenseCategoryDetails, User, current_tenant_id, within_tenant};

#[derive(Debug, thiserror::Error, Status)]
pub enum ExpenseCategoryError {
    #[error("Nama kategori pengeluaran sudah dipakai kategori lain.")]
    #[status(422)]
    NameTaken,
    #[error("Kode kategori pengeluaran sudah dipakai kategori lain.")]
    #[status(422)]
    CodeTaken,
}

fn active_tenant() -> laravel::Result<u64> {
    current_tenant_id().ok_or_else(|| laravel::Error::msg("there is no active tenant"))
}

async fn ensure_free(details: &ExpenseCategoryDetails, except: Option<u64>) -> laravel::Result<()> {
    if taken(Unique::ExpenseCategoryName, &details.name, except).await? {
        return Err(ExpenseCategoryError::NameTaken.into());
    }

    if let Some(code) = &details.code {
        let used = ExpenseCategory::query()
            .filter(ExpenseCategory::code.eq(code.as_str()))
            .filter(except.map(|id| ExpenseCategory::id.ne(id)))
            .exists()
            .await?;

        if used {
            return Err(ExpenseCategoryError::CodeTaken.into());
        }
    }

    Ok(())
}

/// Adds an expense category for the active tenant. Categories have no plan limit. The tenant row is locked so that two
/// requests with the same name take turns.
pub async fn create_expense_category(details: ExpenseCategoryDetails) -> laravel::Result<ExpenseCategory> {
    let tenant_id = active_tenant()?;

    db::transaction(async |_| {
        lock_tenant(tenant_id).await?;

        within_tenant(async || {
            ensure_free(&details, None).await?;

            create!(ExpenseCategory {
                tenant_id,
                name: details.name,
                code: details.code,
            })
            .await
        })
        .await
    })
    .await
}

pub async fn update_expense_category(id: u64, details: ExpenseCategoryDetails) -> laravel::Result<ExpenseCategory> {
    let tenant_id = active_tenant()?;

    db::transaction(async |_| {
        lock_tenant(tenant_id).await?;

        within_tenant(async || {
            let mut category = ExpenseCategory::find(id).await?.or_abort(404)?;
            ensure_free(&details, Some(category.id)).await?;

            update!(category {
                name: details.name,
                code: details.code,
            })
            .await?;

            Ok(category)
        })
        .await
    })
    .await
}

/// Activates or deactivates a category. A deactivated category stays on the expenses that already have it, but
/// cannot be picked for a new expense. Doing what is already done changes nothing and writes no audit entry.
pub async fn set_expense_category_active(actor: &User, id: u64, active: bool) -> laravel::Result<ExpenseCategory> {
    let tenant_id = active_tenant()?;

    db::transaction(async |_| {
        lock_tenant(tenant_id).await?;

        within_tenant(async || {
            let mut category = ExpenseCategory::find(id).await?.or_abort(404)?;
            if category.is_active == active {
                return Ok(category);
            }

            update!(category { is_active: active }).await?;

            let action = if active {
                "expense_category.activated"
            } else {
                "expense_category.deactivated"
            };
            AuditLog::record(
                actor,
                action,
                "expense_category",
                category.id,
                json!({ "name": &category.name }),
            )
            .await?;

            Ok(category)
        })
        .await
    })
    .await
}
