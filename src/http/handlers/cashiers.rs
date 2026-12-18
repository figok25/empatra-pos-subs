//! Cashier accounts for the tenant's admin (blueprint 4.2 B). `users` is not a tenant table, so every query here
//! names the tenant itself; the outlets a cashier works at are a tenant table and are read inside `within_tenant`.
//! An admin manages cashiers only: an admin, a super admin or a user of another tenant is a 404.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;
use serde_json::json;

use super::tenant_context::tenant_context;
use crate::actions::{self, CashierDetails, Limited, PlanLimits};
use crate::models::{AreaPolicy, Outlet, Role, User, within_tenant};

const PER_PAGE: u64 = 25;

#[laravel::query]
pub struct CashierFilters {
    /// Matches part of the name or the email.
    q: Option<String>,
    /// `aktif` or `nonaktif`; anything else shows all.
    status: Option<String>,
}

#[laravel::input]
pub struct CreateCashier {
    #[validate(required.message(":Attribute wajib diisi."), max_length(255).message(":Attribute maksimal :max karakter."), label = "nama")]
    name: String,
    #[transform(lowercase)]
    #[validate(bail, required.message(":Attribute wajib diisi."), max_length(255).message(":Attribute maksimal :max karakter."), email.message(":Attribute harus berupa alamat email yang valid."), label = "email")]
    email: String,
    #[validate(bail, required.message(":Attribute wajib diisi."), min_length(8).message(":Attribute minimal :min karakter."), max_length(72).message(":Attribute maksimal :max karakter."), label = "kata sandi")]
    password: String,
    #[serde(default)]
    outlet_ids: Vec<u64>,
}

#[laravel::input]
pub struct UpdateCashier {
    #[validate(required.message(":Attribute wajib diisi."), max_length(255).message(":Attribute maksimal :max karakter."), label = "nama")]
    name: String,
    #[transform(lowercase)]
    #[validate(bail, required.message(":Attribute wajib diisi."), max_length(255).message(":Attribute maksimal :max karakter."), email.message(":Attribute harus berupa alamat email yang valid."), label = "email")]
    email: String,
    #[serde(default)]
    outlet_ids: Vec<u64>,
}

impl ValidatesRequest for CreateCashier {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(AreaPolicy::admin_panel, ()).await
    }
}

impl ValidatesRequest for UpdateCashier {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(AreaPolicy::admin_panel, ()).await
    }
}

pub async fn index(user: Authenticated<User>, Query(filters): Query<CashierFilters>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;
    let search = filters.q.clone().filter(|text| !text.trim().is_empty());
    let status = filters
        .status
        .clone()
        .filter(|text| text == "aktif" || text == "nonaktif");

    let cashiers = User::query()
        .filter(User::tenant_id.eq(tenant.id) & User::role.eq(Role::Cashier))
        .filter(
            search
                .as_deref()
                .map(|text| User::name.contains(text) | User::email.contains(text)),
        )
        .filter(status.as_deref().map(|text| {
            if text == "aktif" {
                User::deactivated_at.is_null()
            } else {
                User::deactivated_at.is_not_null()
            }
        }))
        .order_by(User::name.asc())
        .order_by(User::id.asc())
        .paginate(PER_PAGE)
        .await?;

    let active = User::query()
        .filter(User::tenant_id.eq(tenant.id) & User::deactivated_at.is_null())
        .count()
        .await?;
    let max = PlanLimits::find(tenant.id)
        .await?
        .and_then(|limits| limits.max(Limited::Users));

    let ids: Vec<u64> = cashiers.items().iter().map(|cashier| cashier.id).collect();
    let assigned = actions::assigned_outlets(ids).await?;
    let assignments: Vec<_> = assigned
        .iter()
        .map(|(user_id, outlets)| json!({ "user_id": user_id, "outlets": outlets.iter().map(outlet_json).collect::<Vec<_>>() }))
        .collect();

    Ok(inertia::render(
        "admin/cashiers/Index",
        props! {
            "name" => &user.name,
            "tenant" => &tenant.name,
            "access" => access,
            "cashiers" => cashiers,
            "assignments" => assignments,
            "usage" => json!({ "active": active, "max": max }),
            "filters" => json!({ "q": search, "status": status }),
        },
    ))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;
    let outlets = active_outlets().await?;

    Ok(inertia::render(
        "admin/cashiers/Create",
        props! { "name" => &user.name, "tenant" => &tenant.name, "access" => access, "outlets" => outlets },
    ))
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<CreateCashier>) -> laravel::Result<Redirect> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    actions::create_cashier(
        &user,
        CashierDetails {
            name: form.name,
            email: form.email,
            outlet_ids: form.outlet_ids,
        },
        form.password,
    )
    .await?;

    Ok(Redirect::to("/admin/cashiers").with("status", "Kasir berhasil dibuat."))
}

pub async fn edit(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;
    let cashier = actions::find_cashier(tenant.id, id).await?;
    let outlets = active_outlets().await?;

    let assigned = actions::assigned_outlets(vec![cashier.id]).await?;
    let assigned = assigned.get(&cashier.id).cloned().unwrap_or_default();
    let selected: Vec<u64> = assigned
        .iter()
        .filter(|outlet| outlet.is_active)
        .map(|outlet| outlet.id)
        .collect();
    // Assignments to outlets that are switched off stay and are only shown, never changed by this form (D80).
    let paused: Vec<_> = assigned
        .iter()
        .filter(|outlet| !outlet.is_active)
        .map(outlet_json)
        .collect();

    Ok(inertia::render(
        "admin/cashiers/Edit",
        props! {
            "name" => &user.name,
            "tenant" => &tenant.name,
            "access" => access,
            "cashier" => cashier,
            "outlets" => outlets,
            "selected" => selected,
            "paused" => paused,
        },
    ))
}

pub async fn update(
    user: Authenticated<User>,
    Params(id): Params<u64>,
    Valid(form): Valid<UpdateCashier>,
) -> laravel::Result<Redirect> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    actions::update_cashier(
        &user,
        id,
        CashierDetails {
            name: form.name,
            email: form.email,
            outlet_ids: form.outlet_ids,
        },
    )
    .await?;

    Ok(Redirect::to("/admin/cashiers").with("status", "Kasir berhasil diperbarui."))
}

fn outlet_json(outlet: &Outlet) -> serde_json::Value {
    json!({ "id": outlet.id, "code": &outlet.code, "name": &outlet.name, "is_active": outlet.is_active })
}

/// The outlets a cashier may be assigned to: the active ones.
async fn active_outlets() -> laravel::Result<Vec<serde_json::Value>> {
    let outlets = within_tenant(async || {
        Outlet::query()
            .filter(Outlet::is_active.eq(true))
            .order_by(Outlet::name.asc())
            .order_by(Outlet::id.asc())
            .get()
            .await
    })
    .await?;

    Ok(outlets.iter().map(outlet_json).collect())
}
