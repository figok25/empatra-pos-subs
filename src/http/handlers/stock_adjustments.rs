//! Stock adjustments for the tenant's admin: a list, a form, and the saved document. A tenant table, so a route
//! parameter is a plain id looked up inside `within_tenant`. Adjustments are final: there is no edit and no delete.

use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::{InvalidInput, ValidatesRequest};
use serde_json::json;

use super::tenant_context::tenant_context;
use crate::actions::{self, AdjustmentInput};
use crate::models::{AreaPolicy, Product, StockAdjustment, StockAdjustmentItem, Unit, User, Warehouse, within_tenant};

const PER_PAGE: u64 = 25;
const MATCHES: u64 = 15;

#[laravel::query]
pub struct LookupQuery {
    /// Part of a product's name, SKU or barcode, typed in the form's search box.
    q: Option<String>,
}

#[laravel::input]
pub struct SaveAdjustment {
    #[validate(required.message(":Attribute wajib diisi."), min_value(1).message(":Attribute tidak valid."), invalid = ":Attribute tidak valid.", label = "gudang")]
    warehouse_id: u64,
    #[validate(required.message(":Attribute wajib diisi."), one_of("opening", "count", "damaged", "lost", "expired", "other").message(":Attribute tidak valid."), label = "alasan")]
    reason: String,
    #[validate(max_length(500).message(":Attribute maksimal :max karakter."), label = "catatan")]
    note: Option<String>,
    #[validate(required.message("Tambahkan minimal satu produk."), min_items(1).message("Tambahkan minimal satu produk."), max_items(100).message("Maksimal :max produk dalam satu penyesuaian."))]
    items: Vec<AdjustmentLine>,
}

#[laravel::input]
pub struct AdjustmentLine {
    #[validate(required.message(":Attribute wajib diisi."), min_value(1).message(":Attribute tidak valid."), invalid = ":Attribute tidak valid.", label = "produk")]
    product_id: u64,
    #[validate(required.message(":Attribute wajib diisi."), decimal(0, 3).message(":Attribute maksimal 3 angka di belakang koma."), min_value(-1000000).message(":Attribute minimal :min."), max_value(1000000).message(":Attribute maksimal :max."), invalid = ":Attribute tidak valid.", label = "jumlah")]
    quantity_change: Decimal,
}

impl ValidatesRequest for SaveAdjustment {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(AreaPolicy::admin_panel, ()).await
    }
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;

    let (adjustments, warehouses, counts) = within_tenant(async || {
        let adjustments = StockAdjustment::query()
            .order_by(StockAdjustment::id.desc())
            .paginate(PER_PAGE)
            .await?;
        let ids: Vec<u64> = adjustments.items().iter().map(|adjustment| adjustment.id).collect();
        let warehouses = Warehouse::query().get().await?;
        let items = StockAdjustmentItem::query()
            .filter(StockAdjustmentItem::adjustment_id.is_in(ids))
            .get()
            .await?;
        let mut counts: HashMap<u64, u64> = HashMap::new();
        for item in &items {
            *counts.entry(item.adjustment_id).or_default() += 1;
        }

        Ok((adjustments, warehouses, counts))
    })
    .await?;

    let creators = names_of(
        adjustments
            .items()
            .iter()
            .filter_map(|adjustment| adjustment.created_by_id),
    )
    .await?;

    Ok(inertia::render(
        "admin/stock-adjustments/Index",
        props! {
            "name" => &user.name,
            "tenant" => &tenant.name,
            "access" => access,
            "adjustments" => adjustments,
            "warehouses" => warehouses.iter().map(|warehouse| json!({ "id": warehouse.id, "name": &warehouse.name })).collect::<Vec<_>>(),
            "item_counts" => counts,
            "creators" => creators,
        },
    ))
}

pub async fn create(user: Authenticated<User>, Query(lookup): Query<LookupQuery>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;
    let search = lookup
        .q
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty());

    let (warehouses, matches, units) = within_tenant(async || {
        let warehouses = Warehouse::query()
            .filter(Warehouse::is_active.eq(true))
            .order_by(Warehouse::name.asc())
            .get()
            .await?;
        let matches = match search.as_deref() {
            Some(text) => {
                Product::query()
                    .filter(Product::is_active.eq(true))
                    .filter(
                        Product::name.contains(text) | Product::sku.contains(text) | Product::barcode.contains(text),
                    )
                    .order_by(Product::name.asc())
                    .limit(MATCHES)
                    .get()
                    .await?
            }
            None => Vec::new(),
        };
        let unit_ids: Vec<u64> = matches.iter().map(|product| product.unit_id).collect();
        let units = Unit::query().filter(Unit::id.is_in(unit_ids)).get().await?;

        Ok((warehouses, matches, units))
    })
    .await?;

    Ok(inertia::render(
        "admin/stock-adjustments/Create",
        props! {
            "name" => &user.name,
            "tenant" => &tenant.name,
            "access" => access,
            "warehouses" => warehouses.iter().map(|warehouse| json!({ "id": warehouse.id, "name": &warehouse.name })).collect::<Vec<_>>(),
            "matches" => matches
                .iter()
                .map(|product| {
                    let unit = units.iter().find(|unit| unit.id == product.unit_id);

                    json!({
                        "id": product.id,
                        "sku": &product.sku,
                        "name": &product.name,
                        "unit": unit.map(|unit| unit.abbreviation.as_str()),
                    })
                })
                .collect::<Vec<_>>(),
        },
    ))
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<SaveAdjustment>) -> laravel::Result<Redirect> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let mut errors = InvalidInput::new();
    let zero = Decimal::from(0);

    for (index, line) in form.items.iter().enumerate() {
        if line.quantity_change == zero {
            errors.add(format!("items.{index}.quantity_change"), "Jumlah tidak boleh nol.");
        }
    }
    if form.reason == "other" && form.note.as_deref().map(str::trim).unwrap_or_default().is_empty() {
        errors.add("note", "Catatan wajib diisi bila alasannya Lainnya.");
    }
    if !errors.is_empty() {
        return Err(errors.into());
    }

    let adjustment = actions::create_stock_adjustment(
        &user,
        AdjustmentInput {
            warehouse_id: form.warehouse_id,
            reason: form.reason,
            note: form.note,
            items: form
                .items
                .into_iter()
                .map(|line| (line.product_id, line.quantity_change))
                .collect(),
        },
    )
    .await?;

    Ok(
        Redirect::to(format!("/admin/stock-adjustments/{}", adjustment.id)).with(
            "status",
            format!("Penyesuaian {} tersimpan dan stok sudah berubah.", adjustment.number),
        ),
    )
}

pub async fn show(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;

    let (adjustment, items, products, units, warehouse) = within_tenant(async || {
        let adjustment = StockAdjustment::find(id).await?.or_abort(404)?;
        let items = StockAdjustmentItem::query()
            .filter(StockAdjustmentItem::adjustment_id.eq(adjustment.id))
            .order_by(StockAdjustmentItem::id.asc())
            .get()
            .await?;
        let product_ids: Vec<u64> = items.iter().map(|item| item.product_id).collect();
        let products = Product::query().filter(Product::id.is_in(product_ids)).get().await?;
        let unit_ids: Vec<u64> = products.iter().map(|product| product.unit_id).collect();
        let units = Unit::query().filter(Unit::id.is_in(unit_ids)).get().await?;
        let warehouse = Warehouse::find(adjustment.warehouse_id).await?;

        Ok((adjustment, items, products, units, warehouse))
    })
    .await?;

    let creators = names_of(adjustment.created_by_id).await?;

    Ok(inertia::render(
        "admin/stock-adjustments/Show",
        props! {
            "name" => &user.name,
            "tenant" => &tenant.name,
            "access" => access,
            "adjustment" => &adjustment,
            "warehouse" => warehouse.map(|warehouse| json!({ "id": warehouse.id, "name": warehouse.name })),
            "creator" => adjustment.created_by_id.and_then(|id| creators.get(&id).cloned()),
            "items" => items
                .iter()
                .map(|item| {
                    let product = products.iter().find(|product| product.id == item.product_id);
                    let unit = product.and_then(|product| units.iter().find(|unit| unit.id == product.unit_id));

                    json!({
                        "id": item.id,
                        "sku": product.map(|product| product.sku.as_str()),
                        "name": product.map(|product| product.name.as_str()),
                        "unit": unit.map(|unit| unit.abbreviation.as_str()),
                        "quantity_change": &item.quantity_change,
                    })
                })
                .collect::<Vec<_>>(),
        },
    ))
}

/// The names of the users with these ids. Users are not a tenant table the tenant role may read, so this runs outside
/// `within_tenant`, and only the ids a document of this tenant names are asked for.
async fn names_of(ids: impl IntoIterator<Item = u64>) -> laravel::Result<HashMap<u64, String>> {
    let ids: Vec<u64> = ids.into_iter().collect();
    if ids.is_empty() {
        return Ok(HashMap::new());
    }

    Ok(User::query()
        .filter(User::id.is_in(ids))
        .get()
        .await?
        .into_iter()
        .map(|user| (user.id, user.name))
        .collect())
}
