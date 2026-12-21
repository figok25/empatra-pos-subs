use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::Tenant;

/// Goods bought from a supplier (blueprint 4.3 B). Tenant table: read and write it only inside `within_tenant`.
/// A draft has no `number`; receiving it gives the number, adds the stock, and makes it final.
#[model]
pub struct Purchase {
    pub id: u64,
    pub tenant_id: u64,
    pub number: Option<String>,
    pub supplier_id: u64,
    pub warehouse_id: u64,
    pub purchased_on: Date,
    pub due_on: Option<Date>,
    pub note: Option<String>,
    #[default]
    pub total: Decimal,
    #[default]
    pub status: String,
    pub created_by_id: Option<u64>,
    pub received_by_id: Option<u64>,
    pub received_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub tenant: BelongsTo<Tenant>,
}

/// One line of a purchase.
#[model]
pub struct PurchaseItem {
    pub id: u64,
    pub tenant_id: u64,
    pub purchase_id: u64,
    pub product_id: u64,
    pub quantity: Decimal,
    pub unit_price: Decimal,
    pub line_total: Decimal,
}

/// A payment toward a received purchase (blueprint 4.3 C). Tenant table. Never edited; a wrong one is cancelled.
#[model]
pub struct PurchasePayment {
    pub id: u64,
    pub tenant_id: u64,
    pub purchase_id: u64,
    pub amount: Decimal,
    pub paid_on: Date,
    pub payment_method: String,
    pub note: Option<String>,
    #[default]
    pub status: String,
    pub created_by_id: Option<u64>,
    pub cancelled_by_id: Option<u64>,
    pub cancelled_at: Option<Timestamp>,
    pub cancel_reason: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
