use app::models::{AuditLog, Tenant, User, within_tenant};
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn an_action_is_recorded_with_who_did_it_and_where(_app: Application) -> laravel::Result<()> {
    let tenant = Tenant::factory().create().await?;
    let admin = User::factory().tenant_admin(&tenant).create().await?;

    laravel::context::add("tenant_id", tenant.id);
    AuditLog::record(
        &admin,
        "user.role_changed",
        "user",
        admin.id,
        json!({ "from": "cashier", "to": "tenant_admin" }),
    )
    .await?;

    let entries = AuditLog::query().get().await?;

    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].tenant_id, Some(tenant.id));
    assert_eq!(entries[0].actor_id, Some(admin.id));
    assert_eq!(entries[0].action, "user.role_changed");
    assert_eq!(entries[0].subject_type, "user");
    assert_eq!(entries[0].subject_id, admin.id);
    assert_eq!(entries[0].details["to"], "tenant_admin");

    Ok(())
}

#[laravel::test]
async fn a_platform_action_has_no_tenant(_app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;

    AuditLog::record(&super_admin, "tenant.created", "tenant", 1, json!({})).await?;

    let entries = AuditLog::query().get().await?;

    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].tenant_id, None);

    Ok(())
}

#[laravel::test]
async fn a_tenant_only_sees_its_own_audit_trail(_app: Application) -> laravel::Result<()> {
    let acme = Tenant::factory().create().await?;
    let globex = Tenant::factory().create().await?;
    let acme_admin = User::factory().tenant_admin(&acme).create().await?;
    let globex_admin = User::factory().tenant_admin(&globex).create().await?;
    let super_admin = User::factory().create().await?;

    AuditLog::record(&super_admin, "tenant.created", "tenant", acme.id, json!({})).await?;

    laravel::context::add("tenant_id", globex.id);
    AuditLog::record(&globex_admin, "user.role_changed", "user", globex_admin.id, json!({})).await?;

    laravel::context::add("tenant_id", acme.id);
    within_tenant(async || AuditLog::record(&acme_admin, "user.role_changed", "user", acme_admin.id, json!({})).await)
        .await?;

    let visible = within_tenant(async || AuditLog::query().get().await).await?;

    assert_eq!(visible.len(), 1);
    assert_eq!(visible[0].tenant_id, Some(acme.id));
    assert_eq!(visible[0].actor_id, Some(acme_admin.id));

    Ok(())
}

#[laravel::test]
async fn the_app_role_cannot_change_or_delete_audit_rows(_app: Application) -> laravel::Result<()> {
    let tenant = Tenant::factory().create().await?;
    let admin = User::factory().tenant_admin(&tenant).create().await?;

    laravel::context::add("tenant_id", tenant.id);
    AuditLog::record(&admin, "user.role_changed", "user", admin.id, json!({})).await?;

    let update: laravel::Result<()> = within_tenant(async || {
        db::query!("UPDATE audit_logs SET action = 'tampered'").update().await?;

        Ok(())
    })
    .await;
    assert!(update.is_err());

    let delete: laravel::Result<()> = within_tenant(async || {
        db::query!("DELETE FROM audit_logs").delete().await?;

        Ok(())
    })
    .await;
    assert!(delete.is_err());

    assert_eq!(AuditLog::query().get().await?[0].action, "user.role_changed");

    Ok(())
}

#[laravel::test]
async fn a_tenant_cannot_write_into_another_tenants_audit_trail(_app: Application) -> laravel::Result<()> {
    let acme = Tenant::factory().create().await?;
    let globex = Tenant::factory().create().await?;
    let globex_id = globex.id as i64;

    laravel::context::add("tenant_id", acme.id);

    let result: laravel::Result<()> = within_tenant(async || {
        db::query!(
            "INSERT INTO audit_logs (tenant_id, action, subject_type, subject_id, details)
            VALUES ({globex_id}, 'forged', 'user', 1, '{{}}')"
        )
        .insert()
        .await?;

        Ok(())
    })
    .await;

    assert!(result.is_err());

    Ok(())
}
