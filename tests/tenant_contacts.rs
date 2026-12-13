use app::models::{AuditLog, Tenant, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_owner_phone_is_optional_when_creating_a_tenant(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;

    for (slug, phone) in [("warung-a", "0812-3456-7890"), ("warung-b", "")] {
        app.post("/platform/tenants")
            .acting_as(&super_admin)
            .form([
                ("name", "Warung"),
                ("slug", slug),
                ("admin_name", "Owner"),
                ("admin_email", &format!("{slug}@example.test")),
                ("admin_password", "rahasia-sekali-123"),
                ("admin_password_confirmation", "rahasia-sekali-123"),
                ("owner_phone", phone),
            ])
            .await
            .assert_redirect();
    }

    let with = Tenant::query()
        .filter(Tenant::slug.eq("warung-a"))
        .first()
        .await?
        .unwrap();
    let without = Tenant::query()
        .filter(Tenant::slug.eq("warung-b"))
        .first()
        .await?
        .unwrap();
    assert_eq!(with.owner_phone.as_deref(), Some("0812-3456-7890"));
    assert_eq!(without.owner_phone, None);

    Ok(())
}

#[laravel::test]
async fn a_badly_formed_phone_is_refused(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;

    for phone in ["abc", "12", "+62 812 <script>", "0812345678901234567890"] {
        app.put(format!("/platform/tenants/{}/contact", tenant.id))
            .acting_as(&super_admin)
            .form([("owner_phone", phone)])
            .await
            .assert_invalid(&["owner_phone"]);
    }

    Ok(())
}

#[laravel::test]
async fn the_phone_can_be_changed_and_cleared_and_the_audit_never_holds_the_number(
    app: Application,
) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    let path = format!("/platform/tenants/{}/contact", tenant.id);

    app.put(&path)
        .acting_as(&super_admin)
        .form([("owner_phone", "+62 812 3456 7890")])
        .await
        .assert_redirect_to(format!("/platform/tenants/{}", tenant.id))
        .assert_session_has("status", "Kontak tenant disimpan.");
    assert_eq!(
        Tenant::find_or_fail(tenant.id).await?.owner_phone.as_deref(),
        Some("+62 812 3456 7890")
    );

    app.put(&path)
        .acting_as(&super_admin)
        .form([("owner_phone", "")])
        .await
        .assert_redirect();
    assert_eq!(Tenant::find_or_fail(tenant.id).await?.owner_phone, None);

    let entries = AuditLog::query().get().await?;
    assert_eq!(entries.len(), 2);
    assert!(entries.iter().all(|entry| entry.action == "tenant.contact_updated"));
    assert!(entries.iter().all(|entry| !entry.details.to_string().contains("812")));
    assert_eq!(entries[0].details["changed"][0], "owner_phone");

    Ok(())
}

#[laravel::test]
async fn saving_the_same_phone_writes_no_audit_entry(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    let path = format!("/platform/tenants/{}/contact", tenant.id);

    app.put(&path)
        .acting_as(&super_admin)
        .form([("owner_phone", "0812 3456 7890")])
        .await
        .assert_redirect();
    app.put(&path)
        .acting_as(&super_admin)
        .form([("owner_phone", "0812 3456 7890")])
        .await
        .assert_session_has("status", "Tidak ada perubahan.");

    assert_eq!(AuditLog::query().get().await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn only_the_super_admin_changes_a_contact(app: Application) -> laravel::Result<()> {
    let tenant = Tenant::factory().create().await?;
    let admin = User::factory().tenant_admin(&tenant).create().await?;
    let path = format!("/platform/tenants/{}/contact", tenant.id);

    app.put(&path)
        .form([("owner_phone", "0812 3456 7890")])
        .await
        .assert_redirect_to("/login");
    app.put(&path)
        .acting_as(&admin)
        .form([("owner_phone", "0812 3456 7890")])
        .await
        .assert_forbidden();

    assert_eq!(Tenant::find_or_fail(tenant.id).await?.owner_phone, None);

    Ok(())
}
