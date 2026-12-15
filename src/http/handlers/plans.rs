//! Plan management for the Super Admin. A plan is archived with `is_active`, never deleted.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;
use serde_json::json;

use crate::models::{AreaPolicy, AuditLog, Plan, User};

#[laravel::input(fills = Plan)]
pub struct StorePlan {
    #[validate(required.message(":Attribute wajib diisi."), max_length(255).message(":Attribute maksimal :max karakter."), label = "nama paket")]
    name: String,
    #[transform(lowercase)]
    #[validate(bail, required.message(":Attribute wajib diisi."), min_length(2).message(":Attribute minimal :min karakter."), max_length(63).message(":Attribute maksimal :max karakter."), regex(r"\A[a-z0-9]+(-[a-z0-9]+)*\z").message("Format :attribute tidak valid."), unique(Plan::slug).message(":Attribute sudah dipakai."), label = "kode paket")]
    slug: String,
    #[validate(required.message(":Attribute wajib diisi."), decimal(0, 2).message(":Attribute maksimal 2 angka di belakang koma."), min_value(0).message(":Attribute minimal :min."), max_value(100000000).message(":Attribute maksimal :max."), invalid = ":Attribute tidak valid.", label = "harga per bulan")]
    price: Decimal,
    #[validate(min_value(1).message(":Attribute minimal :min."), max_value(100000).message(":Attribute maksimal :max."), invalid = ":Attribute tidak valid.", label = "batas outlet")]
    max_outlets: Option<i32>,
    #[validate(min_value(1).message(":Attribute minimal :min."), max_value(100000).message(":Attribute maksimal :max."), invalid = ":Attribute tidak valid.", label = "batas user")]
    max_users: Option<i32>,
    #[validate(min_value(1).message(":Attribute minimal :min."), max_value(10000000).message(":Attribute maksimal :max."), invalid = ":Attribute tidak valid.", label = "batas produk")]
    max_products: Option<i32>,
    #[serde(default)]
    has_members: bool,
    #[serde(default)]
    has_export: bool,
    #[serde(default)]
    has_accounting_reports: bool,
    #[serde(default)]
    is_active: bool,
}

#[laravel::input(fills = Plan)]
pub struct UpdatePlan {
    #[validate(required.message(":Attribute wajib diisi."), max_length(255).message(":Attribute maksimal :max karakter."), label = "nama paket")]
    name: String,
    #[validate(required.message(":Attribute wajib diisi."), decimal(0, 2).message(":Attribute maksimal 2 angka di belakang koma."), min_value(0).message(":Attribute minimal :min."), max_value(100000000).message(":Attribute maksimal :max."), invalid = ":Attribute tidak valid.", label = "harga per bulan")]
    price: Decimal,
    #[validate(min_value(1).message(":Attribute minimal :min."), max_value(100000).message(":Attribute maksimal :max."), invalid = ":Attribute tidak valid.", label = "batas outlet")]
    max_outlets: Option<i32>,
    #[validate(min_value(1).message(":Attribute minimal :min."), max_value(100000).message(":Attribute maksimal :max."), invalid = ":Attribute tidak valid.", label = "batas user")]
    max_users: Option<i32>,
    #[validate(min_value(1).message(":Attribute minimal :min."), max_value(10000000).message(":Attribute maksimal :max."), invalid = ":Attribute tidak valid.", label = "batas produk")]
    max_products: Option<i32>,
    #[serde(default)]
    has_members: bool,
    #[serde(default)]
    has_export: bool,
    #[serde(default)]
    has_accounting_reports: bool,
    #[serde(default)]
    is_active: bool,
}

impl ValidatesRequest for StorePlan {
    /// Runs before validation, so a non-Super Admin never learns which slugs are taken.
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(AreaPolicy::platform, ()).await
    }
}

impl ValidatesRequest for UpdatePlan {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(AreaPolicy::platform, ()).await
    }
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::platform, ()).await?;

    let plans = Plan::query().order_by(Plan::price.asc()).get().await?;

    Ok(inertia::render(
        "platform/plans/Index",
        props! { "name" => &user.name, "plans" => plans },
    ))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::platform, ()).await?;

    Ok(inertia::render(
        "platform/plans/Create",
        props! { "name" => &user.name },
    ))
}

pub async fn store(actor: Authenticated<User>, Valid(form): Valid<StorePlan>) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        let plan = create!(Plan { ..form }).await?;

        AuditLog::record(&actor, "plan.created", "plan", plan.id, summary(&plan)).await
    })
    .await?;

    Ok(Redirect::to("/platform/plans").with("status", "Paket berhasil dibuat."))
}

pub async fn edit(user: Authenticated<User>, plan: Plan) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::platform, ()).await?;

    Ok(inertia::render(
        "platform/plans/Edit",
        props! { "name" => &user.name, "plan" => &plan },
    ))
}

pub async fn update(
    actor: Authenticated<User>,
    mut plan: Plan,
    Valid(form): Valid<UpdatePlan>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        let before = summary(&plan);

        update!(plan { ..form }).await?;

        let after = summary(&plan);
        if before != after {
            AuditLog::record(
                &actor,
                "plan.updated",
                "plan",
                plan.id,
                json!({ "before": before, "after": after }),
            )
            .await?;
        }

        Ok(())
    })
    .await?;

    Ok(Redirect::to("/platform/plans").with("status", "Paket berhasil diperbarui."))
}

fn summary(plan: &Plan) -> serde_json::Value {
    json!({
        "name": plan.name,
        "slug": plan.slug,
        "price": plan.price.with_scale(2),
        "max_outlets": plan.max_outlets,
        "max_users": plan.max_users,
        "max_products": plan.max_products,
        "has_members": plan.has_members,
        "has_export": plan.has_export,
        "has_accounting_reports": plan.has_accounting_reports,
        "is_active": plan.is_active,
    })
}
