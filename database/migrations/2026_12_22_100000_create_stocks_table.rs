use laravel::db::AnyTransaction;

use crate::tenant_table;

/// The balance of one product in one warehouse (blueprint 4.4). Tenant table. A row appears with the first movement of
/// the pair and is never deleted; no row means zero. Only the ledger (`actions/stock_ledger.rs`) writes it, in the same
/// transaction as the movement that explains the change, and the database refuses a negative balance. Quantities have
/// three decimals, like the product's minimum. Both keys are composite, so a balance cannot join a warehouse of one
/// tenant to a product of another.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("stocks", |table| {
            table.id();
            table.foreign_id("tenant_id").references("tenants").restrict_on_delete();
            table.foreign_id("warehouse_id");
            table.foreign_id("product_id");
            table.decimal("quantity", 14, 3).default(0);
            table.timestamps();

            table.unique(["tenant_id", "warehouse_id", "product_id"]);
            table.index(["tenant_id", "product_id"]);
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

    tx.query("alter table stocks add constraint stocks_quantity_not_negative check (quantity >= 0)")
        .statement()
        .await?;

    tenant_table::secure(tx, "stocks").await
}
