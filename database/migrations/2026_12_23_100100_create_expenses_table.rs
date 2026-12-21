use laravel::db::AnyTransaction;

use crate::tenant_table;

/// Tenant table. An expense is final from the moment it is saved: its amount, category, outlet and date are never
/// edited, and a mistake is put right by voiding it (patch 4.7). The table is an ordinary `secure` one, not
/// append-only, because `status` changes once, on void. `outlet_id` is empty for a cost of the whole business.
/// `number` is the document number (`EXP-2026-000001`), unique within the tenant.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("expenses", |table| {
            table.id();
            table.foreign_id("tenant_id").references("tenants").restrict_on_delete();
            table.string("number").length(30);
            table.foreign_id("outlet_id").nullable();
            table.foreign_id("category_id");
            table.string("description");
            table.decimal("amount", 14, 2);
            table.date("spent_on");
            table.string("payment_method").length(20);
            table.string("status").length(10).default("final");
            table.foreign_id("created_by_id").nullable().references("users").null_on_delete();
            table.timestamps();

            table.unique(["tenant_id", "number"]);
            table.index(["tenant_id", "spent_on"]);
            table
                .foreign(["tenant_id", "outlet_id"])
                .references("outlets", ["tenant_id", "id"])
                .restrict_on_delete();
            table
                .foreign(["tenant_id", "category_id"])
                .references("expense_categories", ["tenant_id", "id"])
                .restrict_on_delete();
        })
        .await?;

    for statement in [
        "alter table expenses add constraint expenses_amount_positive check (amount > 0)",
        "alter table expenses add constraint expenses_payment_method_valid check (\
            payment_method in ('cash', 'transfer', 'qris', 'other'))",
        "alter table expenses add constraint expenses_status_valid check (status in ('final', 'voided'))",
    ] {
        tx.query(statement).statement().await?;
    }

    tenant_table::secure(tx, "expenses").await
}
