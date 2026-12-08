use app::models::{Role, Tenant, TenantStatus, User};
use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_super_admin_has_no_tenant(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    assert_eq!(user.role, Role::SuperAdmin);
    assert_eq!(user.tenant_id, None);

    Ok(())
}

#[laravel::test]
async fn tenant_users_belong_to_their_tenant(_app: Application) -> laravel::Result<()> {
    let tenant = Tenant::factory().create().await?;

    let admin = User::factory().tenant_admin(&tenant).create().await?;
    let cashier = User::factory().cashier(&tenant).create().await?;

    assert_eq!(admin.role, Role::TenantAdmin);
    assert_eq!(admin.tenant_id, Some(tenant.id));
    assert_eq!(cashier.role, Role::Cashier);
    assert_eq!(cashier.tenant_id, Some(tenant.id));

    Ok(())
}

#[laravel::test]
async fn the_database_refuses_a_tenant_role_without_a_tenant(_app: Application) -> laravel::Result<()> {
    let result: laravel::Result<()> = db::transaction(async |_| {
        User::factory()
            .state(|user, _| user.role(Role::Cashier))
            .create()
            .await?;

        Ok(())
    })
    .await;

    assert!(result.is_err());

    Ok(())
}

#[laravel::test]
async fn the_database_refuses_a_super_admin_with_a_tenant(_app: Application) -> laravel::Result<()> {
    let tenant_id = Tenant::factory().create().await?.id;

    let result: laravel::Result<()> = db::transaction(async |_| {
        User::factory()
            .state(move |user, _| user.tenant_id(Some(tenant_id)))
            .create()
            .await?;

        Ok(())
    })
    .await;

    assert!(result.is_err());

    Ok(())
}

#[laravel::test]
async fn a_tenant_can_be_suspended(_app: Application) -> laravel::Result<()> {
    let tenant = Tenant::factory().suspended().create().await?;

    assert_eq!(tenant.status, TenantStatus::Suspended);

    Ok(())
}

#[laravel::test]
async fn a_tenant_slug_must_be_unique(_app: Application) -> laravel::Result<()> {
    Tenant::factory().create().slug("acme").await?;

    let result: laravel::Result<()> = db::transaction(async |_| {
        Tenant::factory().create().slug("acme").await?;

        Ok(())
    })
    .await;

    assert!(result.is_err());

    Ok(())
}
