use laravel::db::AnyTransaction;

use crate::tenant_table;

/// Every change of a balance, one row each (blueprint 4.4). Rows are only appended: the application cannot update or
/// delete them, and a mistake is put right by a movement in the other direction. `quantity_change` is signed and never
/// zero; `quantity_after` is the balance right after it, so the history can be read without adding it up. `kind` says
/// why stock moved, and `document_type` with `document_id` point at the document that did it once documents exist.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("stock_movements", |table| {
            table.id();
            table.foreign_id("tenant_id").references("tenants").restrict_on_delete();
            table.foreign_id("warehouse_id");
            table.foreign_id("product_id");
            table.string("kind").length(20);
            table.decimal("quantity_change", 14, 3);
            table.decimal("quantity_after", 14, 3);
            table.string("document_type").length(30).nullable();
            table.foreign_id("document_id").nullable();
            table.text("note").nullable();
            table.foreign_id("created_by_id").nullable().references("users").null_on_delete();
            table.timestamp("created_at").use_current();

            table.index(["tenant_id", "product_id", "created_at"]);
            table.index(["tenant_id", "warehouse_id", "created_at"]);
            table.index(["tenant_id", "document_type", "document_id"]);
            table
                .foreign(["tenant_id", "warehouse_id"])
                .references("warehouses", ["tenant_id", "id"])
                .restrict_on_delete();
            table
                .foreign(["tenant_id", "product_id"])
                .references("products", ["tenant_id", "id"])
                .restrict_on_delete();
        })
        .await?;

    tx.query(
        "alter table stock_movements add constraint stock_movements_valid check (\
            quantity_change <> 0 and quantity_after >= 0 \
            and kind in ('opening', 'adjustment', 'purchase', 'sale', 'void'))",
    )
    .statement()
    .await?;

    tenant_table::secure_append_only(tx, "stock_movements").await
}
