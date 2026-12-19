use laravel::db::{self, col};
use laravel::errors::Status;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use serde_json::json;

use crate::actions::lock::lock_tenant;
use crate::models::{AuditLog, Outlet, Stock, User, Warehouse, WarehouseDetails, current_tenant_id, within_tenant};

/// How many outlet names a refusal lists before it says "and others".
const NAMED_OUTLETS: usize = 3;

#[derive(Debug, thiserror::Error, Status)]
pub enum WarehouseError {
    #[error("Kode gudang sudah dipakai gudang lain.")]
    #[status(422)]
    CodeTaken,
    #[error("Gudang ini masih menjadi gudang default outlet {outlets}. Ganti gudang default outlet itu lebih dulu.")]
    #[status(409)]
    DefaultOfOutlets { outlets: String },
    #[error("Gudang ini masih menyimpan stok. Kosongkan stoknya lebih dulu, misalnya lewat penyesuaian stok.")]
    #[status(409)]
    HoldsStock,
}

fn active_tenant() -> laravel::Result<u64> {
    current_tenant_id().ok_or_else(|| laravel::Error::msg("there is no active tenant"))
}

async fn ensure_code_free(code: &str, except: Option<u64>) -> laravel::Result<()> {
    let taken = Warehouse::query()
        .filter(Warehouse::code.eq(code))
        .filter(except.map(|id| Warehouse::id.ne(id)))
        .exists()
        .await?;

    if taken {
        return Err(WarehouseError::CodeTaken.into());
    }

    Ok(())
}

/// Adds a warehouse for the active tenant. Warehouses have no plan limit yet (decision D55). The tenant row is
/// still locked, so two requests with the same code take turns and the second one sees the first.
pub async fn create_warehouse(details: WarehouseDetails) -> laravel::Result<Warehouse> {
    let tenant_id = active_tenant()?;

    db::transaction(async |_| {
        lock_tenant(tenant_id).await?;

        within_tenant(async || {
            ensure_code_free(&details.code, None).await?;

            create!(Warehouse {
                tenant_id,
                code: details.code,
                name: details.name,
                address: details.address,
            })
            .await
        })
        .await
    })
    .await
}

pub async fn update_warehouse(id: u64, details: WarehouseDetails) -> laravel::Result<Warehouse> {
    let tenant_id = active_tenant()?;

    db::transaction(async |_| {
        lock_tenant(tenant_id).await?;

        within_tenant(async || {
            let mut warehouse = Warehouse::find(id).await?.or_abort(404)?;
            ensure_code_free(&details.code, Some(warehouse.id)).await?;

            update!(warehouse {
                code: details.code,
                name: details.name,
                address: details.address,
            })
            .await?;

            Ok(warehouse)
        })
        .await
    })
    .await
}

/// Activates or deactivates a warehouse. One that is still the default of an outlet cannot be deactivated (D56),
/// so an outlet never points at an inactive warehouse. The check and the change happen under the tenant lock, the
/// same lock that guards choosing a default warehouse, so the two cannot cross. Doing what is already done changes
/// nothing and writes no audit entry.
pub async fn set_warehouse_active(actor: &User, id: u64, active: bool) -> laravel::Result<Warehouse> {
    let tenant_id = active_tenant()?;

    db::transaction(async |_| {
        lock_tenant(tenant_id).await?;

        within_tenant(async || {
            let mut warehouse = Warehouse::find(id).await?.or_abort(404)?;
            if warehouse.is_active == active {
                return Ok(warehouse);
            }

            if !active {
                // Stock is posted under a shared lock on the warehouse row (`post_stock_changes`). Taking it
                // exclusively waits for a posting in flight, so its stock is seen below, and a posting that
                // comes after sees the warehouse inactive.
                db::table("warehouses")
                    .filter(col("id").eq(warehouse.id as i64))
                    .lock_for_update()
                    .value::<i64>("id")
                    .await?
                    .or_abort(404)?;

                let holds_stock = Stock::query()
                    .filter(Stock::warehouse_id.eq(warehouse.id) & Stock::quantity.gt(Decimal::from(0)))
                    .exists()
                    .await?;

                if holds_stock {
                    return Err(WarehouseError::HoldsStock.into());
                }

                let dependents = Outlet::query()
                    .filter(Outlet::default_warehouse_id.eq(warehouse.id))
                    .order_by(Outlet::name.asc())
                    .order_by(Outlet::id.asc())
                    .get()
                    .await?;

                if !dependents.is_empty() {
                    let names: Vec<&str> = dependents
                        .iter()
                        .take(NAMED_OUTLETS)
                        .map(|outlet| outlet.name.as_str())
                        .collect();
                    let mut outlets = names.join(", ");
                    if dependents.len() > NAMED_OUTLETS {
                        outlets = format!("{outlets} dan {} outlet lain", dependents.len() - NAMED_OUTLETS);
                    }

                    return Err(WarehouseError::DefaultOfOutlets { outlets }.into());
                }
            }

            update!(warehouse { is_active: active }).await?;

            let action = if active {
                "warehouse.activated"
            } else {
                "warehouse.deactivated"
            };
            AuditLog::record(
                actor,
                action,
                "warehouse",
                warehouse.id,
                json!({ "code": &warehouse.code, "name": &warehouse.name }),
            )
            .await?;

            Ok(warehouse)
        })
        .await
    })
    .await
}
