use laravel::db::{AnyTransaction, col};

/// Platform tables: `tenant_id` links an invoice to its tenant, but tenants never read it through row-level
/// security. An invoice copies the plan name, amount, and bank account when it is issued, so later edits to
/// the plan or the settings never change it.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("invoices", |table| {
            table.id();
            table.string("number").length(30).unique();
            table.foreign_id("tenant_id").references("tenants").restrict_on_delete();
            table.foreign_id("plan_id").references("plans").restrict_on_delete();
            table.string("status").length(20);
            table.string("period").length(10);
            table.string("plan_name");
            table.decimal("amount", 14, 2);
            table.string("bank_name");
            table.string("bank_account_number");
            table.string("bank_account_holder");
            table.text("payment_notes").nullable();
            table.timestamp("issued_at");
            table.timestamp("due_at");
            table.timestamps();

            table.index(["tenant_id", "issued_at"]);
            table.check(
                "invoices_status_check",
                col("status").is_in(["unpaid", "paid", "expired", "voided"]),
            );
            table.check("invoices_period_check", col("period").is_in(["monthly", "yearly"]));
            table.check("invoices_amount_check", col("amount").ge(0));
        })
        .await?;

    // One counter row per year. Issuing a number increments it inside the invoice's own transaction, so a
    // failed invoice releases its number and the sequence has no gaps.
    tx.schema()
        .create("invoice_counters", |table| {
            table.integer("year").primary();
            table.integer("last_number");
        })
        .await
}
