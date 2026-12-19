use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::Tenant;

/// The balance of one product in one warehouse. Tenant table: read it only inside `within_tenant`. Only the ledger
/// writes it (`actions/stock_ledger.rs`); no row means a balance of zero.
#[model]
pub struct Stock {
    pub id: u64,
    pub tenant_id: u64,
    pub warehouse_id: u64,
    pub product_id: u64,
    pub quantity: Decimal,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub tenant: BelongsTo<Tenant>,
}

/// One line of the stock ledger. Rows are only appended.
#[model]
pub struct StockMovement {
    pub id: u64,
    pub tenant_id: u64,
    pub warehouse_id: u64,
    pub product_id: u64,
    pub kind: String,
    pub quantity_change: Decimal,
    pub quantity_after: Decimal,
    pub document_type: Option<String>,
    pub document_id: Option<u64>,
    pub note: Option<String>,
    pub created_by_id: Option<u64>,
    pub created_at: Timestamp,
}

/// A stock adjustment document. Append-only; the change of each product is in `StockAdjustmentItem`.
#[model]
pub struct StockAdjustment {
    pub id: u64,
    pub tenant_id: u64,
    pub number: String,
    pub warehouse_id: u64,
    pub reason: String,
    pub note: Option<String>,
    pub created_by_id: Option<u64>,
    pub created_at: Timestamp,
}

/// One line of a stock adjustment.
#[model]
pub struct StockAdjustmentItem {
    pub id: u64,
    pub tenant_id: u64,
    pub adjustment_id: u64,
    pub product_id: u64,
    pub quantity_change: Decimal,
}
