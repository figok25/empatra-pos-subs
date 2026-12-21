use laravel::db::AnyTransaction;

use crate::tenant_table;

/// The lines of a purchase: a quantity at a unit buying price, one line per product. `line_total` is the rounded
/// product of the two (half up, two decimals), stored so it is never worked out twice with different results.
/// Lines of a draft are replaced and deleted with it, so this is an ordinary tenant table.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("purchase_items", |table| {
            table.id();
            table.foreign_id("tenant_id").references("tenants").restrict_on_delete();
            table.foreign_id("purchase_id");
            table.foreign_id("product_id");
            table.decimal("quantity", 14, 3);
            table.decimal("unit_price", 14, 2);
            table.decimal("line_total", 14, 2);

            table.unique(["purchase_id", "product_id"]);
            table
                .foreign(["tenant_id", "purchase_id"])
                .references("purchases", ["tenant_id", "id"])
                .restrict_on_delete();
            table
                .foreign(["tenant_id", "product_id"])
                .references("products", ["tenant_id", "id"])
                .restrict_on_delete();
        })
        .await?;

    for statement in [
        "alter table purchase_items add constraint purchase_items_quantity_positive check (quantity > 0)",
        "alter table purchase_items add constraint purchase_items_unit_price_positive check (unit_price > 0)",
        "alter table purchase_items add constraint purchase_items_line_total_not_negative check (line_total >= 0)",
    ] {
        tx.query(statement).statement().await?;
    }

    tenant_table::secure(tx, "purchase_items").await
}
