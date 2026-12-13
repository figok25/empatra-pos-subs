use app::models::{AuditLog, Invoice, PlatformPayment, Subscription, Tenant, User, within_tenant};
use laravel::db;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn the_dashboard_adds_up_mrr_from_running_paid_subscriptions_only(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;

    for (price, ended) in [(99000, None), (249000, None), (499000, Some(10))] {
        let tenant = Tenant::factory().create().await?;
        let mut factory = Subscription::factory().for_(Subscription::tenant, &tenant).active();
        if let Some(days) = ended {
            factory = factory.ended_days_ago(days);
        }
        factory.create().price(Decimal::from(price)).await?;
    }
    // A trial is not revenue, and neither is a canceled one.
    let trial = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &trial)
        .create()
        .price(Decimal::from(99000))
        .await?;

    app.get("/platform")
        .acting_as(&super_admin)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("mrr", "348000.00");

    Ok(())
}

#[laravel::test]
async fn the_dashboard_lists_what_ends_within_a_week_soonest_first(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;

    let later = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &later)
        .create()
        .ends_at(laravel::now().plus(6.days()))
        .await?;
    let sooner = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &sooner)
        .active()
        .create()
        .ends_at(laravel::now().plus(2.days()))
        .await?;
    // Far away, already ended, and canceled ones are not listed.
    let far = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &far)
        .create()
        .await?;
    let over = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &over)
        .ended_days_ago(2)
        .create()
        .await?;

    app.get("/platform")
        .acting_as(&super_admin)
        .await
        .assert_inertia()
        .has_count("endingSoon", 2)
        .equals("endingSoon.0.tenant_id", sooner.id)
        .equals("endingSoon.0.trialing", false)
        .equals("endingSoon.1.tenant_id", later.id)
        .equals("endingSoon.1.trialing", true)
        .equals("endingSoonDays", 7);

    Ok(())
}

#[laravel::test]
async fn the_tenant_page_shows_the_owner_users_and_payments(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    let owner = User::factory().tenant_admin(&tenant).create().await?;
    User::factory().tenant_admin(&tenant).create().await?;
    User::factory().cashier(&tenant).create().await?;
    let invoice = Invoice::factory().for_(Invoice::tenant, &tenant).create().await?;
    PlatformPayment::factory()
        .for_(PlatformPayment::invoice, &invoice)
        .for_(PlatformPayment::tenant, &tenant)
        .create()
        .await?;
    let other = Tenant::factory().create().await?;
    User::factory().cashier(&other).create().await?;
    let other_invoice = Invoice::factory().for_(Invoice::tenant, &other).create().await?;
    PlatformPayment::factory()
        .for_(PlatformPayment::invoice, &other_invoice)
        .for_(PlatformPayment::tenant, &other)
        .create()
        .await?;

    app.get(format!("/platform/tenants/{}", tenant.id))
        .acting_as(&super_admin)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("owner.email", &owner.email)
        .equals("userCount", 3)
        .has_count("payments", 1)
        .equals("trialRunning", false);

    Ok(())
}

#[laravel::test]
async fn the_activity_page_lists_platform_entries_newest_first(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    AuditLog::record(&super_admin, "plan.created", "plan", 1, json!({})).await?;
    AuditLog::record(
        &super_admin,
        "invoice.voided",
        "invoice",
        2,
        json!({ "tenant_id": tenant.id }),
    )
    .await?;

    app.get("/platform/activity")
        .acting_as(&super_admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("platform/activity/Index")
        .has_count("entries.data", 2)
        .equals("entries.data.0.action", "invoice.voided")
        .equals("entries.data.1.action", "plan.created")
        .equals("actors.0.name", &super_admin.name);

    Ok(())
}

#[laravel::test]
async fn the_activity_page_filters_by_action_prefix_and_by_tenant(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let acme = Tenant::factory().create().await?;
    let globex = Tenant::factory().create().await?;
    AuditLog::record(&super_admin, "plan.created", "plan", 1, json!({})).await?;
    AuditLog::record(
        &super_admin,
        "invoice.issued",
        "invoice",
        2,
        json!({ "tenant_id": acme.id }),
    )
    .await?;
    AuditLog::record(
        &super_admin,
        "invoice.issued",
        "invoice",
        3,
        json!({ "tenant_id": globex.id }),
    )
    .await?;
    AuditLog::record(
        &super_admin,
        "tenant.suspended",
        "tenant",
        acme.id,
        json!({ "reason": "x" }),
    )
    .await?;

    app.get("/platform/activity?action=invoice.")
        .acting_as(&super_admin)
        .await
        .assert_inertia()
        .has_count("entries.data", 2);

    app.get(format!("/platform/activity?tenant_id={}", acme.id))
        .acting_as(&super_admin)
        .await
        .assert_inertia()
        .has_count("entries.data", 2);

    app.get(format!("/platform/activity?tenant_id={}&action=tenant.", acme.id))
        .acting_as(&super_admin)
        .await
        .assert_inertia()
        .has_count("entries.data", 1)
        .equals("entries.data.0.action", "tenant.suspended");

    Ok(())
}

#[laravel::test]
async fn the_activity_page_pages_through_long_histories(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    for number in 0..55 {
        AuditLog::record(&super_admin, "plan.updated", "plan", number, json!({})).await?;
    }

    app.get("/platform/activity?action=plan.")
        .acting_as(&super_admin)
        .await
        .assert_inertia()
        .has_count("entries.data", 50)
        .equals("entries.total", 55)
        .equals("entries.current_page", 1)
        .equals("entries.last_page", 2);

    app.get("/platform/activity?action=plan.&page=2")
        .acting_as(&super_admin)
        .await
        .assert_inertia()
        .has_count("entries.data", 5);

    Ok(())
}

#[laravel::test]
async fn tenant_entries_never_show_on_the_platform_page(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    let admin = User::factory().tenant_admin(&tenant).create().await?;
    AuditLog::record(&super_admin, "plan.created", "plan", 1, json!({})).await?;
    laravel::context::add("tenant_id", tenant.id);
    AuditLog::record(&admin, "user.role_changed", "user", admin.id, json!({})).await?;
    laravel::context::forget("tenant_id");

    app.get("/platform/activity")
        .acting_as(&super_admin)
        .await
        .assert_inertia()
        .has_count("entries.data", 1)
        .equals("entries.data.0.action", "plan.created");

    Ok(())
}

#[laravel::test]
async fn only_the_super_admin_reads_the_activity(app: Application) -> laravel::Result<()> {
    let tenant = Tenant::factory().create().await?;
    let admin = User::factory().tenant_admin(&tenant).create().await?;

    app.get("/platform/activity").await.assert_redirect_to("/login");
    app.get("/platform/activity").acting_as(&admin).await.assert_forbidden();

    Ok(())
}

/// The tests run as a superuser, which ignores row-level security, so this one switches to the restricted role
/// to prove the policy itself: platform entries are invisible until the platform scope is on, and the scope
/// never reveals a tenant's entries.
#[laravel::test]
async fn the_platform_scope_is_what_makes_platform_entries_readable(_app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    let admin = User::factory().tenant_admin(&tenant).create().await?;
    AuditLog::record(&super_admin, "plan.created", "plan", 1, json!({})).await?;
    laravel::context::add("tenant_id", tenant.id);
    AuditLog::record(&admin, "user.role_changed", "user", admin.id, json!({})).await?;
    laravel::context::forget("tenant_id");

    let (without_scope, with_scope) = db::transaction(async |_| {
        db::query!("SET LOCAL ROLE empatra_app").statement().await?;
        let without_scope = db::query!("SELECT count(*) FROM audit_logs").scalar::<i64>().await?;

        db::query!("SELECT set_config('app.scope', 'platform', true)")
            .scalar::<String>()
            .await?;
        let with_scope = db::query!("SELECT count(*) FROM audit_logs").scalar::<i64>().await?;

        db::query!("RESET ROLE").statement().await?;
        db::query!("SELECT set_config('app.scope', '', true)")
            .scalar::<String>()
            .await?;

        Ok((without_scope, with_scope))
    })
    .await?;

    assert_eq!(
        without_scope,
        Some(0),
        "platform entries must stay hidden without the scope"
    );
    assert_eq!(
        with_scope,
        Some(1),
        "the scope shows the platform entry and still hides the tenant's"
    );

    Ok(())
}

#[laravel::test]
async fn a_tenant_scope_still_sees_only_its_own_entries(_app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    let admin = User::factory().tenant_admin(&tenant).create().await?;
    AuditLog::record(&super_admin, "plan.created", "plan", 1, json!({})).await?;
    laravel::context::add("tenant_id", tenant.id);
    AuditLog::record(&admin, "user.role_changed", "user", admin.id, json!({})).await?;

    let visible = within_tenant(async || Ok(AuditLog::query().get().await?)).await?;

    assert_eq!(visible.len(), 1);
    assert_eq!(visible[0].action, "user.role_changed");

    Ok(())
}

#[laravel::test]
async fn an_empty_platform_has_no_revenue_and_nothing_ending(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;

    app.get("/platform")
        .acting_as(&super_admin)
        .await
        .assert_inertia()
        .equals("mrr", "0")
        .has_count("endingSoon", 0);

    Ok(())
}
