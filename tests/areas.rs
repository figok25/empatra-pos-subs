use app::models::{Subscription, Tenant, User};
use laravel::testing::prelude::*;

struct Users {
    super_admin: User,
    admin: User,
    cashier: User,
}

async fn users() -> laravel::Result<Users> {
    let tenant = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &tenant)
        .create()
        .await?;

    Ok(Users {
        super_admin: User::factory().create().await?,
        admin: User::factory().tenant_admin(&tenant).create().await?,
        cashier: User::factory().cashier(&tenant).create().await?,
    })
}

#[laravel::test]
async fn guests_are_sent_to_login_from_every_area(app: Application) {
    for path in ["/platform", "/admin", "/kasir"] {
        app.get(path).await.assert_redirect_to("/login");
    }
}

#[laravel::test]
async fn the_dashboard_sends_each_role_to_its_own_area(app: Application) -> laravel::Result<()> {
    let users = users().await?;

    app.get("/dashboard")
        .acting_as(&users.super_admin)
        .await
        .assert_redirect_to("/platform");
    app.get("/dashboard")
        .acting_as(&users.admin)
        .await
        .assert_redirect_to("/admin");
    app.get("/dashboard")
        .acting_as(&users.cashier)
        .await
        .assert_redirect_to("/kasir");

    Ok(())
}

#[laravel::test]
async fn a_super_admin_only_enters_the_platform(app: Application) -> laravel::Result<()> {
    let users = users().await?;
    let user = &users.super_admin;

    app.get("/platform").acting_as(user).await.assert_ok();
    app.get("/admin").acting_as(user).await.assert_forbidden();
    app.get("/kasir").acting_as(user).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn a_tenant_admin_enters_the_admin_and_cashier_areas(app: Application) -> laravel::Result<()> {
    let users = users().await?;
    let user = &users.admin;

    app.get("/platform").acting_as(user).await.assert_forbidden();
    app.get("/admin").acting_as(user).await.assert_ok();
    app.get("/kasir").acting_as(user).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_cashier_only_enters_the_cashier_area(app: Application) -> laravel::Result<()> {
    let users = users().await?;
    let user = &users.cashier;

    app.get("/platform").acting_as(user).await.assert_forbidden();
    app.get("/admin").acting_as(user).await.assert_forbidden();
    app.get("/kasir").acting_as(user).await.assert_ok();

    Ok(())
}
