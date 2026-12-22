use laravel::db::AnyTransaction;

use crate::tenant_table;

/// The lines of a sale. The product's SKU, name and unit are copied here as they were at the time of the sale
/// (D90), so a later rename never changes what a receipt says. `unit_price` is the product's selling price then.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("sale_items", |table| {
            table.id();
            table.foreign_id("tenant_id").references("tenants").restrict_on_delete();
            table.foreign_id("sale_id");
            table.foreign_id("product_id");
            table.string("sku");
            table.string("name");
            table.string("unit");
            table.decimal("quantity", 14, 3);
            table.decimal("unit_price", 14, 2);
            table.decimal("line_total", 14, 2);

            table.unique(["sale_id", "product_id"]);
            table
                .foreign(["tenant_id", "sale_id"])
                .references("sales", ["tenant_id", "id"])
                .restrict_on_delete();
            table
                .foreign(["tenant_id", "product_id"])
                .references("products", ["tenant_id", "id"])
                .restrict_on_delete();
        })
        .await?;

    for statement in [
        "alter table sale_items add constraint sale_items_quantity_positive check (quantity > 0)",
        "alter table sale_items add constraint sale_items_unit_price_positive check (unit_price > 0)",
        "alter table sale_items add constraint sale_items_line_total_not_negative check (line_total >= 0)",
    ] {
        tx.query(statement).statement().await?;
    }

    tenant_table::secure(tx, "sale_items").await
}
