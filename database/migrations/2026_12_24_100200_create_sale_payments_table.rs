use laravel::db::AnyTransaction;

use crate::tenant_table;

/// The payment of a sale: one row per sale for now (D90), paid in full when the sale is made. For cash the cashier
/// may enter the money received (`tendered`) and the change given back is kept beside it. The application never
/// moves money; this only records it.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("sale_payments", |table| {
            table.id();
            table.foreign_id("tenant_id").references("tenants").restrict_on_delete();
            table.foreign_id("sale_id");
            table.string("payment_method").length(20);
            table.decimal("amount", 14, 2);
            table.decimal("tendered", 14, 2).nullable();
            table.decimal("change_given", 14, 2).nullable();

            table.unique(["sale_id"]);
            table
                .foreign(["tenant_id", "sale_id"])
                .references("sales", ["tenant_id", "id"])
                .restrict_on_delete();
        })
        .await?;

    for statement in [
        "alter table sale_payments add constraint sale_payments_amount_positive check (amount > 0)",
        "alter table sale_payments add constraint sale_payments_method_valid check (\
            payment_method in ('cash', 'transfer', 'qris', 'other'))",
        // Money received is recorded for cash only, never short of the amount, and the change is exactly the rest.
        "alter table sale_payments add constraint sale_payments_cash_tendered check (\
            (tendered is null and change_given is null) \
            or (payment_method = 'cash' and tendered >= amount and change_given = tendered - amount))",
    ] {
        tx.query(statement).statement().await?;
    }

    tenant_table::secure(tx, "sale_payments").await
}
