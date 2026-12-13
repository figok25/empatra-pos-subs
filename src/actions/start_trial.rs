use laravel::errors::Status;
use laravel::model::create;
use laravel::prelude::*;
use serde_json::json;

use crate::models::{AuditLog, Plan, Subscription, SubscriptionStatus, Tenant, User};

#[derive(Debug, thiserror::Error, Status)]
pub enum StartTrialError {
    #[error(
        "Trial dengan tanggal mulai itu sudah berakhir. Perpanjang lamanya atau pilih tanggal mulai yang lebih baru."
    )]
    #[status(422)]
    AlreadyEnded,
}

/// Starts a trial of `plan` for `tenant`, `days` long. It may start up to 30 days in the past
/// (`started_days_ago`) for a tenant that really began earlier, but it must still be running. Call it inside the
/// transaction that creates or changes the tenant.
pub async fn start_trial(
    actor: &User,
    tenant: &Tenant,
    plan: &Plan,
    days: i32,
    started_days_ago: i32,
) -> laravel::Result<Subscription> {
    let starts_at = laravel::now().minus(started_days_ago.days());
    let ends_at = starts_at.plus(days.days());
    if !ends_at.is_future() {
        return Err(StartTrialError::AlreadyEnded.into());
    }

    let subscription = create!(Subscription {
        tenant_id: tenant.id,
        plan_id: plan.id,
        status: SubscriptionStatus::Trialing,
        plan_name: &plan.name,
        price: &plan.price,
        max_outlets: plan.max_outlets,
        max_users: plan.max_users,
        max_products: plan.max_products,
        has_members: plan.has_members,
        has_export: plan.has_export,
        has_accounting_reports: plan.has_accounting_reports,
        starts_at,
        ends_at,
    })
    .await?;

    AuditLog::record(
        actor,
        "subscription.trial_started",
        "subscription",
        subscription.id,
        json!({
            "tenant_id": tenant.id,
            "plan_id": plan.id,
            "plan_name": plan.name,
            "days": days,
            "started_days_ago": started_days_ago,
            "ends_at": subscription.ends_at,
        }),
    )
    .await?;

    Ok(subscription)
}
