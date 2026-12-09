use app::models::within_tenant;
use laravel::db;
use laravel::queue::{Queueable, job};
use laravel::storage;
use laravel::testing::prelude::*;

/// A test-only job that does what real jobs must do: read tenant rows through `within_tenant`.
#[derive(Queueable)]
struct CountProducts {
    name: String,
}

#[job]
impl CountProducts {
    async fn handle(self) -> laravel::Result<()> {
        let rows = within_tenant(async || count_products().await).await?;

        storage::put(&format!("tenant-jobs/{}.txt", self.name), rows.to_string()).await?;

        Ok(())
    }
}

async fn create_probe_table() -> laravel::Result<()> {
    db::query!("CREATE TABLE probe_products (id BIGSERIAL PRIMARY KEY, tenant_id BIGINT NOT NULL, name TEXT NOT NULL)")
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

#[laravel::test]
async fn a_job_dispatched_in_a_tenant_context_sees_only_that_tenant(_app: Application) -> laravel::Result<()> {
    create_probe_table().await?;
    let disk = storage::fake("local")?;

    laravel::context::add("tenant_id", 1_u64);
    CountProducts { name: "first".into() }.dispatch().await?;

    laravel::context::add("tenant_id", 2_u64);
    CountProducts { name: "second".into() }.dispatch().await?;

    disk.assert_contents("tenant-jobs/first.txt", "2").await;
    disk.assert_contents("tenant-jobs/second.txt", "1").await;

    Ok(())
}

#[laravel::test]
async fn a_job_without_a_tenant_fails_instead_of_reading_everything(app: Application) -> laravel::Result<()> {
    create_probe_table().await?;

    app.job(CountProducts { name: "none".into() }).await.assert_failed();

    Ok(())
}
