use laravel::db::AnyTransaction;

use crate::tenant_table;

/// The lines of a stock adjustment: a signed change per product (negative takes stock out), never zero. Append-only
/// like the document. Each line has a matching `stock_movements` row that carries the balance after it.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("stock_adjustment_items", |table| {
            table.id();
            table.foreign_id("tenant_id").references("tenants").restrict_on_delete();
            table.foreign_id("adjustment_id");
            table.foreign_id("product_id");
            table.decimal("quantity_change", 14, 3);

            table.unique(["adjustment_id", "product_id"]);
            table
                .foreign(["tenant_id", "adjustment_id"])
                .references("stock_adjustments", ["tenant_id", "id"])
                .restrict_on_delete();
            table
                .foreign(["tenant_id", "product_id"])
                .references("products", ["tenant_id", "id"])
                .restrict_on_delete();
        })
        .await?;

    tx.query("alter table stock_adjustment_items add constraint stock_adjustment_items_not_zero check (quantity_change <> 0)")
        .statement()
        .await?;

    tenant_table::secure_append_only(tx, "stock_adjustment_items").await
}
