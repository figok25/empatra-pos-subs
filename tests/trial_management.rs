use app::actions::{self};
use app::models::{AuditLog, Plan, Subscription, SubscriptionStatus, Tenant, TenantAccess, User};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

fn in_days(days: i32) -> Timestamp {
    laravel::now().plus(days.days()).into()
}

fn days_ago(days: i32) -> Timestamp {
    laravel::now().minus(days.days()).into()
}

async fn subscriptions_of(tenant: &Tenant) -> laravel::Result<Vec<Subscription>> {
    Subscription::query()
        .filter(Subscription::tenant_id.eq(tenant.id))
        .get()
        .await
}

#[laravel::test]
async fn a_trial_can_start_in_the_past_and_runs_from_that_day(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    let plan = Plan::factory().create().await?;

    app.post(format!("/platform/tenants/{}/trial", tenant.id))
        .acting_as(&super_admin)
        .form([
            ("plan_id", plan.id.to_string()),
            ("days", "14".to_string()),
            ("started_days_ago", "5".to_string()),
        ])
        .await
        .assert_redirect();

    let trial = &subscriptions_of(&tenant).await?[0];
    assert!(trial.starts_at < days_ago(4) && trial.starts_at > days_ago(6));
    assert!(trial.ends_at > in_days(8) && trial.ends_at < in_days(10));

    let entries = AuditLog::query().get().await?;
    assert_eq!(entries[0].action, "subscription.trial_started");
    assert_eq!(entries[0].details["started_days_ago"], 5);

    Ok(())
}

#[laravel::test]
async fn a_trial_that_would_already_be_over_is_refused(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    let plan = Plan::factory().create().await?;

    app.post(format!("/platform/tenants/{}/trial", tenant.id))
        .acting_as(&super_admin)
        .form([
            ("plan_id", plan.id.to_string()),
            ("days", "3".to_string()),
            ("started_days_ago", "10".to_string()),
        ])
        .await
        .assert_invalid(&["days"]);

    assert!(subscriptions_of(&tenant).await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn a_trial_cannot_start_more_than_thirty_days_back(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    let plan = Plan::factory().create().await?;

    for started in ["31", "-1"] {
        app.post(format!("/platform/tenants/{}/trial", tenant.id))
            .acting_as(&super_admin)
            .form([
                ("plan_id", plan.id.to_string()),
                ("days", "90".to_string()),
                ("started_days_ago", started.to_string()),
            ])
            .await
            .assert_invalid(&["started_days_ago"]);
    }

    assert!(subscriptions_of(&tenant).await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn extending_adds_days_to_the_running_trial(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &tenant)
        .create()
        .await?;

    app.post(format!("/platform/tenants/{}/trial/extension", tenant.id))
        .acting_as(&super_admin)
        .form([("days", "7")])
        .await
        .assert_redirect_to(format!("/platform/tenants/{}", tenant.id))
        .assert_session_has("status", "Trial diperpanjang.");

    let trial = &subscriptions_of(&tenant).await?[0];
    assert!(trial.ends_at > in_days(20) && trial.ends_at < in_days(22));

    let entries = AuditLog::query().get().await?;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].action, "subscription.trial_extended");
    assert_eq!(entries[0].details["tenant_id"], tenant.id);
    assert_eq!(entries[0].details["days"], 7);

    Ok(())
}

#[laravel::test]
async fn extending_a_trial_that_ran_out_counts_from_now(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &tenant)
        .ended_days_ago(3)
        .create()
        .await?;

    app.post(format!("/platform/tenants/{}/trial/extension", tenant.id))
        .acting_as(&super_admin)
        .form([("days", "7")])
        .await
        .assert_redirect();

    let trial = &subscriptions_of(&tenant).await?[0];
    assert!(trial.ends_at > in_days(6) && trial.ends_at < in_days(8));
    assert!(matches!(
        TenantAccess::of(&tenant).await?,
        TenantAccess::Active { trialing: true, .. }
    ));

    Ok(())
}

#[laravel::test]
async fn only_a_running_trial_can_be_extended_or_ended(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let paying = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &paying)
        .active()
        .create()
        .await?;
    let nothing = Tenant::factory().create().await?;

    for tenant in [&paying, &nothing] {
        app.post(format!("/platform/tenants/{}/trial/extension", tenant.id))
            .acting_as(&super_admin)
            .form([("days", "7")])
            .await
            .assert_status(409);
        app.delete(format!("/platform/tenants/{}/trial", tenant.id))
            .acting_as(&super_admin)
            .await
            .assert_status(409);
    }

    let subscription = &subscriptions_of(&paying).await?[0];
    assert_eq!(subscription.status, SubscriptionStatus::Active);
    assert_eq!(AuditLog::query().get().await?.len(), 0);

    Ok(())
}

#[laravel::test]
async fn an_extension_needs_between_one_and_ninety_days(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &tenant)
        .create()
        .await?;

    for days in ["0", "91", ""] {
        app.post(format!("/platform/tenants/{}/trial/extension", tenant.id))
            .acting_as(&super_admin)
            .form([("days", days)])
            .await
            .assert_invalid(&["days"]);
    }

    Ok(())
}

#[laravel::test]
async fn ending_a_trial_stops_access_at_once(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &tenant)
        .create()
        .await?;

    app.delete(format!("/platform/tenants/{}/trial", tenant.id))
        .acting_as(&super_admin)
        .await
        .assert_redirect_to(format!("/platform/tenants/{}", tenant.id))
        .assert_session_has("status", "Trial diakhiri.");

    let trial = &subscriptions_of(&tenant).await?[0];
    assert_eq!(trial.status, SubscriptionStatus::Canceled);
    assert!(!trial.ends_at.is_future());
    assert!(matches!(TenantAccess::of(&tenant).await?, TenantAccess::Lapsed { .. }));

    let entries = AuditLog::query().get().await?;
    assert_eq!(entries[0].action, "subscription.trial_ended");
    assert_eq!(entries[0].details["tenant_id"], tenant.id);

    Ok(())
}

#[laravel::test]
async fn after_ending_a_trial_the_tenant_can_be_given_a_new_one(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    let plan = Plan::factory().create().price(Decimal::from(99000)).await?;
    Subscription::factory()
        .for_(Subscription::tenant, &tenant)
        .create()
        .await?;

    app.delete(format!("/platform/tenants/{}/trial", tenant.id))
        .acting_as(&super_admin)
        .await
        .assert_redirect();
    app.post(format!("/platform/tenants/{}/trial", tenant.id))
        .acting_as(&super_admin)
        .form([("plan_id", plan.id.to_string()), ("days", "14".to_string())])
        .await
        .assert_redirect();

    assert_eq!(subscriptions_of(&tenant).await?.len(), 2);

    Ok(())
}

#[laravel::test]
async fn only_the_super_admin_manages_trials(app: Application) -> laravel::Result<()> {
    let tenant = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &tenant)
        .create()
        .await?;
    let admin = User::factory().tenant_admin(&tenant).create().await?;
    let base = format!("/platform/tenants/{}/trial", tenant.id);

    app.delete(&base).await.assert_redirect_to("/login");
    app.post(format!("{base}/extension"))
        .form([("days", "7")])
        .await
        .assert_redirect_to("/login");

    app.delete(&base).acting_as(&admin).await.assert_forbidden();
    app.post(format!("{base}/extension"))
        .acting_as(&admin)
        .form([("days", "7")])
        .await
        .assert_forbidden();

    let trial = &subscriptions_of(&tenant).await?[0];
    assert_eq!(trial.status, SubscriptionStatus::Trialing);

    Ok(())
}

#[laravel::test]
async fn starting_a_trial_through_the_action_still_starts_now(_app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    let plan = Plan::factory().create().await?;

    let trial = actions::start_trial(&super_admin, &tenant, &plan, 14, 0).await?;

    assert!(trial.starts_at > days_ago(1) && trial.ends_at > in_days(13));

    Ok(())
}
