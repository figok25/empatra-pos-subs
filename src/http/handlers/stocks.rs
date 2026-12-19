//! The stock balances of the tenant's admin, read only: stock moves through the ledger (`actions/stock_ledger.rs`),
//! from documents. A pair with no row has no stock, so it is not listed.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use super::tenant_context::tenant_context;
use crate::models::{AreaPolicy, Product, Stock, Unit, User, Warehouse, within_tenant};

const PER_PAGE: u64 = 25;

/// A search text can match many products; the list narrows to the first of them, which is plenty for a person who
/// types more letters when there are too many.
const MATCHED_PRODUCTS: u64 = 500;

#[laravel::query]
pub struct StockFilters {
    /// Matches part of a product's name, SKU or barcode.
    q: Option<String>,
    /// A warehouse id; anything else shows all warehouses.
    warehouse: Option<u64>,
}

pub async fn index(user: Authenticated<User>, Query(filters): Query<StockFilters>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;
    let search = filters.q.clone().filter(|text| !text.trim().is_empty());

    let (stocks, products, units, warehouses) = within_tenant(async || {
        let matched: Option<Vec<u64>> = match search.as_deref() {
            Some(text) => Some(
                Product::query()
                    .filter(
                        Product::name.contains(text) | Product::sku.contains(text) | Product::barcode.contains(text),
                    )
                    .limit(MATCHED_PRODUCTS)
                    .get()
                    .await?
                    .iter()
                    .map(|product| product.id)
                    .collect(),
            ),
            None => None,
        };

        let stocks = Stock::query()
            .filter(matched.map(|ids| Stock::product_id.is_in(ids)))
            .filter(filters.warehouse.map(|id| Stock::warehouse_id.eq(id)))
            .order_by(Stock::updated_at.desc())
            .order_by(Stock::id.desc())
            .paginate(PER_PAGE)
            .await?;

        let product_ids: Vec<u64> = stocks.items().iter().map(|stock| stock.product_id).collect();
        let products = Product::query().filter(Product::id.is_in(product_ids)).get().await?;
        let unit_ids: Vec<u64> = products.iter().map(|product| product.unit_id).collect();
        let units = Unit::query().filter(Unit::id.is_in(unit_ids)).get().await?;
        let warehouses = Warehouse::query()
            .order_by(Warehouse::name.asc())
            .order_by(Warehouse::id.asc())
            .get()
            .await?;

        Ok((stocks, products, units, warehouses))
    })
    .await?;

    Ok(inertia::render(
        "admin/stocks/Index",
        props! {
            "name" => &user.name,
            "tenant" => &tenant.name,
            "access" => access,
            "stocks" => stocks,
            "products" => products
                .iter()
                .map(|product| json!({
                    "id": product.id,
                    "sku": &product.sku,
                    "name": &product.name,
                    "unit_id": product.unit_id,
                    "min_stock": &product.min_stock,
                }))
                .collect::<Vec<_>>(),
            "units" => units
                .iter()
                .map(|unit| json!({ "id": unit.id, "abbreviation": &unit.abbreviation }))
                .collect::<Vec<_>>(),
            "warehouses" => warehouses
                .iter()
                .map(|warehouse| json!({ "id": warehouse.id, "code": &warehouse.code, "name": &warehouse.name }))
                .collect::<Vec<_>>(),
            "filters" => json!({ "q": search, "warehouse": filters.warehouse }),
        },
    ))
}
