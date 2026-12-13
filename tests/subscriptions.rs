use app::actions;
use app::models::{AuditLog, Plan, Subscription, SubscriptionStatus, Tenant, User};
use laravel::db;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_subscription_keeps_the_plan_as_it_was_when_it_started(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    let plan = Plan::factory()
        .create()
        .name("Starter")
        .price(Decimal::from(99000))
        .await?;

    let trial = actions::start_trial(&super_admin, &tenant, &plan, 14, 0).await?;

    app.put(format!("/platform/plans/{}", plan.id))
        .acting_as(&super_admin)
        .form([
            ("name", "Starter Baru"),
            ("price", "150000"),
            ("max_outlets", "5"),
            ("has_export", "on"),
            ("is_active", "on"),
        ])
        .await
        .assert_redirect_to("/platform/plans");

    let trial = Subscription::find_or_fail(trial.id).await?;
    assert_eq!(trial.plan_name, "Starter");
    assert_eq!(trial.price, Decimal::from(99000));
    assert_eq!(trial.max_outlets, plan.max_outlets);
    assert!(!trial.has_export);

    Ok(())
}

#[laravel::test]
async fn starting_a_trial_is_audited_as_a_platform_action(_app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    let plan = Plan::factory().create().await?;

    let trial = actions::start_trial(&super_admin, &tenant, &plan, 7, 0).await?;

    let entries = AuditLog::query().get().await?;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].action, "subscription.trial_started");
    assert_eq!(entries[0].actor_id, Some(super_admin.id));
    assert_eq!(entries[0].tenant_id, None);
    assert_eq!(entries[0].subject_id, trial.id);
    assert_eq!(entries[0].details["tenant_id"], tenant.id);
    assert_eq!(entries[0].details["days"], 7);

    Ok(())
}

#[laravel::test]
async fn a_tenant_has_only_one_open_subscription(_app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    let plan = Plan::factory().create().await?;

    actions::start_trial(&super_admin, &tenant, &plan, 14, 0).await?;

    let second: laravel::Result<()> = db::transaction(async |_| {
        actions::start_trial(&super_admin, &tenant, &plan, 14, 0).await?;

        Ok(())
    })
    .await;

    assert!(second.is_err());
    assert_eq!(Subscription::query().get().await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn a_finished_subscription_does_not_block_a_new_one(_app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    let plan = Plan::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &tenant)
        .expired()
        .create()
        .await?;

    let trial = actions::start_trial(&super_admin, &tenant, &plan, 14, 0).await?;

    assert_eq!(trial.status, SubscriptionStatus::Trialing);
    assert_eq!(Subscription::query().get().await?.len(), 2);

    Ok(())
}

#[laravel::test]
async fn the_platform_dashboard_shows_the_tenants_subscription_state(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &tenant)
        .expired()
        .create()
        .await?;
    Subscription::factory()
        .for_(Subscription::tenant, &tenant)
        .active()
        .create()
        .plan_name("Bisnis")
        .await?;

    app.get("/platform")
        .acting_as(&super_admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("platform/Dashboard")
        .has_count("access", 1)
        .equals("access.0.tenant_id", tenant.id)
        .equals("access.0.access.state", "active")
        .equals("access.0.access.plan_name", "Bisnis")
        .equals("access.0.access.trialing", false);

    Ok(())
}
