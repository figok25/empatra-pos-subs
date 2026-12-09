use laravel::db::seeder;

use crate::models::{Plan, Tenant, User};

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

    // Starting points for the plan prices and limits; the Super Admin edits them in the platform area.
    Plan::factory()
        .create()
        .name("Starter")
        .slug("starter")
        .price(99000)
        .await?;

    Plan::factory()
        .create()
        .name("Bisnis")
        .slug("bisnis")
        .price(249000)
        .max_outlets(3)
        .max_users(10)
        .max_products(5000)
        .has_members(true)
        .has_export(true)
        .await?;

    Plan::factory()
        .unlimited()
        .create()
        .name("Pro")
        .slug("pro")
        .price(499000)
        .max_outlets(10)
        .max_users(30)
        .has_members(true)
        .has_export(true)
        .has_accounting_reports(true)
        .await?;

    Ok(())
}
