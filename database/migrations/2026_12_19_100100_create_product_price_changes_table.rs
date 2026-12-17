use laravel::db::AnyTransaction;

use crate::tenant_table;

/// The trail of a product's prices (blueprint 4.2 C: a price change must leave a trace). One row when the product
/// is made (the old prices are empty) and one for every change. Rows are only appended: the tenant role cannot
/// update or delete them.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("product_price_changes", |table| {
            table.id();
            table.foreign_id("tenant_id").references("tenants").restrict_on_delete();
            table.foreign_id("product_id");
            table.foreign_id("changed_by_id").nullable().references("users").null_on_delete();
            table.decimal("old_buy_price", 14, 2).nullable();
            table.decimal("new_buy_price", 14, 2);
            table.decimal("old_sell_price", 14, 2).nullable();
            table.decimal("new_sell_price", 14, 2);
            table.timestamp("created_at").use_current();

            table.index(["tenant_id", "product_id", "created_at"]);
            table
                .foreign(["tenant_id", "product_id"])
                .references("products", ["tenant_id", "id"])
                .restrict_on_delete();
        })
        .await?;

    tenant_table::secure_append_only(tx, "product_price_changes").await
}
