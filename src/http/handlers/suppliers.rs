//! Suppliers for the tenant's admin (blueprint 4.2 E). A tenant table, so, as with outlets, a route parameter is a
//! plain id looked up inside `within_tenant`.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;
use serde_json::json;

use super::tenant_context::tenant_context;
use crate::actions;
use crate::models::{AreaPolicy, Supplier, SupplierDetails, User, within_tenant};

const PER_PAGE: u64 = 25;

#[laravel::query]
pub struct SupplierFilters {
    /// Matches part of the name, the code, the contact person or the phone.
    q: Option<String>,
    /// `aktif` or `nonaktif`; anything else shows all.
    status: Option<String>,
}

#[laravel::input]
pub struct SaveSupplier {
    #[transform(uppercase)]
    #[validate(max_length(30).message(":Attribute maksimal :max karakter."), regex(r"\A[A-Z0-9][A-Z0-9_-]*\z").message(":Attribute hanya boleh berisi huruf, angka, tanda hubung, dan garis bawah."), label = "kode supplier")]
    code: Option<String>,
    #[validate(required.message(":Attribute wajib diisi."), max_length(255).message(":Attribute maksimal :max karakter."), label = "nama supplier")]
    name: String,
    #[validate(max_length(255).message(":Attribute maksimal :max karakter."), label = "kontak person")]
    contact_person: Option<String>,
    #[validate(max_length(30).message(":Attribute maksimal :max karakter."), regex(r"\A\+?[0-9][0-9 -]*\z").message("Format :attribute tidak valid."), label = "telepon")]
    phone: Option<String>,
    #[validate(max_length(255).message(":Attribute maksimal :max karakter."), email.message("Format :attribute tidak valid."), label = "email")]
    email: Option<String>,
    #[validate(max_length(1000).message(":Attribute maksimal :max karakter."), label = "alamat")]
    address: Option<String>,
    #[validate(max_length(2000).message(":Attribute maksimal :max karakter."), label = "catatan")]
    notes: Option<String>,
}

impl ValidatesRequest for SaveSupplier {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(AreaPolicy::admin_panel, ()).await
    }
}

impl From<SaveSupplier> for SupplierDetails {
    fn from(form: SaveSupplier) -> Self {
        Self {
            code: form.code,
            name: form.name,
            contact_person: form.contact_person,
            phone: form.phone,
            email: form.email,
            address: form.address,
            notes: form.notes,
        }
    }
}

pub async fn index(user: Authenticated<User>, Query(filters): Query<SupplierFilters>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;
    let search = filters.q.clone().filter(|text| !text.trim().is_empty());
    let status = filters
        .status
        .clone()
        .filter(|text| text == "aktif" || text == "nonaktif");

    let suppliers = within_tenant(async || {
        Supplier::query()
            .filter(search.as_deref().map(|text| {
                Supplier::name.contains(text)
                    | Supplier::code.contains(text)
                    | Supplier::contact_person.contains(text)
                    | Supplier::phone.contains(text)
            }))
            .filter(status.as_deref().map(|text| Supplier::is_active.eq(text == "aktif")))
            .order_by(Supplier::name.asc())
            .order_by(Supplier::id.asc())
            .paginate(PER_PAGE)
            .await
    })
    .await?;

    Ok(inertia::render(
        "admin/suppliers/Index",
        props! {
            "name" => &user.name,
            "tenant" => &tenant.name,
            "access" => access,
            "suppliers" => suppliers,
            "filters" => json!({ "q": search, "status": status }),
        },
    ))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;

    Ok(inertia::render(
        "admin/suppliers/Create",
        props! { "name" => &user.name, "tenant" => &tenant.name, "access" => access },
    ))
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<SaveSupplier>) -> laravel::Result<Redirect> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    actions::create_supplier(form.into()).await?;

    Ok(Redirect::to("/admin/suppliers").with("status", "Supplier berhasil dibuat."))
}

pub async fn edit(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;
    let supplier = within_tenant(async || Supplier::find(id).await?.or_abort(404)).await?;

    Ok(inertia::render(
        "admin/suppliers/Edit",
        props! { "name" => &user.name, "tenant" => &tenant.name, "access" => access, "supplier" => supplier },
    ))
}

pub async fn update(
    user: Authenticated<User>,
    Params(id): Params<u64>,
    Valid(form): Valid<SaveSupplier>,
) -> laravel::Result<Redirect> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    actions::update_supplier(id, form.into()).await?;

    Ok(Redirect::to("/admin/suppliers").with("status", "Supplier berhasil diperbarui."))
}
