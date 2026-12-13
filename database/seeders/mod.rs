use laravel::db::seeder;
use laravel::numeric::Decimal;

use crate::actions;
use crate::models::{Plan, PlatformSetting, Tenant, User};

/// Local development data. `db:seed` refuses to run in production without `--force`, and every account here
/// uses the factory password, so never seed a shared environment.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let super_admin = User::factory()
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

    PlatformSetting::factory().create().await?;

    // Starting points for the plan prices and limits; the Super Admin edits them in the platform area.
    Plan::factory()
        .create()
        .name("Starter")
        .slug("starter")
        .price(Decimal::from(99000))
        .await?;

    let business = Plan::factory()
        .create()
        .name("Bisnis")
        .slug("bisnis")
        .price(Decimal::from(249000))
        .max_outlets(3)
        .max_users(10)
        .max_products(5000)
        .has_members(true)
        .has_export(true)
        .await?;

    actions::start_trial(&super_admin, &tenant, &business, 14, 0).await?;

    Plan::factory()
        .unlimited()
        .create()
        .name("Pro")
        .slug("pro")
        .price(Decimal::from(499000))
        .max_outlets(10)
        .max_users(30)
        .has_members(true)
        .has_export(true)
        .has_accounting_reports(true)
        .await?;

    Ok(())
}
