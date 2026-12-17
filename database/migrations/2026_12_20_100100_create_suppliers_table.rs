use laravel::db::AnyTransaction;

use crate::tenant_table;

/// Tenant table. A supplier is deactivated, never deleted. Bank details are not kept yet: they need to be
/// protected, and that is designed with purchasing (Phase 4).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("suppliers", |table| {
            table.id();
            table.foreign_id("tenant_id").references("tenants").restrict_on_delete();
            table.string("code").length(30);
            table.string("name");
            table.string("contact_person").nullable();
            table.string("phone").length(30).nullable();
            table.string("email").nullable();
            table.text("address").nullable();
            table.text("notes").nullable();
            table.boolean("is_active").default(true);
            table.timestamps();

            table.unique(["tenant_id", "code"]);
            table.index(["tenant_id", "is_active"]);
        })
        .await?;

    tenant_table::secure(tx, "suppliers").await
}
