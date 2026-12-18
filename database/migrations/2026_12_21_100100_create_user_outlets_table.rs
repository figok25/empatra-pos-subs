use laravel::db::AnyTransaction;

use crate::tenant_table;

/// Which outlets a user (a cashier) works at. One row per pair. Both keys are composite, so a row cannot join a
/// user of one tenant to an outlet of another. Rows stay when an outlet is deactivated; they simply stop counting.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("user_outlets", |table| {
            table.id();
            table.foreign_id("tenant_id").references("tenants").restrict_on_delete();
            table.foreign_id("user_id");
            table.foreign_id("outlet_id");
            table.timestamp("created_at").use_current();

            table.unique(["tenant_id", "user_id", "outlet_id"]);
            table.index(["tenant_id", "outlet_id"]);
            table
                .foreign(["tenant_id", "user_id"])
                .references("users", ["tenant_id", "id"])
                .restrict_on_delete();
            table
                .foreign(["tenant_id", "outlet_id"])
                .references("outlets", ["tenant_id", "id"])
                .restrict_on_delete();
        })
        .await?;

    tenant_table::secure(tx, "user_outlets").await
}
