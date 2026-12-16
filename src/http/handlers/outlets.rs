//! Outlets for the tenant's admin (blueprint 4.2 A). Outlets are a tenant table, so every read and write happens
//! inside `within_tenant`, and a route parameter is a plain id looked up there: the model binding of a route runs
//! outside the tenant scope, where the production database role sees no rows at all.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;
use serde_json::json;

use super::tenant_context::tenant_context;
use crate::actions::{self, PlanLimits};
use crate::models::{AreaPolicy, Outlet, OutletDetails, User, within_tenant};

const PER_PAGE: u64 = 25;

#[laravel::query]
pub struct OutletFilters {
    /// Matches part of the name or the code.
    q: Option<String>,
    /// `aktif` or `nonaktif`; anything else shows all.
    status: Option<String>,
}

#[laravel::input]
pub struct SaveOutlet {
    #[transform(uppercase)]
    #[validate(bail, required.message(":Attribute wajib diisi."), max_length(30).message(":Attribute maksimal :max karakter."), regex(r"\A[A-Z0-9][A-Z0-9_-]*\z").message(":Attribute hanya boleh berisi huruf, angka, tanda hubung, dan garis bawah."), label = "kode outlet")]
    code: String,
    #[validate(required.message(":Attribute wajib diisi."), max_length(255).message(":Attribute maksimal :max karakter."), label = "nama outlet")]
    name: String,
    #[validate(max_length(1000).message(":Attribute maksimal :max karakter."), label = "alamat")]
    address: Option<String>,
    #[validate(max_length(30).message(":Attribute maksimal :max karakter."), regex(r"\A\+?[0-9][0-9 -]*\z").message("Format :attribute tidak valid."), label = "telepon")]
    phone: Option<String>,
    #[validate(max_length(255).message(":Attribute maksimal :max karakter."), label = "penanggung jawab")]
    manager_name: Option<String>,
}

impl ValidatesRequest for SaveOutlet {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(AreaPolicy::admin_panel, ()).await
    }
}

impl From<SaveOutlet> for OutletDetails {
    fn from(form: SaveOutlet) -> Self {
        Self {
            code: form.code,
            name: form.name,
            address: form.address,
            phone: form.phone,
            manager_name: form.manager_name,
        }
    }
}

pub async fn index(user: Authenticated<User>, Query(filters): Query<OutletFilters>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;
    let search = filters.q.clone().filter(|text| !text.trim().is_empty());
    let status = filters
        .status
        .clone()
        .filter(|text| text == "aktif" || text == "nonaktif");

    let (outlets, active) = within_tenant(async || {
        let outlets = Outlet::query()
            .filter(
                search
                    .as_deref()
                    .map(|text| Outlet::name.contains(text) | Outlet::code.contains(text)),
            )
            .filter(status.as_deref().map(|text| Outlet::is_active.eq(text == "aktif")))
            .order_by(Outlet::name.asc())
            .order_by(Outlet::id.asc())
            .paginate(PER_PAGE)
            .await?;
        let active = Outlet::query().filter(Outlet::is_active.eq(true)).count().await?;

        Ok((outlets, active))
    })
    .await?;

    let max = PlanLimits::find(tenant.id)
        .await?
        .and_then(|limits| limits.max(actions::Limited::Outlets));

    Ok(inertia::render(
        "admin/outlets/Index",
        props! {
            "name" => &user.name,
            "tenant" => &tenant.name,
            "access" => access,
            "outlets" => outlets,
            "usage" => json!({ "active": active, "max": max }),
            "filters" => json!({ "q": search, "status": status }),
        },
    ))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;

    Ok(inertia::render(
        "admin/outlets/Create",
        props! { "name" => &user.name, "tenant" => &tenant.name, "access" => access },
    ))
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<SaveOutlet>) -> laravel::Result<Redirect> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    actions::create_outlet(form.into()).await?;

    Ok(Redirect::to("/admin/outlets").with("status", "Outlet berhasil dibuat."))
}

pub async fn edit(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;
    let outlet = within_tenant(async || Outlet::find(id).await?.or_abort(404)).await?;

    Ok(inertia::render(
        "admin/outlets/Edit",
        props! { "name" => &user.name, "tenant" => &tenant.name, "access" => access, "outlet" => outlet },
    ))
}

pub async fn update(
    user: Authenticated<User>,
    Params(id): Params<u64>,
    Valid(form): Valid<SaveOutlet>,
) -> laravel::Result<Redirect> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    actions::update_outlet(id, form.into()).await?;

    Ok(Redirect::to("/admin/outlets").with("status", "Outlet berhasil diperbarui."))
}
