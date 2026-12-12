use app::models::{
    AuditLog, Invoice, Plan, PlatformPayment, Subscription, SubscriptionStatus, Tenant, TenantStatus, User,
};
use laravel::testing::prelude::*;

struct Staff {
    admin: User,
    cashier: User,
}

async fn staff(tenant: &Tenant) -> laravel::Result<Staff> {
    Ok(Staff {
        admin: User::factory().tenant_admin(tenant).create().await?,
        cashier: User::factory().cashier(tenant).create().await?,
    })
}

fn suspend(tenant: &Tenant) -> String {
    format!("/platform/tenants/{}/suspend", tenant.id)
}

fn reactivate(tenant: &Tenant) -> String {
    format!("/platform/tenants/{}/reactivate", tenant.id)
}

fn trial(tenant: &Tenant) -> String {
    format!("/platform/tenants/{}/trial", tenant.id)
}

#[laravel::test]
async fn the_dashboard_shows_where_every_tenant_stands(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;

    let never = Tenant::factory().create().await?;
    let subscribed = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &subscribed)
        .active()
        .create()
        .await?;
    let trialing = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &trialing)
        .create()
        .await?;
    let in_grace = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &in_grace)
        .ended_days_ago(3)
        .create()
        .await?;
    let lapsed = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &lapsed)
        .ended_days_ago(10)
        .create()
        .await?;
    let suspended = Tenant::factory().suspended().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &suspended)
        .active()
        .create()
        .await?;

    let waiting = Invoice::factory().for_(Invoice::tenant, &never).create().await?;
    PlatformPayment::factory()
        .for_(PlatformPayment::invoice, &waiting)
        .for_(PlatformPayment::tenant, &never)
        .create()
        .await?;

    // Newest tenant first: suspended, lapsed, grace, trial, subscribed, never.
    app.get("/platform")
        .acting_as(&super_admin)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("access", 6)
        .equals("access.0.access.state", "suspended")
        .equals("access.1.access.state", "lapsed")
        .equals("access.2.access.state", "grace")
        .equals("access.3.access.state", "active")
        .equals("access.3.access.trialing", true)
        .equals("access.4.access.state", "active")
        .equals("access.4.access.trialing", false)
        .equals("access.5.access.state", "lapsed")
        .equals("access.5.access.plan_name", serde_json::Value::Null)
        .equals("waitingPayments", 1)
        .equals("unpaidInvoices", 1);

    Ok(())
}

#[laravel::test]
async fn the_tenant_page_lists_history_and_invoices(app: Application) -> laravel::Result<()> {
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
        .await?;
    Invoice::factory().for_(Invoice::tenant, &tenant).create().await?;
    Invoice::factory().create().await?;
    Plan::factory().archived().create().await?;
    let active_plans = Plan::query().filter(Plan::is_active.eq(true)).get().await?.len();

    app.get(format!("/platform/tenants/{}", tenant.id))
        .acting_as(&super_admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("platform/tenants/Show")
        .equals("tenant.id", tenant.id)
        .has_count("subscriptions", 2)
        .has_count("invoices", 1)
        .has_count("plans", active_plans)
        .equals("canGrantTrial", false);

    Ok(())
}

#[laravel::test]
async fn suspending_blocks_every_user_and_keeps_the_reason_in_the_audit_trail(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &tenant)
        .active()
        .create()
        .await?;
    let staff = staff(&tenant).await?;

    app.get("/admin").acting_as(&staff.admin).await.assert_ok();
    app.get("/kasir").acting_as(&staff.cashier).await.assert_ok();

    app.post(suspend(&tenant))
        .acting_as(&super_admin)
        .form([("reason", "Chargeback dan akun dipakai bersama")])
        .await
        .assert_redirect_to(format!("/platform/tenants/{}", tenant.id))
        .assert_session_has("status", "Tenant ditangguhkan.");

    assert_eq!(Tenant::find_or_fail(tenant.id).await?.status, TenantStatus::Suspended);

    for (path, user) in [("/admin", &staff.admin), ("/kasir", &staff.cashier)] {
        let page = app.get(path).acting_as(user).await;
        page.assert_forbidden()
            .assert_inertia()
            .component("tenant/Blocked")
            .equals("reason", "suspended");
        page.assert_dont_see("Chargeback");
    }

    let entries = AuditLog::query().get().await?;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].action, "tenant.suspended");
    assert_eq!(entries[0].actor_id, Some(super_admin.id));
    assert_eq!(entries[0].subject_id, tenant.id);
    assert_eq!(entries[0].details["reason"], "Chargeback dan akun dipakai bersama");

    Ok(())
}

#[laravel::test]
async fn suspending_needs_a_reason_and_only_works_on_an_active_tenant(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;

    app.post(suspend(&tenant))
        .acting_as(&super_admin)
        .form([("reason", "")])
        .await
        .assert_invalid(&["reason"]);

    app.post(suspend(&tenant))
        .acting_as(&super_admin)
        .form([("reason", "a".repeat(501))])
        .await
        .assert_invalid(&["reason"]);

    assert_eq!(Tenant::find_or_fail(tenant.id).await?.status, TenantStatus::Active);

    let already = Tenant::factory().suspended().create().await?;

    app.post(suspend(&already))
        .acting_as(&super_admin)
        .form([("reason", "Lagi")])
        .await
        .assert_status(409);

    assert_eq!(AuditLog::query().get().await?.len(), 0);

    Ok(())
}

#[laravel::test]
async fn reactivating_gives_the_tenant_its_access_back(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().suspended().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &tenant)
        .active()
        .create()
        .await?;
    let staff = staff(&tenant).await?;

    app.get("/kasir").acting_as(&staff.cashier).await.assert_forbidden();

    app.post(reactivate(&tenant))
        .acting_as(&super_admin)
        .await
        .assert_redirect_to(format!("/platform/tenants/{}", tenant.id))
        .assert_session_has("status", "Tenant diaktifkan kembali.");

    assert_eq!(Tenant::find_or_fail(tenant.id).await?.status, TenantStatus::Active);
    app.get("/kasir").acting_as(&staff.cashier).await.assert_ok();

    let entries = AuditLog::query().get().await?;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].action, "tenant.reactivated");

    app.post(reactivate(&tenant))
        .acting_as(&super_admin)
        .await
        .assert_status(409);

    Ok(())
}

#[laravel::test]
async fn a_tenant_without_an_open_subscription_can_be_given_a_trial(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &tenant)
        .expired()
        .ended_days_ago(40)
        .create()
        .await?;
    let plan = Plan::factory().create().name("Bisnis").await?;
    let cashier = User::factory().cashier(&tenant).create().await?;

    app.get("/kasir").acting_as(&cashier).await.assert_status(402);

    app.get(format!("/platform/tenants/{}", tenant.id))
        .acting_as(&super_admin)
        .await
        .assert_inertia()
        .equals("canGrantTrial", true);

    app.post(trial(&tenant))
        .acting_as(&super_admin)
        .form([("plan_id", plan.id.to_string()), ("days", "21".to_string())])
        .await
        .assert_redirect_to(format!("/platform/tenants/{}", tenant.id))
        .assert_session_has("status", "Trial dimulai.");

    let started = Subscription::query()
        .filter(Subscription::status.eq(SubscriptionStatus::Trialing))
        .first()
        .await?
        .expect("the trial");
    assert_eq!(started.tenant_id, tenant.id);
    assert_eq!(started.plan_name, "Bisnis");
    assert_eq!(started.ends_at, started.starts_at.plus(21.days()));

    app.get("/kasir").acting_as(&cashier).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_trial_is_refused_for_a_tenant_that_already_has_a_subscription(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &tenant)
        .active()
        .create()
        .await?;
    let plan = Plan::factory().create().await?;

    app.post(trial(&tenant))
        .acting_as(&super_admin)
        .form([("plan_id", plan.id.to_string()), ("days", "14".to_string())])
        .await
        .assert_status(409);

    assert_eq!(Subscription::query().get().await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn a_trial_needs_an_active_plan_and_a_sensible_length(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    let archived = Plan::factory().archived().create().await?;
    let active = Plan::factory().create().await?;

    app.post(trial(&tenant))
        .acting_as(&super_admin)
        .form([("plan_id", archived.id.to_string()), ("days", "14".to_string())])
        .await
        .assert_invalid(&["plan_id"]);

    for days in ["0", "91"] {
        app.post(trial(&tenant))
            .acting_as(&super_admin)
            .form([("plan_id", active.id.to_string()), ("days", days.to_string())])
            .await
            .assert_invalid(&["days"]);
    }

    assert_eq!(Subscription::query().get().await?.len(), 0);

    Ok(())
}

#[laravel::test]
async fn only_the_super_admin_manages_tenants(app: Application) -> laravel::Result<()> {
    let tenant = Tenant::factory().create().await?;
    let staff = staff(&tenant).await?;
    let plan = Plan::factory().create().await?;
    let show = format!("/platform/tenants/{}", tenant.id);

    for user in [&staff.admin, &staff.cashier] {
        app.get(&show).acting_as(user).await.assert_forbidden();

        app.post(suspend(&tenant))
            .acting_as(user)
            .form([("reason", "Diretas")])
            .await
            .assert_forbidden();

        app.post(reactivate(&tenant)).acting_as(user).await.assert_forbidden();

        app.post(trial(&tenant))
            .acting_as(user)
            .form([("plan_id", plan.id.to_string()), ("days", "14".to_string())])
            .await
            .assert_forbidden();
    }

    app.get(&show).await.assert_redirect_to("/login");

    assert_eq!(Tenant::find_or_fail(tenant.id).await?.status, TenantStatus::Active);
    assert_eq!(Subscription::query().get().await?.len(), 0);

    Ok(())
}
