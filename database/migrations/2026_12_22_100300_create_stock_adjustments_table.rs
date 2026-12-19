use laravel::db::AnyTransaction;

use crate::tenant_table;

/// A stock adjustment: one document that changes several balances of one warehouse for a stated reason, final from
/// the moment it is saved (blueprint 4.4). Tenant table, append-only: a mistake is put right by a new adjustment, not
/// by editing this one. `number` is the document number (`ADJ-2026-000001`), unique within the tenant.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("stock_adjustments", |table| {
            table.id();
            table.foreign_id("tenant_id").references("tenants").restrict_on_delete();
            table.string("number").length(30);
            table.foreign_id("warehouse_id");
            table.string("reason").length(20);
            table.text("note").nullable();
            table.foreign_id("created_by_id").nullable().references("users").null_on_delete();
            table.timestamp("created_at").use_current();

            table.unique(["tenant_id", "number"]);
            table.index(["tenant_id", "created_at"]);
            table
                .foreign(["tenant_id", "warehouse_id"])
                .references("warehouses", ["tenant_id", "id"])
                .restrict_on_delete();
        })
        .await?;

    tx.query(
        "alter table stock_adjustments add constraint stock_adjustments_reason_valid check (\
            reason in ('opening', 'count', 'damaged', 'lost', 'expired', 'other'))",
    )
    .statement()
    .await?;

    tenant_table::secure_append_only(tx, "stock_adjustments").await
}
