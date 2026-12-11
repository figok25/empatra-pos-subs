use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("platform_payments", |table| {
            table.foreign_id("reviewed_by").nullable().references("users").null_on_delete();
            table.timestamp("reviewed_at").nullable();
            table.text("rejection_reason").nullable();
        })
        .await
}
