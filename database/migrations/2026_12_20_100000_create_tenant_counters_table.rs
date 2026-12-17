use laravel::db::AnyTransaction;

use crate::tenant_table;

/// Tenant table. One running number per tenant and kind (`member`, `supplier`), for the codes the application
/// hands out (`MBR-000001`). The number is only raised while the tenant row is locked, so two requests never get
/// the same one. Phase 4 uses it again for document numbers.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tenant_counters", |table| {
            table.id();
            table.foreign_id("tenant_id").references("tenants").restrict_on_delete();
            table.string("name").length(50);
            table.big_integer("last_value").default(0);
            table.timestamps();

            table.unique(["tenant_id", "name"]);
        })
        .await?;

    tenant_table::secure(tx, "tenant_counters").await
}
