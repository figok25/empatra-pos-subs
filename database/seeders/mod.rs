use laravel::db::seeder;

use crate::models::{Tenant, User};

/// Local development data. `db:seed` refuses to run in production without `--force`, and every account here
/// uses the factory password, so never seed a shared environment.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    User::factory()
        .create()
        .name("Super Admin")
        .email("superadmin@empatra.test")
        .await?;

    let tenant = Tenant::factory().create().name("Demo Retail").slug("demo").await?;

    User::factory()
        .tenant_admin(&tenant)
        .create()
        .name("Demo Admin")
        .email("admin@demo.empatra.test")
        .await?;

    User::factory()
        .cashier(&tenant)
        .create()
        .name("Demo Cashier")
        .email("cashier@demo.empatra.test")
        .await?;

    Ok(())
}
