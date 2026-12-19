use laravel::db::{self, col};
use laravel::errors::Status;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;

use crate::models::{Product, Stock, StockMovement, current_tenant_id};

#[derive(Debug, thiserror::Error, Status)]
pub enum StockError {
    #[error("Stok {product} tidak cukup. Tersedia {available}.")]
    #[status(422)]
    Insufficient { product: String, available: Decimal },
    #[error("Perubahan stok tidak boleh nol.")]
    #[status(422)]
    ZeroChange,
    #[error("Jumlah stok maksimal tiga angka di belakang koma.")]
    #[status(422)]
    TooPrecise,
    #[error("Gudang tidak ditemukan atau sudah tidak aktif.")]
    #[status(422)]
    WarehouseUnavailable,
    #[error("Produk tidak ditemukan atau sudah tidak aktif.")]
    #[status(422)]
    ProductUnavailable,
}

/// Why stock moved. Stored as text; the database accepts only these five.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StockKind {
    Opening,
    Adjustment,
    Purchase,
    Sale,
    /// Undoing a document. It may touch an inactive warehouse or product, because the document was made while they
    /// were active.
    Void,
}

impl StockKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Opening => "opening",
            Self::Adjustment => "adjustment",
            Self::Purchase => "purchase",
            Self::Sale => "sale",
            Self::Void => "void",
        }
    }
}

/// One change of one balance. `quantity_change` is signed: negative takes stock out.
pub struct StockChange {
    pub warehouse_id: u64,
    pub product_id: u64,
    pub quantity_change: Decimal,
    pub kind: StockKind,
    pub document_type: Option<String>,
    pub document_id: Option<u64>,
    pub note: Option<String>,
}

/// Posts stock changes: the only way a balance moves. Call it inside `within_tenant`, in the transaction of the
/// document that causes the change, so the balance, the movement and the document stand or fall together.
///
/// Locks are taken in one fixed order everywhere, so two documents with the same items in opposite order cannot
/// deadlock: first the warehouses involved (shared, by id), then the balance rows (by warehouse and product id), and
/// any document number after that. The warehouse lock is what keeps a warehouse from being deactivated while stock
/// is posted to it (`set_warehouse_active` takes it exclusively). A balance that would go below zero fails the
/// whole call with `StockError::Insufficient`; the caller's transaction then rolls back whatever came before.
pub async fn post_stock_changes(
    actor_id: Option<u64>,
    mut changes: Vec<StockChange>,
) -> laravel::Result<Vec<StockMovement>> {
    let tenant_id = current_tenant_id().ok_or_else(|| laravel::Error::msg("there is no active tenant"))?;
    let zero = Decimal::from(0);

    for change in &changes {
        if change.quantity_change == zero {
            return Err(StockError::ZeroChange.into());
        }
        if change.quantity_change.with_scale(3) != change.quantity_change {
            return Err(StockError::TooPrecise.into());
        }
    }

    changes.sort_by_key(|change| (change.warehouse_id, change.product_id));

    let mut warehouse_ids: Vec<u64> = changes.iter().map(|change| change.warehouse_id).collect();
    warehouse_ids.dedup();

    for warehouse_id in warehouse_ids {
        let active = db::table("warehouses")
            .filter(col("id").eq(warehouse_id as i64))
            .shared_lock()
            .value::<bool>("is_active")
            .await?;
        let needs_active = changes
            .iter()
            .any(|change| change.warehouse_id == warehouse_id && change.kind != StockKind::Void);

        match active {
            None => return Err(StockError::WarehouseUnavailable.into()),
            Some(false) if needs_active => return Err(StockError::WarehouseUnavailable.into()),
            Some(_) => {}
        }
    }

    let tenant = tenant_id as i64;
    let mut movements = Vec::with_capacity(changes.len());

    for change in changes {
        let Some(product) = Product::find(change.product_id).await? else {
            return Err(StockError::ProductUnavailable.into());
        };
        if !product.is_active && change.kind != StockKind::Void {
            return Err(StockError::ProductUnavailable.into());
        }

        let (warehouse, product_id) = (change.warehouse_id as i64, change.product_id as i64);

        db::query!(
            "INSERT INTO stocks (tenant_id, warehouse_id, product_id, quantity, created_at, updated_at) \
             VALUES ({tenant}, {warehouse}, {product_id}, 0, now(), now()) \
             ON CONFLICT (tenant_id, warehouse_id, product_id) DO NOTHING"
        )
        .statement()
        .await?;

        let current: Decimal = db::table("stocks")
            .filter(col("tenant_id").eq(tenant))
            .filter(col("warehouse_id").eq(warehouse))
            .filter(col("product_id").eq(product_id))
            .lock_for_update()
            .value("quantity")
            .await?
            .or_abort(404)?;

        let after = &current + &change.quantity_change;
        if after < zero {
            return Err(StockError::Insufficient {
                product: product.name,
                available: current,
            }
            .into());
        }

        let mut stock = Stock::query()
            .filter(Stock::warehouse_id.eq(change.warehouse_id) & Stock::product_id.eq(change.product_id))
            .first()
            .await?
            .or_abort(404)?;
        update!(stock {
            quantity: after.clone()
        })
        .await?;

        movements.push(
            create!(StockMovement {
                tenant_id,
                warehouse_id: change.warehouse_id,
                product_id: change.product_id,
                kind: change.kind.as_str().to_string(),
                quantity_change: change.quantity_change,
                quantity_after: after,
                document_type: change.document_type,
                document_id: change.document_id,
                note: change.note,
                created_by_id: actor_id,
            })
            .await?,
        );
    }

    Ok(movements)
}
