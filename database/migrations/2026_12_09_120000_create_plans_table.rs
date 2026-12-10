use laravel::db::{AnyTransaction, col};

/// Platform table: no `tenant_id` and no row-level security. A `NULL` limit means "unlimited".
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("plans", |table| {
            table.id();
            table.string("name");
            table.string("slug").length(63).unique();
            table.decimal("price", 14, 2);
            table.integer("max_outlets").nullable();
            table.integer("max_users").nullable();
            table.integer("max_products").nullable();
            table.boolean("has_members").default(false);
            table.boolean("has_export").default(false);
            table.boolean("has_accounting_reports").default(false);
            table.boolean("is_active").default(true);
            table.timestamps();

            table.check("plans_price_check", col("price").ge(0));
            table.check("plans_max_outlets_check", col("max_outlets").ge(1));
            table.check("plans_max_users_check", col("max_users").ge(1));
            table.check("plans_max_products_check", col("max_products").ge(1));
        })
        .await
}
