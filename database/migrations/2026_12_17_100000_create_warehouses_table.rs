use laravel::db::AnyTransaction;

use crate::tenant_table;

/// Tenant table (row-level security through `tenant_table::secure`). A warehouse belongs to the tenant, not to an
/// outlet. It is deactivated, never deleted.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("warehouses", |table| {
            table.id();
            table.foreign_id("tenant_id").references("tenants").restrict_on_delete();
            table.string("code").length(30);
            table.string("name");
            table.text("address").nullable();
            table.boolean("is_active").default(true);
            table.timestamps();

            table.unique(["tenant_id", "code"]);
            table.index(["tenant_id", "is_active"]);
        })
        .await?;

    tenant_table::secure(tx, "warehouses").await
}
