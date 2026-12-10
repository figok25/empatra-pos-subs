use app::models::{AuditLog, PlatformSetting, Tenant, User};
use laravel::testing::prelude::*;

const SETTINGS: [(&str, &str); 4] = [
    ("bank_name", "Bank Contoh"),
    ("bank_account_number", "1234567890"),
    ("bank_account_holder", "CV Empatra DigiTech"),
    ("payment_notes", "Cantumkan nomor invoice di berita transfer."),
];

#[laravel::test]
async fn the_form_is_empty_until_the_account_is_saved(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;

    app.get("/platform/settings")
        .acting_as(&super_admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("platform/settings/Edit")
        .missing("settings.bank_name");

    PlatformSetting::factory().create().await?;

    app.get("/platform/settings")
        .acting_as(&super_admin)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("settings.bank_name", "Bank Contoh");

    Ok(())
}

#[laravel::test]
async fn the_first_save_creates_the_account_and_records_what_changed(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;

    app.put("/platform/settings")
        .acting_as(&super_admin)
        .form(SETTINGS)
        .await
        .assert_redirect_to("/platform/settings")
        .assert_session_has("status", "Pengaturan berhasil disimpan.");

    let settings = PlatformSetting::query().get().await?;
    assert_eq!(settings.len(), 1);
    assert_eq!(settings[0].bank_account_number, "1234567890");
    assert_eq!(
        settings[0].payment_notes.as_deref(),
        Some("Cantumkan nomor invoice di berita transfer.")
    );

    let entries = AuditLog::query().get().await?;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].action, "platform_settings.updated");
    assert_eq!(entries[0].tenant_id, None);
    assert!(
        entries[0].details["changed"]
            .as_array()
            .is_some_and(|fields| fields.len() == 4)
    );
    assert!(!entries[0].details.to_string().contains("1234567890"));

    Ok(())
}

#[laravel::test]
async fn a_later_save_updates_the_same_row(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    PlatformSetting::factory().create().await?;

    app.put("/platform/settings")
        .acting_as(&super_admin)
        .form([
            ("bank_name", "Bank Baru"),
            ("bank_account_number", "1234567890"),
            ("bank_account_holder", "CV Empatra DigiTech"),
        ])
        .await
        .assert_redirect_to("/platform/settings");

    let settings = PlatformSetting::query().get().await?;
    assert_eq!(settings.len(), 1);
    assert_eq!(settings[0].bank_name, "Bank Baru");

    let entries = AuditLog::query().get().await?;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].details["changed"], serde_json::json!(["bank_name"]));

    Ok(())
}

#[laravel::test]
async fn saving_the_same_values_writes_no_audit_entry(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    PlatformSetting::factory().create().await?;

    app.put("/platform/settings")
        .acting_as(&super_admin)
        .form([
            ("bank_name", "Bank Contoh"),
            ("bank_account_number", "1234567890"),
            ("bank_account_holder", "CV Empatra DigiTech"),
        ])
        .await
        .assert_redirect_to("/platform/settings");

    assert_eq!(AuditLog::query().get().await?.len(), 0);

    Ok(())
}

#[laravel::test]
async fn the_account_details_are_required(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;

    app.put("/platform/settings")
        .acting_as(&super_admin)
        .form([
            ("bank_name", ""),
            ("bank_account_number", ""),
            ("bank_account_holder", ""),
        ])
        .await
        .assert_invalid(&["bank_name", "bank_account_number", "bank_account_holder"]);

    assert_eq!(PlatformSetting::query().get().await?.len(), 0);

    Ok(())
}

#[laravel::test]
async fn only_the_super_admin_manages_the_settings(app: Application) -> laravel::Result<()> {
    let tenant = Tenant::factory().create().await?;
    let admin = User::factory().tenant_admin(&tenant).create().await?;

    app.get("/platform/settings").acting_as(&admin).await.assert_forbidden();

    app.put("/platform/settings")
        .acting_as(&admin)
        .form(SETTINGS)
        .await
        .assert_forbidden();

    app.get("/platform/settings").await.assert_redirect_to("/login");

    assert_eq!(PlatformSetting::query().get().await?.len(), 0);

    Ok(())
}
