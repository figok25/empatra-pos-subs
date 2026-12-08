use app::models::within_tenant;
use laravel::db;
use laravel::testing::prelude::*;

async fn create_probe_table() -> laravel::Result<()> {
    db::query!(
        "CREATE TABLE probe_products (
            id BIGSERIAL PRIMARY KEY,
            tenant_id BIGINT NOT NULL,
            name TEXT NOT NULL
        )"
    )
    .statement()
    .await?;

    db::query!("ALTER TABLE probe_products ENABLE ROW LEVEL SECURITY")
        .statement()
        .await?;
    db::query!("ALTER TABLE probe_products FORCE ROW LEVEL SECURITY")
        .statement()
        .await?;

    db::query!(
        "CREATE POLICY tenant_isolation ON probe_products
            USING (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::bigint)
            WITH CHECK (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::bigint)"
    )
    .statement()
    .await?;

    db::query!("GRANT SELECT, INSERT, UPDATE, DELETE ON probe_products TO empatra_app")
        .statement()
        .await?;
    db::query!("GRANT USAGE, SELECT ON SEQUENCE probe_products_id_seq TO empatra_app")
        .statement()
        .await?;

    db::query!("INSERT INTO probe_products (tenant_id, name) VALUES (1, 'a1'), (1, 'a2'), (2, 'b1')")
        .insert()
        .await?;

    Ok(())
}

async fn count_products() -> laravel::Result<i64> {
    Ok(db::query!("SELECT COUNT(*) FROM probe_products")
        .scalar::<i64>()
        .await?
        .unwrap_or(0))
}

async fn current_role() -> laravel::Result<String> {
    db::query!("SELECT current_user::text")
        .scalar::<String>()
        .await?
        .ok_or_else(|| laravel::Error::msg("current_user returned no row"))
}

#[laravel::test]
async fn a_scope_only_sees_the_active_tenants_rows(_app: Application) -> laravel::Result<()> {
    create_probe_table().await?;
    let original_role = current_role().await?;

    laravel::context::add("tenant_id", 1_u64);
    assert_eq!(within_tenant(async || count_products().await).await?, 2);

    laravel::context::add("tenant_id", 2_u64);
    assert_eq!(within_tenant(async || count_products().await).await?, 1);

    assert_eq!(current_role().await?, original_role);

    Ok(())
}

#[laravel::test]
async fn a_scope_without_a_tenant_does_not_run(_app: Application) -> laravel::Result<()> {
    create_probe_table().await?;

    let result = within_tenant(async || count_products().await).await;

    assert!(result.is_err());

    Ok(())
}

#[laravel::test]
async fn the_database_refuses_a_write_for_another_tenant(_app: Application) -> laravel::Result<()> {
    create_probe_table().await?;
    let original_role = current_role().await?;

    laravel::context::add("tenant_id", 1_u64);

    let result: laravel::Result<()> = within_tenant(async || {
        db::query!("INSERT INTO probe_products (tenant_id, name) VALUES (2, 'evil')")
            .insert()
            .await?;

        Ok(())
    })
    .await;

    assert!(result.is_err());
    assert_eq!(current_role().await?, original_role);
    assert_eq!(count_products().await?, 3);

    Ok(())
}
