use app::models::{AuditLog, Role, Tenant, User};
use laravel::testing::prelude::*;

const NEW_TENANT: [(&str, &str); 6] = [
    ("name", "Toko Maju"),
    ("slug", "toko-maju"),
    ("admin_name", "Budi"),
    ("admin_email", "budi@tokomaju.test"),
    ("admin_password", "password123"),
    ("admin_password_confirmation", "password123"),
];

#[laravel::test]
async fn the_super_admin_sees_the_new_tenant_form(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;

    app.get("/platform/tenants/create")
        .acting_as(&super_admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("platform/tenants/Create");

    Ok(())
}

#[laravel::test]
async fn creating_a_tenant_also_creates_its_admin_and_an_audit_entry(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;

    app.post("/platform/tenants")
        .acting_as(&super_admin)
        .form(NEW_TENANT)
        .await
        .assert_redirect_to("/platform")
        .assert_session_has("status", "Tenant berhasil dibuat.");

    let tenants = Tenant::query().filter(Tenant::slug.eq("toko-maju")).get().await?;
    assert_eq!(tenants.len(), 1);
    assert_eq!(tenants[0].name, "Toko Maju");

    let admins = User::query().filter(User::email.eq("budi@tokomaju.test")).get().await?;
    assert_eq!(admins.len(), 1);
    assert_eq!(admins[0].role, Role::TenantAdmin);
    assert_eq!(admins[0].tenant_id, Some(tenants[0].id));

    let entries = AuditLog::query().get().await?;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].action, "tenant.created");
    assert_eq!(entries[0].actor_id, Some(super_admin.id));
    assert_eq!(entries[0].tenant_id, None);
    assert_eq!(entries[0].subject_id, tenants[0].id);
    assert_eq!(entries[0].details["slug"], "toko-maju");

    Ok(())
}

#[laravel::test]
async fn the_new_admin_can_log_in_to_their_own_area(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;

    app.post("/platform/tenants")
        .acting_as(&super_admin)
        .form(NEW_TENANT)
        .await
        .assert_redirect_to("/platform");

    let login = app
        .post("/login")
        .form([("email", "budi@tokomaju.test"), ("password", "password123")])
        .await;
    login.assert_redirect_to("/dashboard");

    app.get("/dashboard")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/admin");

    Ok(())
}

#[laravel::test]
async fn a_taken_slug_or_email_is_refused(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    Tenant::factory().create().slug("toko-maju").await?;
    User::factory().create().email("budi@tokomaju.test").await?;

    app.post("/platform/tenants")
        .acting_as(&super_admin)
        .form(NEW_TENANT)
        .await
        .assert_invalid(&["slug", "admin_email"]);

    assert_eq!(Tenant::query().get().await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn a_malformed_slug_or_password_is_refused(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;

    app.post("/platform/tenants")
        .acting_as(&super_admin)
        .form([
            ("name", "Toko Maju"),
            ("slug", "Bad Slug!"),
            ("admin_name", "Budi"),
            ("admin_email", "budi@tokomaju.test"),
            ("admin_password", "password123"),
            ("admin_password_confirmation", "something-else"),
        ])
        .await
        .assert_invalid(&["slug", "admin_password"]);

    assert_eq!(Tenant::query().get().await?.len(), 0);

    Ok(())
}

#[laravel::test]
async fn only_the_super_admin_can_create_tenants(app: Application) -> laravel::Result<()> {
    let tenant = Tenant::factory().create().await?;
    let admin = User::factory().tenant_admin(&tenant).create().await?;
    let cashier = User::factory().cashier(&tenant).create().await?;

    for user in [&admin, &cashier] {
        app.get("/platform/tenants/create")
            .acting_as(user)
            .await
            .assert_forbidden();

        app.post("/platform/tenants")
            .acting_as(user)
            .form(NEW_TENANT)
            .await
            .assert_forbidden();
    }

    app.post("/platform/tenants")
        .form(NEW_TENANT)
        .await
        .assert_redirect_to("/login");

    assert_eq!(Tenant::query().get().await?.len(), 1);

    Ok(())
}
