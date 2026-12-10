use app::models::{Subscription, Tenant, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn each_user_gets_the_tenant_of_their_own_account(app: Application) -> laravel::Result<()> {
    let acme = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &acme)
        .create()
        .await?;
    let globex = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &globex)
        .create()
        .await?;
    let admin = User::factory().tenant_admin(&acme).create().await?;
    let cashier = User::factory().cashier(&globex).create().await?;

    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("tenantId", acme.id);

    app.get("/kasir")
        .acting_as(&cashier)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("tenantId", globex.id);

    Ok(())
}

#[laravel::test]
async fn the_tenant_never_comes_from_the_request(app: Application) -> laravel::Result<()> {
    let acme = Tenant::factory().create().await?;
    let globex = Tenant::factory().create().await?;
    let admin = User::factory().tenant_admin(&acme).create().await?;

    let spoofed = format!("/admin?tenant_id={0}&tenantId={0}&tenant={0}", globex.id);

    app.get(spoofed)
        .acting_as(&admin)
        .header("x-tenant-id", globex.id.to_string())
        .await
        .assert_ok()
        .assert_inertia()
        .equals("tenantId", acme.id);

    Ok(())
}
