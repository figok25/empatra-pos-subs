use laravel::db::AnyTransaction;

use crate::tenant_table;

/// Tenant table. A category of expense (electricity, rent, ...) is flat and chosen on every expense. Its name is
/// unique within the tenant whatever the letter case; its code is optional, and unique when given.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("expense_categories", |table| {
            table.id();
            table.foreign_id("tenant_id").references("tenants").restrict_on_delete();
            table.string("name");
            table.string("code").length(30).nullable();
            table.boolean("is_active").default(true);
            table.timestamps();

            table.unique(["tenant_id", "code"]);
            table.index(["tenant_id", "is_active"]);
        })
        .await?;

    tx.query("create unique index expense_categories_tenant_name_unique on expense_categories (tenant_id, lower(name))")
        .statement()
        .await?;

    tenant_table::secure(tx, "expense_categories").await
}
