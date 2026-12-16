//! Warehouses for the tenant's admin. A tenant table, so, as with outlets, a route parameter is a plain id looked up
//! inside `within_tenant`.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;
use serde_json::json;

use super::tenant_context::tenant_context;
use crate::actions;
use crate::models::{AreaPolicy, User, Warehouse, WarehouseDetails, within_tenant};

const PER_PAGE: u64 = 25;

#[laravel::query]
pub struct WarehouseFilters {
    /// Matches part of the name or the code.
    q: Option<String>,
    /// `aktif` or `nonaktif`; anything else shows all.
    status: Option<String>,
}

#[laravel::input]
pub struct SaveWarehouse {
    #[transform(uppercase)]
    #[validate(bail, required.message(":Attribute wajib diisi."), max_length(30).message(":Attribute maksimal :max karakter."), regex(r"\A[A-Z0-9][A-Z0-9_-]*\z").message(":Attribute hanya boleh berisi huruf, angka, tanda hubung, dan garis bawah."), label = "kode gudang")]
    code: String,
    #[validate(required.message(":Attribute wajib diisi."), max_length(255).message(":Attribute maksimal :max karakter."), label = "nama gudang")]
    name: String,
    #[validate(max_length(1000).message(":Attribute maksimal :max karakter."), label = "alamat")]
    address: Option<String>,
}

impl ValidatesRequest for SaveWarehouse {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(AreaPolicy::admin_panel, ()).await
    }
}

impl From<SaveWarehouse> for WarehouseDetails {
    fn from(form: SaveWarehouse) -> Self {
        Self {
            code: form.code,
            name: form.name,
            address: form.address,
        }
    }
}

pub async fn index(user: Authenticated<User>, Query(filters): Query<WarehouseFilters>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;
    let search = filters.q.clone().filter(|text| !text.trim().is_empty());
    let status = filters
        .status
        .clone()
        .filter(|text| text == "aktif" || text == "nonaktif");

    let warehouses = within_tenant(async || {
        Warehouse::query()
            .filter(
                search
                    .as_deref()
                    .map(|text| Warehouse::name.contains(text) | Warehouse::code.contains(text)),
            )
            .filter(status.as_deref().map(|text| Warehouse::is_active.eq(text == "aktif")))
            .order_by(Warehouse::name.asc())
            .order_by(Warehouse::id.asc())
            .paginate(PER_PAGE)
            .await
    })
    .await?;

    Ok(inertia::render(
        "admin/warehouses/Index",
        props! {
            "name" => &user.name,
            "tenant" => &tenant.name,
            "access" => access,
            "warehouses" => warehouses,
            "filters" => json!({ "q": search, "status": status }),
        },
    ))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;

    Ok(inertia::render(
        "admin/warehouses/Create",
        props! { "name" => &user.name, "tenant" => &tenant.name, "access" => access },
    ))
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<SaveWarehouse>) -> laravel::Result<Redirect> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    actions::create_warehouse(form.into()).await?;

    Ok(Redirect::to("/admin/warehouses").with("status", "Gudang berhasil dibuat."))
}

pub async fn edit(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;
    let warehouse = within_tenant(async || Warehouse::find(id).await?.or_abort(404)).await?;

    Ok(inertia::render(
        "admin/warehouses/Edit",
        props! { "name" => &user.name, "tenant" => &tenant.name, "access" => access, "warehouse" => warehouse },
    ))
}

pub async fn update(
    user: Authenticated<User>,
    Params(id): Params<u64>,
    Valid(form): Valid<SaveWarehouse>,
) -> laravel::Result<Redirect> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    actions::update_warehouse(id, form.into()).await?;

    Ok(Redirect::to("/admin/warehouses").with("status", "Gudang berhasil diperbarui."))
}
