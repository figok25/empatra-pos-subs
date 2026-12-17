use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::Tenant;

/// Something the tenant sells (blueprint 4.2 C). Tenant table: read and write it only inside `within_tenant`.
/// A product is deactivated, never deleted. It holds no stock: that is the ledger's (Phase 4).
#[model]
pub struct Product {
    pub id: u64,
    pub tenant_id: u64,
    pub sku: String,
    pub barcode: Option<String>,
    pub name: String,
    pub description: Option<String>,
    pub category_id: Option<u64>,
    pub unit_id: u64,
    pub buy_price: Decimal,
    pub sell_price: Decimal,
    pub min_stock: Decimal,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub tenant: BelongsTo<Tenant>,
}

/// What the admin fills in for a product.
pub struct ProductDetails {
    pub sku: String,
    pub barcode: Option<String>,
    pub name: String,
    pub description: Option<String>,
    pub category_id: Option<u64>,
    pub unit_id: u64,
    pub buy_price: Decimal,
    pub sell_price: Decimal,
    pub min_stock: Decimal,
}

#[factory(Product)]
pub struct ProductFactory;

impl ProductFactory {
    /// A product needs a unit of its own tenant, which a factory cannot know, so `unit_id` starts as 0 and must be
    /// set (`.unit_id(unit.id)`): left alone, the database refuses the row.
    fn definition(fake: &mut Faker) -> impl IntoCreate<Product> {
        create!(Product {
            tenant: Tenant::factory(),
            sku: fake.unique().slug().to_uppercase(),
            unit_id: 0,
            name: fake.company(),
            buy_price: Decimal::from(8000),
            sell_price: Decimal::from(10000),
            min_stock: Decimal::from(0),
            is_active: true,
        })
    }

    pub fn inactive(self) -> Self {
        self.state(|product, _| product.is_active(false))
    }
}

/// One line of a product's price trail. Rows are only appended; the old prices of the first row are empty.
#[model]
pub struct ProductPriceChange {
    pub id: u64,
    pub tenant_id: u64,
    pub product_id: u64,
    pub changed_by_id: Option<u64>,
    pub old_buy_price: Option<Decimal>,
    pub new_buy_price: Decimal,
    pub old_sell_price: Option<Decimal>,
    pub new_sell_price: Decimal,
    pub created_at: Timestamp,
}
