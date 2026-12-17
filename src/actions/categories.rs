use laravel::db;
use laravel::errors::Status;
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::lock::lock_tenant;
use crate::actions::unique_text::{Unique, taken};
use crate::models::{AuditLog, Category, CategoryDetails, User, current_tenant_id, within_tenant};

#[derive(Debug, thiserror::Error, Status)]
pub enum CategoryError {
    #[error("Nama kategori sudah dipakai kategori lain.")]
    #[status(422)]
    NameTaken,
    #[error("Kode kategori sudah dipakai kategori lain.")]
    #[status(422)]
    CodeTaken,
}

fn active_tenant() -> laravel::Result<u64> {
    current_tenant_id().ok_or_else(|| laravel::Error::msg("there is no active tenant"))
}

async fn ensure_free(details: &CategoryDetails, except: Option<u64>) -> laravel::Result<()> {
    if taken(Unique::CategoryName, &details.name, except).await? {
        return Err(CategoryError::NameTaken.into());
    }

    if let Some(code) = &details.code {
        let used = Category::query()
            .filter(Category::code.eq(code.as_str()))
            .filter(except.map(|id| Category::id.ne(id)))
            .exists()
            .await?;

        if used {
            return Err(CategoryError::CodeTaken.into());
        }
    }

    Ok(())
}

/// Adds a category for the active tenant. Categories have no plan limit. The tenant row is locked so that two
/// requests with the same name take turns.
pub async fn create_category(details: CategoryDetails) -> laravel::Result<Category> {
    let tenant_id = active_tenant()?;

    db::transaction(async |_| {
        lock_tenant(tenant_id).await?;

        within_tenant(async || {
            ensure_free(&details, None).await?;

            create!(Category {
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

pub async fn update_category(id: u64, details: CategoryDetails) -> laravel::Result<Category> {
    let tenant_id = active_tenant()?;

    db::transaction(async |_| {
        lock_tenant(tenant_id).await?;

        within_tenant(async || {
            let mut category = Category::find(id).await?.or_abort(404)?;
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

/// Activates or deactivates a category. A deactivated category stays on the products that already have it, but
/// cannot be picked for a product again. Doing what is already done changes nothing and writes no audit entry.
pub async fn set_category_active(actor: &User, id: u64, active: bool) -> laravel::Result<Category> {
    let tenant_id = active_tenant()?;

    db::transaction(async |_| {
        lock_tenant(tenant_id).await?;

        within_tenant(async || {
            let mut category = Category::find(id).await?.or_abort(404)?;
            if category.is_active == active {
                return Ok(category);
            }

            update!(category { is_active: active }).await?;

            let action = if active {
                "category.activated"
            } else {
                "category.deactivated"
            };
            AuditLog::record(
                actor,
                action,
                "category",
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
