use laravel::auth::Authenticated;
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;
use serde_json::json;

use crate::actions;
use crate::models::{AreaPolicy, AuditLog, Plan, Role, Tenant, TenantStatus, User};

#[laravel::input]
pub struct StoreTenant {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(
        bail,
        required,
        min_length(3),
        max_length(63),
        regex(r"\A[a-z0-9]+(-[a-z0-9]+)*\z"),
        unique(Tenant::slug)
    )]
    slug: String,
    #[validate(required, max_length(255))]
    admin_name: String,
    #[transform(lowercase)]
    #[validate(bail, required, email, max_length(255), unique(User::email))]
    admin_email: String,
    #[validate(required, password, confirmed)]
    admin_password: Password,
    #[serde(default)]
    start_trial: bool,
    #[validate(required_if_accepted(start_trial), exists(Plan::id, filter = Plan::is_active.eq(true)))]
    trial_plan_id: Option<u64>,
    #[validate(required_if_accepted(start_trial), min_value(1), max_value(90))]
    trial_days: Option<i32>,
}

impl ValidatesRequest for StoreTenant {
    /// Runs before validation, so a non-Super Admin never learns which slugs and emails are taken.
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(AreaPolicy::platform, ()).await
    }
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::platform, ()).await?;

    let plans = Plan::query()
        .filter(Plan::is_active.eq(true))
        .order_by(Plan::price.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "platform/tenants/Create",
        props! { "name" => &user.name, "plans" => plans },
    ))
}

/// Creates a tenant and its first admin, and starts its trial when asked, in one transaction.
pub async fn store(actor: Authenticated<User>, Valid(form): Valid<StoreTenant>) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        let tenant = create!(Tenant {
            name: &form.name,
            slug: &form.slug,
            status: TenantStatus::Active,
        })
        .await?;

        let admin = create!(User {
            name: &form.admin_name,
            email: &form.admin_email,
            password: &form.admin_password,
            role: Role::TenantAdmin,
            tenant_id: tenant.id,
        })
        .await?;

        AuditLog::record(
            &actor,
            "tenant.created",
            "tenant",
            tenant.id,
            json!({ "name": tenant.name, "slug": tenant.slug, "admin_id": admin.id }),
        )
        .await?;

        if let (true, Some(plan_id), Some(days)) = (form.start_trial, form.trial_plan_id, form.trial_days) {
            let plan = Plan::find_or_fail(plan_id).await?;

            actions::start_trial(&actor, &tenant, &plan, days).await?;
        }

        Ok(())
    })
    .await?;

    Ok(Redirect::to("/platform").with("status", "Tenant berhasil dibuat."))
}
