use laravel::db::AnyTransaction;

use crate::tenant_table;

/// Tenant table. Prices are rupiah with two decimals and quantities have three, so a product counted in kilograms
/// can have a minimum of 2.5. A product is deactivated, never deleted. The keys to the category and the unit are
/// composite, `(tenant_id, x_id)`, so a product of one tenant cannot point at the category or unit of another.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("products", |table| {
            table.id();
            table.foreign_id("tenant_id").references("tenants").restrict_on_delete();
            table.string("sku").length(50);
            table.string("barcode").length(50).nullable();
            table.string("name");
            table.text("description").nullable();
            table.foreign_id("category_id").nullable();
            table.foreign_id("unit_id");
            table.decimal("buy_price", 14, 2);
            table.decimal("sell_price", 14, 2);
            table.decimal("min_stock", 14, 3).default(0);
            table.boolean("is_active").default(true);
            table.timestamps();

            table.unique(["tenant_id", "sku"]);
            table.unique(["tenant_id", "barcode"]);
            table.index(["tenant_id", "is_active"]);
            table
                .foreign(["tenant_id", "category_id"])
                .references("categories", ["tenant_id", "id"])
                .restrict_on_delete();
            table
                .foreign(["tenant_id", "unit_id"])
                .references("units", ["tenant_id", "id"])
                .restrict_on_delete();
        })
        .await?;

    tx.query("alter table products add constraint products_amounts_not_negative check (buy_price >= 0 and sell_price >= 0 and min_stock >= 0)")
        .statement()
        .await?;

    tenant_table::secure(tx, "products").await
}
