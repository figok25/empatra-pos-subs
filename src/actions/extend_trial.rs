use laravel::errors::Status;
use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use crate::models::{AuditLog, Subscription, SubscriptionStatus, Tenant, User};

#[derive(Debug, thiserror::Error, Status)]
pub enum TrialError {
    #[error("Tenant ini tidak sedang menjalani trial.")]
    #[status(409)]
    NoTrial,
}

/// The tenant's running trial, if it has one. A tenant has at most one open subscription, so there is no choice.
async fn running_trial(tenant: &Tenant) -> laravel::Result<Subscription> {
    Subscription::query()
        .filter(Subscription::tenant_id.eq(tenant.id) & Subscription::status.eq(SubscriptionStatus::Trialing))
        .first()
        .await?
        .ok_or_else(|| TrialError::NoTrial.into())
}

/// Adds `days` to a running trial. A trial whose end date has passed (the nightly job has not marked it yet) is
/// extended from now, so the extension always gives the tenant `days` of real time.
pub async fn extend_trial(actor: &User, tenant: &Tenant, days: i32) -> laravel::Result<Subscription> {
    let mut trial = running_trial(tenant).await?;
    let previous = trial.ends_at;
    let base = if previous.is_future() {
        previous
    } else {
        laravel::now().into()
    };

    update!(trial {
        ends_at: base.plus(days.days())
    })
    .await?;

    AuditLog::record(
        actor,
        "subscription.trial_extended",
        "subscription",
        trial.id,
        json!({
            "tenant_id": tenant.id,
            "days": days,
            "previous_ends_at": previous,
            "ends_at": trial.ends_at,
        }),
    )
    .await?;

    Ok(trial)
}

/// Ends a running trial now. It becomes `canceled`, which gives no grace period (D17): the tenant's cashier
/// stops at once, and the tenant can still sign in to pay.
pub async fn end_trial(actor: &User, tenant: &Tenant) -> laravel::Result<Subscription> {
    let mut trial = running_trial(tenant).await?;
    let previous = trial.ends_at;

    update!(trial {
        status: SubscriptionStatus::Canceled,
        ends_at: laravel::now()
    })
    .await?;

    AuditLog::record(
        actor,
        "subscription.trial_ended",
        "subscription",
        trial.id,
        json!({ "tenant_id": tenant.id, "previous_ends_at": previous }),
    )
    .await?;

    Ok(trial)
}
