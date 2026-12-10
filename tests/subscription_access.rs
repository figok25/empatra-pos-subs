use app::models::{Subscription, SubscriptionStatus, Tenant, User};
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

#[laravel::test]
async fn a_tenant_inside_its_period_works_normally(app: Application) -> laravel::Result<()> {
    let tenant = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &tenant)
        .create()
        .await?;
    let staff = staff(&tenant).await?;

    app.get("/kasir").acting_as(&staff.cashier).await.assert_ok();

    app.get("/admin")
        .acting_as(&staff.admin)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("access.state", "active")
        .equals("access.trialing", true);

    Ok(())
}

#[laravel::test]
async fn a_tenant_keeps_full_access_during_the_grace_period(app: Application) -> laravel::Result<()> {
    let tenant = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &tenant)
        .ended_days_ago(3)
        .create()
        .await?;
    let staff = staff(&tenant).await?;

    app.get("/kasir").acting_as(&staff.cashier).await.assert_ok();

    app.get("/admin")
        .acting_as(&staff.admin)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("access.state", "grace");

    Ok(())
}

#[laravel::test]
async fn after_the_grace_period_the_cashier_stops_but_the_admin_can_still_sign_in(
    app: Application,
) -> laravel::Result<()> {
    let tenant = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &tenant)
        .expired()
        .ended_days_ago(8)
        .create()
        .await?;
    let staff = staff(&tenant).await?;

    app.get("/kasir")
        .acting_as(&staff.cashier)
        .await
        .assert_status(402)
        .assert_inertia()
        .component("tenant/Blocked")
        .equals("reason", "lapsed");

    app.get("/admin")
        .acting_as(&staff.admin)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("access.state", "lapsed");

    Ok(())
}

#[laravel::test]
async fn a_tenant_without_a_subscription_has_no_operational_access(app: Application) -> laravel::Result<()> {
    let tenant = Tenant::factory().create().await?;
    let staff = staff(&tenant).await?;

    app.get("/kasir").acting_as(&staff.cashier).await.assert_status(402);
    app.get("/admin").acting_as(&staff.admin).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_canceled_subscription_gives_no_grace_period(app: Application) -> laravel::Result<()> {
    let tenant = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &tenant)
        .state(|subscription, _| subscription.status(SubscriptionStatus::Canceled))
        .ended_days_ago(1)
        .create()
        .await?;
    let staff = staff(&tenant).await?;

    app.get("/kasir").acting_as(&staff.cashier).await.assert_status(402);

    Ok(())
}

#[laravel::test]
async fn another_tenants_subscription_gives_no_access(app: Application) -> laravel::Result<()> {
    let subscribed = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &subscribed)
        .active()
        .create()
        .await?;
    let other = Tenant::factory().create().await?;
    let staff = staff(&other).await?;

    app.get("/kasir").acting_as(&staff.cashier).await.assert_status(402);

    Ok(())
}

#[laravel::test]
async fn a_suspended_tenant_is_blocked_everywhere_even_with_a_valid_subscription(
    app: Application,
) -> laravel::Result<()> {
    let tenant = Tenant::factory().suspended().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &tenant)
        .active()
        .create()
        .await?;
    let staff = staff(&tenant).await?;

    for (path, user) in [("/admin", &staff.admin), ("/kasir", &staff.cashier)] {
        app.get(path)
            .acting_as(user)
            .await
            .assert_forbidden()
            .assert_inertia()
            .component("tenant/Blocked")
            .equals("reason", "suspended");
    }

    Ok(())
}

#[laravel::test]
async fn a_blocked_user_can_still_sign_out(app: Application) -> laravel::Result<()> {
    let tenant = Tenant::factory().suspended().create().await?;
    let staff = staff(&tenant).await?;

    app.post("/logout")
        .acting_as(&staff.admin)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn api_clients_get_json_instead_of_the_blocked_page(app: Application) -> laravel::Result<()> {
    let tenant = Tenant::factory().suspended().create().await?;
    let staff = staff(&tenant).await?;

    app.get("/admin")
        .header("accept", "application/json")
        .acting_as(&staff.admin)
        .await
        .assert_forbidden()
        .assert_json_path(
            "message",
            "Akun usaha ini sedang ditangguhkan. Hubungi Empatra untuk bantuan.",
        );

    Ok(())
}
