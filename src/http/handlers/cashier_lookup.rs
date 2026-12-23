//! What the cashier screen looks up while it is open: products at the outlet being sold from, and members. Both
//! answer in JSON and read only; the sale itself is `POST /kasir/sales`.

use laravel::auth::Authenticated;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use serde_json::json;

use crate::actions::{SaleError, sellable_outlet};
use crate::models::{AreaPolicy, Member, Product, Stock, Unit, User, within_tenant};

const LIMIT: u64 = 20;

#[laravel::query]
pub struct ProductLookup {
    /// Part of a name, SKU or barcode as typed in the search box, or a whole barcode from a scanner.
    q: Option<String>,
    /// The outlet being sold from; its default warehouse is where the stock shown is counted.
    outlet_id: Option<u64>,
}

#[laravel::query]
pub struct MemberLookup {
    /// Part of a member's code, name or phone number.
    q: Option<String>,
}

fn search_text(text: Option<String>) -> Option<String> {
    text.map(|text| text.trim().to_string()).filter(|text| !text.is_empty())
}

/// Active products with a selling price that match the search, up to twenty, with the balance in the outlet's
/// warehouse. `exact` is the id of the product whose barcode is the whole search text, so a scanner followed by Enter
/// can go straight into the cart.
pub async fn products(
    user: Authenticated<User>,
    Query(lookup): Query<ProductLookup>,
) -> laravel::Result<Json<serde_json::Value>> {
    user.authorize(AreaPolicy::cashier_panel, ()).await?;
    let outlet_id = lookup.outlet_id.ok_or(SaleError::OutletUnavailable)?;
    let search = search_text(lookup.q);

    within_tenant(async || {
        let (_, warehouse_id) = sellable_outlet(&user, outlet_id).await?;
        let Some(text) = search.as_deref() else {
            return Ok(Json(json!({ "products": [], "exact": null })));
        };

        let found = Product::query()
            .filter(Product::is_active.eq(true))
            .filter(Product::sell_price.gt(Decimal::from(0)))
            .filter(Product::name.contains(text) | Product::sku.contains(text) | Product::barcode.contains(text))
            .order_by(Product::name.asc())
            .order_by(Product::id.asc())
            .limit(LIMIT)
            .get()
            .await?;
        let exact = found
            .iter()
            .find(|product| {
                product
                    .barcode
                    .as_deref()
                    .is_some_and(|barcode| barcode.eq_ignore_ascii_case(text))
            })
            .map(|product| product.id);

        let ids: Vec<u64> = found.iter().map(|product| product.id).collect();
        let balances = Stock::query()
            .filter(Stock::warehouse_id.eq(warehouse_id))
            .filter(Stock::product_id.is_in(ids))
            .get()
            .await?;
        let unit_ids: Vec<u64> = found.iter().map(|product| product.unit_id).collect();
        let units = Unit::query().filter(Unit::id.is_in(unit_ids)).get().await?;

        let products: Vec<serde_json::Value> = found
            .iter()
            .map(|product| {
                let stock = balances.iter().find(|stock| stock.product_id == product.id);
                let unit = units.iter().find(|unit| unit.id == product.unit_id);

                json!({
                    "id": product.id,
                    "sku": &product.sku,
                    "barcode": &product.barcode,
                    "name": &product.name,
                    "unit": unit.map(|unit| unit.abbreviation.as_str()),
                    "price": product.sell_price.to_string(),
                    "stock": stock.map(|stock| stock.quantity.to_string()).unwrap_or_else(|| "0.000".to_string()),
                })
            })
            .collect();

        Ok(Json(json!({ "products": products, "exact": exact })))
    })
    .await
}

/// Active members whose code, name or phone number matches, up to twenty.
pub async fn members(
    user: Authenticated<User>,
    Query(lookup): Query<MemberLookup>,
) -> laravel::Result<Json<serde_json::Value>> {
    user.authorize(AreaPolicy::cashier_panel, ()).await?;
    let Some(text) = search_text(lookup.q) else {
        return Ok(Json(json!({ "members": [] })));
    };

    within_tenant(async || {
        let found = Member::query()
            .filter(Member::is_active.eq(true))
            .filter(Member::code.contains(text.as_str()) | Member::name.contains(text.as_str()) | Member::phone.contains(text.as_str()))
            .order_by(Member::name.asc())
            .order_by(Member::id.asc())
            .limit(LIMIT)
            .get()
            .await?;

        Ok(Json(json!({
            "members": found
                .iter()
                .map(|member| json!({ "id": member.id, "code": &member.code, "name": &member.name, "phone": &member.phone }))
                .collect::<Vec<_>>(),
        })))
    })
    .await
}
