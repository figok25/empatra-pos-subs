use laravel::db;
use laravel::errors::Status;
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::lock::lock_tenant;
use crate::actions::numbered_code::{Counter, next_code};
use crate::models::{AuditLog, Supplier, SupplierDetails, User, current_tenant_id, within_tenant};

#[derive(Debug, thiserror::Error, Status)]
pub enum SupplierError {
    #[error("Kode supplier sudah dipakai supplier lain.")]
    #[status(422)]
    CodeTaken,
}

fn active_tenant() -> laravel::Result<u64> {
    current_tenant_id().ok_or_else(|| laravel::Error::msg("there is no active tenant"))
}

async fn ensure_code_free(code: &str, except: Option<u64>) -> laravel::Result<()> {
    let taken = Supplier::query()
        .filter(Supplier::code.eq(code))
        .filter(except.map(|id| Supplier::id.ne(id)))
        .exists()
        .await?;

    if taken {
        return Err(SupplierError::CodeTaken.into());
    }

    Ok(())
}

/// Adds a supplier for the active tenant. Without a code the next `SUP-000001` is handed out. Suppliers have no
/// plan limit. The tenant row is locked, so two requests take turns and never get the same code.
pub async fn create_supplier(details: SupplierDetails) -> laravel::Result<Supplier> {
    let tenant_id = active_tenant()?;

    db::transaction(async |_| {
        lock_tenant(tenant_id).await?;

        within_tenant(async || {
            let code = match &details.code {
                Some(code) => {
                    ensure_code_free(code, None).await?;
                    code.clone()
                }
                None => next_code(Counter::Supplier, tenant_id).await?,
            };

            create!(Supplier {
                tenant_id,
                code,
                name: details.name,
                contact_person: details.contact_person,
                phone: details.phone,
                email: details.email,
                address: details.address,
                notes: details.notes,
            })
            .await
        })
        .await
    })
    .await
}

/// Changes a supplier. A blank code keeps the one it has.
pub async fn update_supplier(id: u64, details: SupplierDetails) -> laravel::Result<Supplier> {
    let tenant_id = active_tenant()?;

    db::transaction(async |_| {
        lock_tenant(tenant_id).await?;

        within_tenant(async || {
            let mut supplier = Supplier::find(id).await?.or_abort(404)?;
            let code = details.code.unwrap_or_else(|| supplier.code.clone());
            ensure_code_free(&code, Some(supplier.id)).await?;

            update!(supplier {
                code,
                name: details.name,
                contact_person: details.contact_person,
                phone: details.phone,
                email: details.email,
                address: details.address,
                notes: details.notes,
            })
            .await?;

            Ok(supplier)
        })
        .await
    })
    .await
}

/// Activates or deactivates a supplier. Doing what is already done changes nothing and writes no audit entry.
pub async fn set_supplier_active(actor: &User, id: u64, active: bool) -> laravel::Result<Supplier> {
    let tenant_id = active_tenant()?;

    db::transaction(async |_| {
        lock_tenant(tenant_id).await?;

        within_tenant(async || {
            let mut supplier = Supplier::find(id).await?.or_abort(404)?;
            if supplier.is_active == active {
                return Ok(supplier);
            }

            update!(supplier { is_active: active }).await?;

            let action = if active {
                "supplier.activated"
            } else {
                "supplier.deactivated"
            };
            AuditLog::record(
                actor,
                action,
                "supplier",
                supplier.id,
                json!({ "code": &supplier.code, "name": &supplier.name }),
            )
            .await?;

            Ok(supplier)
        })
        .await
    })
    .await
}
