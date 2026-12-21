//! Purchases for the tenant's admin: a list, a form for drafts, and the document. A tenant table, so a route
//! parameter is a plain id looked up inside `within_tenant`. A draft may be edited and deleted; receiving it adds
//! the stock and makes it final, after which there is no edit and no delete (a correction is a void, patch 4.7).

use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::ValidatesRequest;
use serde_json::json;

use super::tenant_context::tenant_context;
use crate::actions::{
    self, PurchaseError, PurchaseInput, PurchaseLine, outstanding_total, paid_by_purchase, payment_status,
};
use crate::models::{
    AreaPolicy, Product, Purchase, PurchaseItem, PurchasePayment, Supplier, Unit, User, Warehouse, within_tenant,
};

const PER_PAGE: u64 = 25;
const MATCHES: u64 = 15;

#[laravel::query]
pub struct LookupQuery {
    /// Part of a product's name, SKU or barcode, typed in the form's search box.
    q: Option<String>,
}

#[laravel::input]
pub struct SavePurchase {
    #[validate(required.message(":Attribute wajib diisi."), min_value(1).message(":Attribute tidak valid."), invalid = ":Attribute tidak valid.", label = "supplier")]
    supplier_id: u64,
    #[validate(required.message(":Attribute wajib diisi."), min_value(1).message(":Attribute tidak valid."), invalid = ":Attribute tidak valid.", label = "gudang")]
    warehouse_id: u64,
    #[validate(required.message(":Attribute wajib diisi."), invalid = "Format :attribute tidak valid.", label = "tanggal pembelian")]
    purchased_on: Date,
    #[validate(invalid = "Format :attribute tidak valid.", label = "jatuh tempo")]
    due_on: Option<Date>,
    #[validate(max_length(500).message(":Attribute maksimal :max karakter."), label = "catatan")]
    note: Option<String>,
    #[validate(required.message("Tambahkan minimal satu produk."), min_items(1).message("Tambahkan minimal satu produk."), max_items(100).message("Maksimal :max produk dalam satu pembelian."))]
    items: Vec<PurchaseLineForm>,
}

#[laravel::input]
pub struct PurchaseLineForm {
    #[validate(required.message(":Attribute wajib diisi."), min_value(1).message(":Attribute tidak valid."), invalid = ":Attribute tidak valid.", label = "produk")]
    product_id: u64,
    #[validate(required.message(":Attribute wajib diisi."), decimal(0, 3).message(":Attribute maksimal 3 angka di belakang koma."), min_value(0.001).message(":Attribute harus lebih dari nol."), max_value(1000000).message(":Attribute maksimal :max."), invalid = ":Attribute tidak valid.", label = "jumlah")]
    quantity: Decimal,
    #[validate(required.message(":Attribute wajib diisi."), decimal(0, 2).message(":Attribute maksimal 2 angka di belakang koma."), min_value(0.01).message(":Attribute harus lebih dari nol."), max_value(1000000000).message(":Attribute maksimal :max."), invalid = ":Attribute tidak valid.", label = "harga beli")]
    unit_price: Decimal,
}

impl ValidatesRequest for SavePurchase {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(AreaPolicy::admin_panel, ()).await
    }
}

impl From<SavePurchase> for PurchaseInput {
    fn from(form: SavePurchase) -> Self {
        Self {
            supplier_id: form.supplier_id,
            warehouse_id: form.warehouse_id,
            purchased_on: form.purchased_on,
            due_on: form.due_on,
            note: form.note,
            lines: form
                .items
                .into_iter()
                .map(|line| PurchaseLine {
                    product_id: line.product_id,
                    quantity: line.quantity,
                    unit_price: line.unit_price,
                })
                .collect(),
        }
    }
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;

    let today = laravel::now().in_tz("Asia/Jakarta")?.date();
    let (purchases, suppliers, warehouses, payments, outstanding) = within_tenant(async || {
        let purchases = Purchase::query()
            .order_by(Purchase::purchased_on.desc())
            .order_by(Purchase::id.desc())
            .paginate(PER_PAGE)
            .await?;
        let suppliers = Supplier::query().get().await?;
        let warehouses = Warehouse::query().get().await?;
        let ids: Vec<u64> = purchases.items().iter().map(|purchase| purchase.id).collect();
        let paid = paid_by_purchase(&ids).await?;
        let payments: HashMap<u64, serde_json::Value> = purchases
            .items()
            .iter()
            .filter_map(|purchase| {
                let amount = paid.get(&purchase.id).cloned().unwrap_or_else(|| Decimal::from(0));

                payment_summary(purchase, &amount, today).map(|summary| (purchase.id, summary))
            })
            .collect();
        let outstanding = outstanding_total().await?;

        Ok((purchases, suppliers, warehouses, payments, outstanding))
    })
    .await?;

    Ok(inertia::render(
        "admin/purchases/Index",
        props! {
            "name" => &user.name,
            "tenant" => &tenant.name,
            "access" => access,
            "purchases" => purchases,
            "suppliers" => suppliers.iter().map(|supplier| (supplier.id, supplier.name.clone())).collect::<HashMap<_, _>>(),
            "warehouses" => warehouses.iter().map(|warehouse| (warehouse.id, warehouse.name.clone())).collect::<HashMap<_, _>>(),
            "payments" => payments,
            "outstanding" => outstanding.to_string(),
        },
    ))
}

pub async fn create(user: Authenticated<User>, Query(lookup): Query<LookupQuery>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;
    let (suppliers, warehouses, matches) = form_options(lookup.q).await?;

    Ok(inertia::render(
        "admin/purchases/Create",
        props! {
            "name" => &user.name,
            "tenant" => &tenant.name,
            "access" => access,
            "suppliers" => suppliers,
            "warehouses" => warehouses,
            "matches" => matches,
        },
    ))
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<SavePurchase>) -> laravel::Result<Redirect> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let purchase = actions::create_purchase_draft(&user, form.into()).await?;

    Ok(Redirect::to(format!("/admin/purchases/{}", purchase.id)).with(
        "status",
        "Draf pembelian tersimpan. Stok baru bertambah setelah barang diterima.",
    ))
}

pub async fn edit(
    user: Authenticated<User>,
    Params(id): Params<u64>,
    Query(lookup): Query<LookupQuery>,
) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;
    let (purchase, lines) = within_tenant(async || {
        let purchase = Purchase::find(id).await?.or_abort(404)?;
        if purchase.status != "draft" {
            return Err(PurchaseError::NotDraft.into());
        }
        let lines = lines_of(&purchase).await?;

        Ok((purchase, lines))
    })
    .await?;
    let (suppliers, warehouses, matches) = form_options(lookup.q).await?;

    Ok(inertia::render(
        "admin/purchases/Edit",
        props! {
            "name" => &user.name,
            "tenant" => &tenant.name,
            "access" => access,
            "purchase" => &purchase,
            "lines" => lines,
            "suppliers" => suppliers,
            "warehouses" => warehouses,
            "matches" => matches,
        },
    ))
}

pub async fn update(
    user: Authenticated<User>,
    Params(id): Params<u64>,
    Valid(form): Valid<SavePurchase>,
) -> laravel::Result<Redirect> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    actions::update_purchase_draft(&user, id, form.into()).await?;

    Ok(Redirect::to(format!("/admin/purchases/{id}")).with("status", "Draf pembelian diperbarui."))
}

pub async fn destroy(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Redirect> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    actions::delete_purchase_draft(&user, id).await?;

    Ok(Redirect::to("/admin/purchases").with("status", "Draf pembelian dihapus."))
}

pub async fn receive(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Redirect> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let purchase = actions::receive_purchase(&user, id).await?;

    Ok(Redirect::to(format!("/admin/purchases/{id}")).with(
        "status",
        format!(
            "Pembelian {} diterima dan stok sudah bertambah.",
            purchase.number.as_deref().unwrap_or("-")
        ),
    ))
}

pub async fn show(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;

    let today = laravel::now().in_tz("Asia/Jakarta")?.date();
    let (purchase, lines, supplier, warehouse, payments, summary) = within_tenant(async || {
        let purchase = Purchase::find(id).await?.or_abort(404)?;
        let lines = lines_of(&purchase).await?;
        let supplier = Supplier::find(purchase.supplier_id).await?;
        let warehouse = Warehouse::find(purchase.warehouse_id).await?;
        let payments = PurchasePayment::query()
            .filter(PurchasePayment::purchase_id.eq(purchase.id))
            .order_by(PurchasePayment::id.asc())
            .get()
            .await?;
        let paid = paid_by_purchase(&[purchase.id])
            .await?
            .remove(&purchase.id)
            .unwrap_or_else(|| Decimal::from(0));
        let summary = payment_summary(&purchase, &paid, today);

        Ok((purchase, lines, supplier, warehouse, payments, summary))
    })
    .await?;

    // Users are not a tenant table the tenant role may read, so they are looked up outside `within_tenant`.
    let creator = match purchase.created_by_id {
        Some(id) => User::find(id).await?.map(|person| person.name),
        None => None,
    };
    let receiver = match purchase.received_by_id {
        Some(id) => User::find(id).await?.map(|person| person.name),
        None => None,
    };

    Ok(inertia::render(
        "admin/purchases/Show",
        props! {
            "name" => &user.name,
            "tenant" => &tenant.name,
            "access" => access,
            "purchase" => &purchase,
            "lines" => lines,
            "supplier" => supplier.map(|supplier| supplier.name),
            "warehouse" => warehouse.map(|warehouse| warehouse.name),
            "creator" => creator,
            "receiver" => receiver,
            "payments" => payments,
            "payment" => summary,
        },
    ))
}

/// What has been paid toward a received purchase, what is left, whether it is paid, and whether it is overdue.
/// Only a received purchase has one: a draft owes nothing yet and a voided purchase's payments are cancelled.
fn payment_summary(purchase: &Purchase, paid: &Decimal, today: Date) -> Option<serde_json::Value> {
    if purchase.status != "received" {
        return None;
    }
    let remaining = &purchase.total - paid;
    let overdue = remaining > Decimal::from(0) && purchase.due_on.is_some_and(|due| due < today);

    Some(json!({
        "paid": paid.to_string(),
        "remaining": remaining.to_string(),
        "status": payment_status(&purchase.total, paid),
        "overdue": overdue,
    }))
}

/// The lines of a purchase with what the page shows about each product. Run inside `within_tenant`.
async fn lines_of(purchase: &Purchase) -> laravel::Result<Vec<serde_json::Value>> {
    let items = PurchaseItem::query()
        .filter(PurchaseItem::purchase_id.eq(purchase.id))
        .order_by(PurchaseItem::id.asc())
        .get()
        .await?;
    let product_ids: Vec<u64> = items.iter().map(|item| item.product_id).collect();
    let products = Product::query().filter(Product::id.is_in(product_ids)).get().await?;
    let unit_ids: Vec<u64> = products.iter().map(|product| product.unit_id).collect();
    let units = Unit::query().filter(Unit::id.is_in(unit_ids)).get().await?;

    Ok(items
        .iter()
        .map(|item| {
            let product = products.iter().find(|product| product.id == item.product_id);
            let unit = product.and_then(|product| units.iter().find(|unit| unit.id == product.unit_id));

            json!({
                "product_id": item.product_id,
                "sku": product.map(|product| product.sku.as_str()),
                "name": product.map(|product| product.name.as_str()),
                "unit": unit.map(|unit| unit.abbreviation.as_str()),
                "quantity": &item.quantity,
                "unit_price": &item.unit_price,
                "line_total": &item.line_total,
            })
        })
        .collect())
}

type FormOptions = (Vec<serde_json::Value>, Vec<serde_json::Value>, Vec<serde_json::Value>);

/// The active suppliers and warehouses to choose from, and the active products that match the search box.
async fn form_options(search: Option<String>) -> laravel::Result<FormOptions> {
    let search = search
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty());

    within_tenant(async || {
        let suppliers = Supplier::query()
            .filter(Supplier::is_active.eq(true))
            .order_by(Supplier::name.asc())
            .get()
            .await?;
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

        Ok((
            suppliers
                .iter()
                .map(|supplier| json!({ "id": supplier.id, "name": &supplier.name }))
                .collect(),
            warehouses
                .iter()
                .map(|warehouse| json!({ "id": warehouse.id, "name": &warehouse.name }))
                .collect(),
            matches
                .iter()
                .map(|product| {
                    let unit = units.iter().find(|unit| unit.id == product.unit_id);

                    json!({
                        "id": product.id,
                        "sku": &product.sku,
                        "name": &product.name,
                        "unit": unit.map(|unit| unit.abbreviation.as_str()),
                        "buy_price": &product.buy_price,
                    })
                })
                .collect(),
        ))
    })
    .await
}
