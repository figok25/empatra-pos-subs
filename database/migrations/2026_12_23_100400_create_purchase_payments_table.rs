use laravel::db::AnyTransaction;

use crate::tenant_table;

/// Tenant table. A payment toward a received purchase. It is never edited: a wrong one is cancelled (status
/// `cancelled`, with who, when and why) and a right one entered, and a cancelled payment no longer counts toward
/// what has been paid. What is paid, what is left, and whether the purchase is paid are worked out from the
/// `active` rows, not stored. The application never moves money; this only records it.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("purchase_payments", |table| {
            table.id();
            table.foreign_id("tenant_id").references("tenants").restrict_on_delete();
            table.foreign_id("purchase_id");
            table.decimal("amount", 14, 2);
            table.date("paid_on");
            table.string("payment_method").length(20);
            table.string("note").nullable();
            table.string("status").length(10).default("active");
            table.foreign_id("created_by_id").nullable().references("users").null_on_delete();
            table.foreign_id("cancelled_by_id").nullable().references("users").null_on_delete();
            table.timestamp("cancelled_at").nullable();
            table.string("cancel_reason").nullable();
            table.timestamps();

            table.index(["tenant_id", "purchase_id"]);
            table
                .foreign(["tenant_id", "purchase_id"])
                .references("purchases", ["tenant_id", "id"])
                .restrict_on_delete();
        })
        .await?;

    for statement in [
        "alter table purchase_payments add constraint purchase_payments_amount_positive check (amount > 0)",
        "alter table purchase_payments add constraint purchase_payments_method_valid check (\
            payment_method in ('cash', 'transfer', 'qris', 'other'))",
        "alter table purchase_payments add constraint purchase_payments_status_valid check (\
            status in ('active', 'cancelled'))",
        // A cancelled payment says when and why; an active one has no cancellation.
        "alter table purchase_payments add constraint purchase_payments_cancellation_matches_status check (\
            (status = 'active' and cancelled_at is null and cancel_reason is null) \
            or (status = 'cancelled' and cancelled_at is not null and cancel_reason is not null))",
    ] {
        tx.query(statement).statement().await?;
    }

    tenant_table::secure(tx, "purchase_payments").await
}
