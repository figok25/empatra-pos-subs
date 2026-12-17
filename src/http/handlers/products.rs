//! Products for the tenant's admin (blueprint 4.2 C). A tenant table, so, as with outlets, a route parameter is a
//! plain id looked up inside `within_tenant`. The names of users, which are not tenant rows, are read outside it
//! with the tenant filtered by hand.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;
use serde_json::json;

use super::tenant_context::tenant_context;
use crate::actions::{self, Limited, PlanLimits};
use crate::models::{AreaPolicy, Category, Product, ProductDetails, ProductPriceChange, Unit, User, within_tenant};

const PER_PAGE: u64 = 25;
/// How many lines of the price trail the edit page shows.
const TRAIL_LINES: u64 = 20;

#[laravel::query]
pub struct ProductFilters {
    /// Matches part of the name, the code or the barcode.
    q: Option<String>,
    /// `aktif` or `nonaktif`; anything else shows all.
    status: Option<String>,
}

#[laravel::input]
pub struct SaveProduct {
    #[transform(uppercase)]
    #[validate(bail, required.message(":Attribute wajib diisi."), max_length(50).message(":Attribute maksimal :max karakter."), regex(r"\A[A-Z0-9][A-Z0-9._-]*\z").message(":Attribute hanya boleh berisi huruf, angka, titik, tanda hubung, dan garis bawah."), label = "kode produk")]
    sku: String,
    #[validate(max_length(50).message(":Attribute maksimal :max karakter."), regex(r"\A[A-Za-z0-9._-]+\z").message(":Attribute hanya boleh berisi huruf, angka, titik, tanda hubung, dan garis bawah."), label = "barcode")]
    barcode: Option<String>,
    #[validate(required.message(":Attribute wajib diisi."), max_length(255).message(":Attribute maksimal :max karakter."), label = "nama produk")]
    name: String,
    #[validate(max_length(2000).message(":Attribute maksimal :max karakter."), label = "deskripsi")]
    description: Option<String>,
    #[validate(min_value(1).message(":Attribute tidak valid."), invalid = ":Attribute tidak valid.", label = "kategori")]
    category_id: Option<u64>,
    #[validate(required.message(":Attribute wajib diisi."), min_value(1).message(":Attribute tidak valid."), invalid = ":Attribute tidak valid.", label = "satuan")]
    unit_id: u64,
    #[validate(required.message(":Attribute wajib diisi."), decimal(0, 2).message(":Attribute maksimal 2 angka di belakang koma."), min_value(0).message(":Attribute minimal :min."), max_value(1000000000).message(":Attribute maksimal :max."), invalid = ":Attribute tidak valid.", label = "harga beli")]
    buy_price: Decimal,
    #[validate(required.message(":Attribute wajib diisi."), decimal(0, 2).message(":Attribute maksimal 2 angka di belakang koma."), min_value(0).message(":Attribute minimal :min."), max_value(1000000000).message(":Attribute maksimal :max."), invalid = ":Attribute tidak valid.", label = "harga jual")]
    sell_price: Decimal,
    #[validate(required.message(":Attribute wajib diisi."), decimal(0, 3).message(":Attribute maksimal 3 angka di belakang koma."), min_value(0).message(":Attribute minimal :min."), max_value(1000000).message(":Attribute maksimal :max."), invalid = ":Attribute tidak valid.", label = "stok minimum")]
    min_stock: Decimal,
}

impl ValidatesRequest for SaveProduct {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(AreaPolicy::admin_panel, ()).await
    }
}

impl From<SaveProduct> for ProductDetails {
    fn from(form: SaveProduct) -> Self {
        Self {
            sku: form.sku,
            barcode: form.barcode,
            name: form.name,
            description: form.description,
            category_id: form.category_id,
            unit_id: form.unit_id,
            buy_price: form.buy_price,
            sell_price: form.sell_price,
            min_stock: form.min_stock,
        }
    }
}

pub async fn index(user: Authenticated<User>, Query(filters): Query<ProductFilters>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;
    let search = filters.q.clone().filter(|text| !text.trim().is_empty());
    let status = filters
        .status
        .clone()
        .filter(|text| text == "aktif" || text == "nonaktif");

    let (products, active, categories, units) = within_tenant(async || {
        let products = Product::query()
            .filter(search.as_deref().map(|text| {
                Product::name.contains(text) | Product::sku.contains(text) | Product::barcode.contains(text)
            }))
            .filter(status.as_deref().map(|text| Product::is_active.eq(text == "aktif")))
            .order_by(Product::name.asc())
            .order_by(Product::id.asc())
            .paginate(PER_PAGE)
            .await?;
        let active = Product::query().filter(Product::is_active.eq(true)).count().await?;

        let category_ids: Vec<u64> = products
            .items()
            .iter()
            .filter_map(|product| product.category_id)
            .collect();
        let unit_ids: Vec<u64> = products.items().iter().map(|product| product.unit_id).collect();
        let categories = Category::query().filter(Category::id.is_in(category_ids)).get().await?;
        let units = Unit::query().filter(Unit::id.is_in(unit_ids)).get().await?;

        Ok((products, active, categories, units))
    })
    .await?;

    let max = PlanLimits::find(tenant.id)
        .await?
        .and_then(|limits| limits.max(Limited::Products));

    Ok(inertia::render(
        "admin/products/Index",
        props! {
            "name" => &user.name,
            "tenant" => &tenant.name,
            "access" => access,
            "products" => products,
            "categories" => categories.iter().map(|category| json!({ "id": category.id, "name": &category.name })).collect::<Vec<_>>(),
            "units" => units.iter().map(|unit| json!({ "id": unit.id, "name": &unit.name, "abbreviation": &unit.abbreviation })).collect::<Vec<_>>(),
            "usage" => json!({ "active": active, "max": max }),
            "filters" => json!({ "q": search, "status": status }),
        },
    ))
}

/// The categories and units a product may be given: the active ones, and the ones the product already has, even if
/// they were deactivated since.
async fn choices(current: Option<&Product>) -> laravel::Result<(Vec<serde_json::Value>, Vec<serde_json::Value>)> {
    let category_id = current.and_then(|product| product.category_id).unwrap_or(0);
    let unit_id = current.map_or(0, |product| product.unit_id);

    within_tenant(async || {
        let categories = Category::query()
            .filter(Category::is_active.eq(true) | Category::id.eq(category_id))
            .order_by(Category::name.asc())
            .get()
            .await?;
        let units = Unit::query()
            .filter(Unit::is_active.eq(true) | Unit::id.eq(unit_id))
            .order_by(Unit::name.asc())
            .get()
            .await?;

        Ok((
            categories
                .iter()
                .map(|category| json!({ "id": category.id, "name": &category.name }))
                .collect(),
            units
                .iter()
                .map(|unit| json!({ "id": unit.id, "name": &unit.name, "abbreviation": &unit.abbreviation }))
                .collect(),
        ))
    })
    .await
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;
    let (categories, units) = choices(None).await?;

    Ok(inertia::render(
        "admin/products/Create",
        props! {
            "name" => &user.name,
            "tenant" => &tenant.name,
            "access" => access,
            "categories" => categories,
            "units" => units,
        },
    ))
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<SaveProduct>) -> laravel::Result<Redirect> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    actions::create_product(&user, form.into()).await?;

    Ok(Redirect::to("/admin/products").with("status", "Produk berhasil dibuat."))
}

pub async fn edit(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;
    let product = within_tenant(async || Product::find(id).await?.or_abort(404)).await?;
    let (categories, units) = choices(Some(&product)).await?;

    let changes = within_tenant(async || {
        ProductPriceChange::query()
            .filter(ProductPriceChange::product_id.eq(product.id))
            .order_by(ProductPriceChange::id.desc())
            .limit(TRAIL_LINES)
            .get()
            .await
    })
    .await?;

    // Users are not a tenant table: read the names outside the scope, with the tenant filtered by hand.
    let author_ids: Vec<u64> = changes.iter().filter_map(|change| change.changed_by_id).collect();
    let authors = User::query()
        .filter(User::tenant_id.eq(tenant.id) & User::id.is_in(author_ids))
        .get()
        .await?;
    let trail: Vec<serde_json::Value> = changes
        .iter()
        .map(|change| {
            let author = authors.iter().find(|author| Some(author.id) == change.changed_by_id);

            json!({
                "id": change.id,
                "old_buy_price": &change.old_buy_price,
                "new_buy_price": &change.new_buy_price,
                "old_sell_price": &change.old_sell_price,
                "new_sell_price": &change.new_sell_price,
                "changed_by": author.map(|author| author.name.as_str()),
                "created_at": &change.created_at,
            })
        })
        .collect();

    Ok(inertia::render(
        "admin/products/Edit",
        props! {
            "name" => &user.name,
            "tenant" => &tenant.name,
            "access" => access,
            "product" => product,
            "categories" => categories,
            "units" => units,
            "price_changes" => trail,
        },
    ))
}

pub async fn update(
    user: Authenticated<User>,
    Params(id): Params<u64>,
    Valid(form): Valid<SaveProduct>,
) -> laravel::Result<Redirect> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    actions::update_product(&user, id, form.into()).await?;

    Ok(Redirect::to("/admin/products").with("status", "Produk berhasil diperbarui."))
}
