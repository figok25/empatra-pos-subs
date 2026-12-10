use laravel::db::{AnyTransaction, col};

/// Platform table: a payment is a tenant's proof of transfer for an invoice, which the Super Admin must be able
/// to read, so it has no row-level security. The tenant sees its own payments through code that filters by
/// `tenant_id`. The proof file itself lives on the private disk under `billing-proofs/{tenant_id}/`.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("platform_payments", |table| {
            table.id();
            table.foreign_id("invoice_id").references("invoices").restrict_on_delete();
            table.foreign_id("tenant_id").references("tenants").restrict_on_delete();
            table.foreign_id("submitted_by").nullable().references("users").null_on_delete();
            table.string("status").length(20);
            table.text("note").nullable();
            table.string("proof_path");
            table.string("proof_name");
            table.string("proof_mime").length(100);
            table.integer("proof_size");
            table.timestamp("submitted_at");
            table.timestamps();

            table.index(["tenant_id", "submitted_at"]);
            table.check(
                "platform_payments_status_check",
                col("status").is_in(["submitted", "verified", "rejected"]),
            );
        })
        .await?;

    // An invoice has at most one payment waiting for review or already accepted. A rejected one does not count,
    // so the tenant can upload a new proof.
    tx.query(
        "create unique index platform_payments_one_open_per_invoice on platform_payments (invoice_id)
            where status in ('submitted', 'verified')",
    )
    .statement()
    .await?;

    Ok(())
}
