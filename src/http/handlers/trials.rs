//! Starting and ending a tenant's trial by hand (blueprint 5.3). Lengthening one is `trial_extensions`.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};

use crate::actions;
use crate::http::handlers::tenants::redirect_to_tenant;
use crate::models::{AreaPolicy, Plan, Subscription, SubscriptionStatus, Tenant, User};

#[laravel::input]
pub struct GrantTrial {
    #[validate(required.message(":Attribute wajib diisi."), exists(Plan::id, filter = Plan::is_active.eq(true)).message(":Attribute yang dipilih tidak valid."), invalid = ":Attribute tidak valid.", label = "paket")]
    plan_id: u64,
    #[validate(required.message(":Attribute wajib diisi."), min_value(1).message(":Attribute minimal :min."), max_value(90).message(":Attribute maksimal :max."), invalid = ":Attribute tidak valid.", label = "lama")]
    days: i32,
    /// How many days ago the trial began, for a tenant that really started earlier. Never in the future.
    #[serde(default)]
    #[validate(min_value(0).message(":Attribute minimal :min."), max_value(30).message(":Attribute maksimal :max."), invalid = ":Attribute tidak valid.", label = "tanggal mulai")]
    started_days_ago: i32,
}

impl ValidatesRequest for GrantTrial {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(AreaPolicy::platform, ()).await
    }
}

/// Gives a tenant that has no open subscription a trial, for example one created without a trial. A tenant that
/// already has an open subscription must pay for a new period instead.
pub async fn store(
    actor: Authenticated<User>,
    tenant: Tenant,
    Valid(form): Valid<GrantTrial>,
) -> laravel::Result<Redirect> {
    let open = Subscription::query()
        .filter(Subscription::tenant_id.eq(tenant.id))
        .filter(
            Subscription::status.eq(SubscriptionStatus::Trialing) | Subscription::status.eq(SubscriptionStatus::Active),
        )
        .first()
        .await?;
    laravel::abort_unless(open.is_none(), 409)?;

    let plan = Plan::find_or_fail(form.plan_id).await?;

    if form.days <= form.started_days_ago {
        invalid!(days => "Trial dengan tanggal mulai itu sudah berakhir. Tambah lamanya atau pilih tanggal mulai yang lebih baru.");
    }

    db::transaction(async |_| {
        actions::start_trial(&actor, &tenant, &plan, form.days, form.started_days_ago).await?;

        Ok(())
    })
    .await?;

    Ok(redirect_to_tenant(&tenant, "Trial dimulai."))
}

/// Ends the running trial now. The tenant's cashier stops at once; the tenant can still sign in to pay.
pub async fn destroy(actor: Authenticated<User>, tenant: Tenant) -> laravel::Result<Redirect> {
    actor.authorize(AreaPolicy::platform, ()).await?;

    db::transaction(async |_| actions::end_trial(&actor, &tenant).await).await?;

    Ok(redirect_to_tenant(&tenant, "Trial diakhiri."))
}
