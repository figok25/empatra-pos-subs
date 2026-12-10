use laravel::db::{AnyTransaction, col};

/// Platform table: `tenant_id` links a subscription to its tenant, but tenants never read it through row-level
/// security. A subscription copies the plan's name, price, limits, and features when it starts, so later plan
/// edits never change it. Each row is one period, so a tenant's rows together are its subscription history.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("subscriptions", |table| {
            table.id();
            table.foreign_id("tenant_id").references("tenants").restrict_on_delete();
            table.foreign_id("plan_id").references("plans").restrict_on_delete();
            table.string("status").length(20);
            table.string("plan_name");
            table.decimal("price", 14, 2);
            table.integer("max_outlets").nullable();
            table.integer("max_users").nullable();
            table.integer("max_products").nullable();
            table.boolean("has_members");
            table.boolean("has_export");
            table.boolean("has_accounting_reports");
            table.timestamp("starts_at");
            table.timestamp("ends_at");
            table.timestamps();

            table.index(["tenant_id", "starts_at"]);
            table.check(
                "subscriptions_status_check",
                col("status").is_in(["trialing", "active", "expired", "canceled"]),
            );
            table.check("subscriptions_price_check", col("price").ge(0));
            table.check("subscriptions_period_check", col("ends_at").gt(col("starts_at")));
        })
        .await?;

    tx.query(
        "create unique index subscriptions_one_open_per_tenant on subscriptions (tenant_id)
            where status in ('trialing', 'active')",
    )
    .statement()
    .await?;

    Ok(())
}
