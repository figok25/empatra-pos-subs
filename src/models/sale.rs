use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

/// A completed sale (blueprint 4.3 D). Tenant table: read and write it only inside `within_tenant`. Complete from
/// the moment it is saved; only `status` changes, once, when it is voided.
#[model]
pub struct Sale {
    pub id: u64,
    pub tenant_id: u64,
    pub number: String,
    pub idempotency_key: String,
    pub outlet_id: u64,
    pub warehouse_id: u64,
    pub member_id: Option<u64>,
    pub total: Decimal,
    #[default]
    pub status: String,
    pub created_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// One line of a sale, with the product's SKU, name and unit as they were at the time.
#[model]
pub struct SaleItem {
    pub id: u64,
    pub tenant_id: u64,
    pub sale_id: u64,
    pub product_id: u64,
    pub sku: String,
    pub name: String,
    pub unit: String,
    pub quantity: Decimal,
    pub unit_price: Decimal,
    pub line_total: Decimal,
}

/// How a sale was paid.
#[model]
pub struct SalePayment {
    pub id: u64,
    pub tenant_id: u64,
    pub sale_id: u64,
    pub payment_method: String,
    pub amount: Decimal,
    pub tendered: Option<Decimal>,
    pub change_given: Option<Decimal>,
}
