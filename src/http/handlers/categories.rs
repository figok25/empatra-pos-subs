//! Product categories for the tenant's admin (blueprint 4.2 B). A tenant table, so, as with outlets, a route
//! parameter is a plain id looked up inside `within_tenant`.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;
use serde_json::json;

use super::tenant_context::tenant_context;
use crate::actions;
use crate::models::{AreaPolicy, Category, CategoryDetails, User, within_tenant};

const PER_PAGE: u64 = 25;

#[laravel::query]
pub struct CategoryFilters {
    /// Matches part of the name or the code.
    q: Option<String>,
    /// `aktif` or `nonaktif`; anything else shows all.
    status: Option<String>,
}

#[laravel::input]
pub struct SaveCategory {
    #[validate(required.message(":Attribute wajib diisi."), max_length(255).message(":Attribute maksimal :max karakter."), label = "nama kategori")]
    name: String,
    #[transform(uppercase)]
    #[validate(max_length(30).message(":Attribute maksimal :max karakter."), regex(r"\A[A-Z0-9][A-Z0-9_-]*\z").message(":Attribute hanya boleh berisi huruf, angka, tanda hubung, dan garis bawah."), label = "kode kategori")]
    code: Option<String>,
}

impl ValidatesRequest for SaveCategory {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(AreaPolicy::admin_panel, ()).await
    }
}

impl From<SaveCategory> for CategoryDetails {
    fn from(form: SaveCategory) -> Self {
        Self {
            name: form.name,
            code: form.code,
        }
    }
}

pub async fn index(user: Authenticated<User>, Query(filters): Query<CategoryFilters>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;
    let search = filters.q.clone().filter(|text| !text.trim().is_empty());
    let status = filters
        .status
        .clone()
        .filter(|text| text == "aktif" || text == "nonaktif");

    let categories = within_tenant(async || {
        Category::query()
            .filter(
                search
                    .as_deref()
                    .map(|text| Category::name.contains(text) | Category::code.contains(text)),
            )
            .filter(status.as_deref().map(|text| Category::is_active.eq(text == "aktif")))
            .order_by(Category::name.asc())
            .order_by(Category::id.asc())
            .paginate(PER_PAGE)
            .await
    })
    .await?;

    Ok(inertia::render(
        "admin/categories/Index",
        props! {
            "name" => &user.name,
            "tenant" => &tenant.name,
            "access" => access,
            "categories" => categories,
            "filters" => json!({ "q": search, "status": status }),
        },
    ))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;

    Ok(inertia::render(
        "admin/categories/Create",
        props! { "name" => &user.name, "tenant" => &tenant.name, "access" => access },
    ))
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<SaveCategory>) -> laravel::Result<Redirect> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    actions::create_category(form.into()).await?;

    Ok(Redirect::to("/admin/categories").with("status", "Kategori berhasil dibuat."))
}

pub async fn edit(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;
    let category = within_tenant(async || Category::find(id).await?.or_abort(404)).await?;

    Ok(inertia::render(
        "admin/categories/Edit",
        props! { "name" => &user.name, "tenant" => &tenant.name, "access" => access, "category" => category },
    ))
}

pub async fn update(
    user: Authenticated<User>,
    Params(id): Params<u64>,
    Valid(form): Valid<SaveCategory>,
) -> laravel::Result<Redirect> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    actions::update_category(id, form.into()).await?;

    Ok(Redirect::to("/admin/categories").with("status", "Kategori berhasil diperbarui."))
}
