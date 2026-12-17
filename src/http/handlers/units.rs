//! Units for the tenant's admin (blueprint 4.2 B): a name and its abbreviation, with no conversion between units. A
//! tenant table, so a route parameter is a plain id looked up inside `within_tenant`.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;
use serde_json::json;

use super::tenant_context::tenant_context;
use crate::actions;
use crate::models::{AreaPolicy, Unit, UnitDetails, User, within_tenant};

const PER_PAGE: u64 = 25;

#[laravel::query]
pub struct UnitFilters {
    /// Matches part of the name or the abbreviation.
    q: Option<String>,
    /// `aktif` or `nonaktif`; anything else shows all.
    status: Option<String>,
}

#[laravel::input]
pub struct SaveUnit {
    #[validate(required.message(":Attribute wajib diisi."), max_length(100).message(":Attribute maksimal :max karakter."), label = "nama satuan")]
    name: String,
    #[validate(required.message(":Attribute wajib diisi."), max_length(20).message(":Attribute maksimal :max karakter."), label = "singkatan")]
    abbreviation: String,
}

impl ValidatesRequest for SaveUnit {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(AreaPolicy::admin_panel, ()).await
    }
}

impl From<SaveUnit> for UnitDetails {
    fn from(form: SaveUnit) -> Self {
        Self {
            name: form.name,
            abbreviation: form.abbreviation,
        }
    }
}

pub async fn index(user: Authenticated<User>, Query(filters): Query<UnitFilters>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;
    let search = filters.q.clone().filter(|text| !text.trim().is_empty());
    let status = filters
        .status
        .clone()
        .filter(|text| text == "aktif" || text == "nonaktif");

    let units = within_tenant(async || {
        Unit::query()
            .filter(
                search
                    .as_deref()
                    .map(|text| Unit::name.contains(text) | Unit::abbreviation.contains(text)),
            )
            .filter(status.as_deref().map(|text| Unit::is_active.eq(text == "aktif")))
            .order_by(Unit::name.asc())
            .order_by(Unit::id.asc())
            .paginate(PER_PAGE)
            .await
    })
    .await?;

    Ok(inertia::render(
        "admin/units/Index",
        props! {
            "name" => &user.name,
            "tenant" => &tenant.name,
            "access" => access,
            "units" => units,
            "filters" => json!({ "q": search, "status": status }),
        },
    ))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;

    Ok(inertia::render(
        "admin/units/Create",
        props! { "name" => &user.name, "tenant" => &tenant.name, "access" => access },
    ))
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<SaveUnit>) -> laravel::Result<Redirect> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    actions::create_unit(form.into()).await?;

    Ok(Redirect::to("/admin/units").with("status", "Satuan berhasil dibuat."))
}

pub async fn edit(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;
    let unit = within_tenant(async || Unit::find(id).await?.or_abort(404)).await?;

    Ok(inertia::render(
        "admin/units/Edit",
        props! { "name" => &user.name, "tenant" => &tenant.name, "access" => access, "unit" => unit },
    ))
}

pub async fn update(
    user: Authenticated<User>,
    Params(id): Params<u64>,
    Valid(form): Valid<SaveUnit>,
) -> laravel::Result<Redirect> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    actions::update_unit(id, form.into()).await?;

    Ok(Redirect::to("/admin/units").with("status", "Satuan berhasil diperbarui."))
}
