use laravel::db;
use laravel::errors::Status;
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::lock::lock_tenant;
use crate::actions::unique_text::{Unique, taken};
use crate::models::{AuditLog, Unit, UnitDetails, User, current_tenant_id, within_tenant};

#[derive(Debug, thiserror::Error, Status)]
pub enum UnitError {
    #[error("Nama satuan sudah dipakai satuan lain.")]
    #[status(422)]
    NameTaken,
    #[error("Singkatan satuan sudah dipakai satuan lain.")]
    #[status(422)]
    AbbreviationTaken,
}

fn active_tenant() -> laravel::Result<u64> {
    current_tenant_id().ok_or_else(|| laravel::Error::msg("there is no active tenant"))
}

async fn ensure_free(details: &UnitDetails, except: Option<u64>) -> laravel::Result<()> {
    if taken(Unique::UnitName, &details.name, except).await? {
        return Err(UnitError::NameTaken.into());
    }

    if taken(Unique::UnitAbbreviation, &details.abbreviation, except).await? {
        return Err(UnitError::AbbreviationTaken.into());
    }

    Ok(())
}

/// Adds a unit for the active tenant. Units have no plan limit. The tenant row is locked so that two requests with
/// the same name take turns.
pub async fn create_unit(details: UnitDetails) -> laravel::Result<Unit> {
    let tenant_id = active_tenant()?;

    db::transaction(async |_| {
        lock_tenant(tenant_id).await?;

        within_tenant(async || {
            ensure_free(&details, None).await?;

            create!(Unit {
                tenant_id,
                name: details.name,
                abbreviation: details.abbreviation,
            })
            .await
        })
        .await
    })
    .await
}

pub async fn update_unit(id: u64, details: UnitDetails) -> laravel::Result<Unit> {
    let tenant_id = active_tenant()?;

    db::transaction(async |_| {
        lock_tenant(tenant_id).await?;

        within_tenant(async || {
            let mut unit = Unit::find(id).await?.or_abort(404)?;
            ensure_free(&details, Some(unit.id)).await?;

            update!(unit {
                name: details.name,
                abbreviation: details.abbreviation,
            })
            .await?;

            Ok(unit)
        })
        .await
    })
    .await
}

/// Activates or deactivates a unit. A deactivated unit stays on the products that already use it, but cannot be
/// picked for a product again. Doing what is already done changes nothing and writes no audit entry.
pub async fn set_unit_active(actor: &User, id: u64, active: bool) -> laravel::Result<Unit> {
    let tenant_id = active_tenant()?;

    db::transaction(async |_| {
        lock_tenant(tenant_id).await?;

        within_tenant(async || {
            let mut unit = Unit::find(id).await?.or_abort(404)?;
            if unit.is_active == active {
                return Ok(unit);
            }

            update!(unit { is_active: active }).await?;

            let action = if active { "unit.activated" } else { "unit.deactivated" };
            AuditLog::record(
                actor,
                action,
                "unit",
                unit.id,
                json!({ "name": &unit.name, "abbreviation": &unit.abbreviation }),
            )
            .await?;

            Ok(unit)
        })
        .await
    })
    .await
}
