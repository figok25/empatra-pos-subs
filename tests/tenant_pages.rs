use app::models::{Subscription, Tenant, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_admin_panel_shows_the_tenant_and_the_admin(app: Application) -> laravel::Result<()> {
    let tenant = Tenant::factory().create().await?;
    let admin = User::factory().tenant_admin(&tenant).create().await?;

    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/Dashboard")
        .equals("tenant", tenant.name.as_str())
        .equals("name", admin.name.as_str());

    Ok(())
}

#[laravel::test]
async fn the_cashier_panel_shows_the_tenant_and_the_cashier(app: Application) -> laravel::Result<()> {
    let tenant = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &tenant)
        .create()
        .await?;
    let cashier = User::factory().cashier(&tenant).create().await?;

    app.get("/kasir")
        .acting_as(&cashier)
        .await
        .assert_ok()
        .assert_inertia()
        .component("cashier/Home")
        .equals("tenant", tenant.name.as_str())
        .equals("role", "cashier");

    Ok(())
}

#[laravel::test]
async fn an_admin_can_sell_from_the_cashier_panel(app: Application) -> laravel::Result<()> {
    let tenant = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &tenant)
        .create()
        .await?;
    let admin = User::factory().tenant_admin(&tenant).create().await?;

    app.get("/kasir")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("cashier/Home")
        .equals("role", "tenant_admin");

    Ok(())
}
