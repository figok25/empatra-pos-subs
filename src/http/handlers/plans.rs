//! Plan management for the Super Admin (blueprint 5.4). Plans are data the Super Admin edits, never hardcoded.
//! A plan has no delete: it is archived with `is_active`, because subscriptions will refer to it.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;
use serde_json::json;

use crate::models::{AreaPolicy, AuditLog, Plan, User};

#[laravel::input(fills = Plan)]
pub struct StorePlan {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(
        bail,
        required,
        min_length(2),
        max_length(63),
        regex(r"\A[a-z0-9]+(-[a-z0-9]+)*\z"),
        unique(Plan::slug)
    )]
    slug: String,
    #[validate(required, min_value(0), max_value(100000000))]
    price: i64,
    #[validate(min_value(1), max_value(100000))]
    max_outlets: Option<i32>,
    #[validate(min_value(1), max_value(100000))]
    max_users: Option<i32>,
    #[validate(min_value(1), max_value(10000000))]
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

/// The slug is the plan's permanent code, so it is not part of this form.
#[laravel::input(fills = Plan)]
pub struct UpdatePlan {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, min_value(0), max_value(100000000))]
    price: i64,
    #[validate(min_value(1), max_value(100000))]
    max_outlets: Option<i32>,
    #[validate(min_value(1), max_value(100000))]
    max_users: Option<i32>,
    #[validate(min_value(1), max_value(10000000))]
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

/// Changes a plan. Subscriptions will keep a snapshot of the price and features they started with (blueprint
/// 5.4), so editing a plan only affects subscriptions created afterwards.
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
        "price": plan.price,
        "max_outlets": plan.max_outlets,
        "max_users": plan.max_users,
        "max_products": plan.max_products,
        "has_members": plan.has_members,
        "has_export": plan.has_export,
        "has_accounting_reports": plan.has_accounting_reports,
        "is_active": plan.is_active,
    })
}
