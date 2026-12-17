//! Members for the tenant's admin (blueprint 4.2 D). The routes sit behind `require_feature(Feature::Members)`, so
//! a plan without members never reaches these handlers. A tenant table, so, as with outlets, a route parameter is
//! a plain id looked up inside `within_tenant`.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::ValidatesRequest;
use serde_json::json;

use super::tenant_context::tenant_context;
use crate::actions;
use crate::models::{AreaPolicy, Member, MemberDetails, User, within_tenant};

const PER_PAGE: u64 = 25;

#[laravel::query]
pub struct MemberFilters {
    /// Matches part of the name, the code or the phone.
    q: Option<String>,
    /// `aktif` or `nonaktif`; anything else shows all.
    status: Option<String>,
}

#[laravel::input]
pub struct SaveMember {
    #[transform(uppercase)]
    #[validate(max_length(30).message(":Attribute maksimal :max karakter."), regex(r"\A[A-Z0-9][A-Z0-9_-]*\z").message(":Attribute hanya boleh berisi huruf, angka, tanda hubung, dan garis bawah."), label = "kode member")]
    code: Option<String>,
    #[validate(required.message(":Attribute wajib diisi."), max_length(255).message(":Attribute maksimal :max karakter."), label = "nama member")]
    name: String,
    #[validate(required.message(":Attribute wajib diisi."), max_length(30).message(":Attribute maksimal :max karakter."), regex(r"\A\+?[0-9][0-9 -]*\z").message("Format :attribute tidak valid."), label = "telepon")]
    phone: String,
    #[validate(max_length(255).message(":Attribute maksimal :max karakter."), email.message("Format :attribute tidak valid."), label = "email")]
    email: Option<String>,
    #[validate(max_length(1000).message(":Attribute maksimal :max karakter."), label = "alamat")]
    address: Option<String>,
    #[validate(required.message(":Attribute wajib diisi."), invalid = "Format :attribute tidak valid.", label = "tanggal bergabung")]
    joined_on: Date,
    #[validate(max_length(2000).message(":Attribute maksimal :max karakter."), label = "catatan")]
    notes: Option<String>,
}

impl ValidatesRequest for SaveMember {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(AreaPolicy::admin_panel, ()).await
    }
}

impl From<SaveMember> for MemberDetails {
    fn from(form: SaveMember) -> Self {
        Self {
            code: form.code,
            name: form.name,
            phone: form.phone,
            email: form.email,
            address: form.address,
            joined_on: form.joined_on,
            notes: form.notes,
        }
    }
}

pub async fn index(user: Authenticated<User>, Query(filters): Query<MemberFilters>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;
    let search = filters.q.clone().filter(|text| !text.trim().is_empty());
    let status = filters
        .status
        .clone()
        .filter(|text| text == "aktif" || text == "nonaktif");

    let members =
        within_tenant(async || {
            Member::query()
                .filter(search.as_deref().map(|text| {
                    Member::name.contains(text) | Member::code.contains(text) | Member::phone.contains(text)
                }))
                .filter(status.as_deref().map(|text| Member::is_active.eq(text == "aktif")))
                .order_by(Member::name.asc())
                .order_by(Member::id.asc())
                .paginate(PER_PAGE)
                .await
        })
        .await?;

    Ok(inertia::render(
        "admin/members/Index",
        props! {
            "name" => &user.name,
            "tenant" => &tenant.name,
            "access" => access,
            "members" => members,
            "filters" => json!({ "q": search, "status": status }),
        },
    ))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;

    Ok(inertia::render(
        "admin/members/Create",
        props! { "name" => &user.name, "tenant" => &tenant.name, "access" => access },
    ))
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<SaveMember>) -> laravel::Result<Redirect> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    actions::create_member(form.into()).await?;

    Ok(Redirect::to("/admin/members").with("status", "Member berhasil dibuat."))
}

pub async fn edit(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;
    let member = within_tenant(async || Member::find(id).await?.or_abort(404)).await?;

    Ok(inertia::render(
        "admin/members/Edit",
        props! { "name" => &user.name, "tenant" => &tenant.name, "access" => access, "member" => member },
    ))
}

pub async fn update(
    user: Authenticated<User>,
    Params(id): Params<u64>,
    Valid(form): Valid<SaveMember>,
) -> laravel::Result<Redirect> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    actions::update_member(id, form.into()).await?;

    Ok(Redirect::to("/admin/members").with("status", "Member berhasil diperbarui."))
}
