use laravel::db;
use laravel::errors::Status;
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::lock::lock_tenant;
use crate::actions::plan_limits::{Limited, PlanLimits};
use crate::models::{AuditLog, Outlet, OutletDetails, User, Warehouse, current_tenant_id, within_tenant};

#[derive(Debug, thiserror::Error, Status)]
pub enum OutletError {
    #[error("Kode outlet sudah dipakai outlet lain.")]
    #[status(422)]
    CodeTaken,
    #[error("Gudang default tidak ditemukan atau sudah tidak aktif.")]
    #[status(422)]
    WarehouseUnavailable,
}

fn active_tenant() -> laravel::Result<u64> {
    current_tenant_id().ok_or_else(|| laravel::Error::msg("there is no active tenant"))
}

async fn ensure_code_free(code: &str, except: Option<u64>) -> laravel::Result<()> {
    let taken = Outlet::query()
        .filter(Outlet::code.eq(code))
        .filter(except.map(|id| Outlet::id.ne(id)))
        .exists()
        .await?;

    if taken {
        return Err(OutletError::CodeTaken.into());
    }

    Ok(())
}

/// The default warehouse must be one of this tenant's active warehouses. The tenant lock is held, so a warehouse
/// cannot be deactivated between this check and the write.
async fn ensure_warehouse_usable(warehouse_id: Option<u64>) -> laravel::Result<()> {
    let Some(id) = warehouse_id else {
        return Ok(());
    };

    let usable = Warehouse::query()
        .filter(Warehouse::id.eq(id) & Warehouse::is_active.eq(true))
        .exists()
        .await?;

    if !usable {
        return Err(OutletError::WarehouseUnavailable.into());
    }

    Ok(())
}

/// Adds an outlet for the active tenant. The tenant row is locked first, so two requests at once (a double click)
/// take turns: the second one counts the outlet the first one made, and cannot slip past the plan's limit or
/// reuse its code. The lock is taken outside `within_tenant` because the tenant role may not touch `tenants`.
pub async fn create_outlet(details: OutletDetails) -> laravel::Result<Outlet> {
    let tenant_id = active_tenant()?;

    db::transaction(async |_| {
        lock_tenant(tenant_id).await?;
        let limits = PlanLimits::of(tenant_id).await?;

        within_tenant(async || {
            let active = Outlet::query().filter(Outlet::is_active.eq(true)).count().await?;
            limits.ensure_room(Limited::Outlets, active)?;
            ensure_code_free(&details.code, None).await?;
            ensure_warehouse_usable(details.default_warehouse_id).await?;

            create!(Outlet {
                tenant_id,
                code: details.code,
                name: details.name,
                address: details.address,
                phone: details.phone,
                manager_name: details.manager_name,
                default_warehouse_id: details.default_warehouse_id,
                receipt_footer: details.receipt_footer,
            })
            .await
        })
        .await
    })
    .await
}

pub async fn update_outlet(id: u64, details: OutletDetails) -> laravel::Result<Outlet> {
    let tenant_id = active_tenant()?;

    db::transaction(async |_| {
        lock_tenant(tenant_id).await?;

        within_tenant(async || {
            let mut outlet = Outlet::find(id).await?.or_abort(404)?;
            ensure_code_free(&details.code, Some(outlet.id)).await?;
            ensure_warehouse_usable(details.default_warehouse_id).await?;

            update!(outlet {
                code: details.code,
                name: details.name,
                address: details.address,
                phone: details.phone,
                manager_name: details.manager_name,
                default_warehouse_id: details.default_warehouse_id,
                receipt_footer: details.receipt_footer,
            })
            .await?;

            Ok(outlet)
        })
        .await
    })
    .await
}

/// Activates or deactivates an outlet. Activating counts against the plan's limit like adding one does.
/// Doing what is already done changes nothing and writes no audit entry.
pub async fn set_outlet_active(actor: &User, id: u64, active: bool) -> laravel::Result<Outlet> {
    let tenant_id = active_tenant()?;

    db::transaction(async |_| {
        lock_tenant(tenant_id).await?;
        let limits = if active {
            Some(PlanLimits::of(tenant_id).await?)
        } else {
            None
        };

        within_tenant(async || {
            let mut outlet = Outlet::find(id).await?.or_abort(404)?;
            if outlet.is_active == active {
                return Ok(outlet);
            }

            if let Some(limits) = &limits {
                let count = Outlet::query().filter(Outlet::is_active.eq(true)).count().await?;
                limits.ensure_room(Limited::Outlets, count)?;
            }

            update!(outlet { is_active: active }).await?;

            let action = if active {
                "outlet.activated"
            } else {
                "outlet.deactivated"
            };
            AuditLog::record(
                actor,
                action,
                "outlet",
                outlet.id,
                json!({ "code": &outlet.code, "name": &outlet.name }),
            )
            .await?;

            Ok(outlet)
        })
        .await
    })
    .await
}
