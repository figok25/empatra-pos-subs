use laravel::db::AnyTransaction;

/// Platform table with exactly one row: the bank account tenants transfer their subscription payments to.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("platform_settings", |table| {
            table.id();
            table.string("bank_name");
            table.string("bank_account_number");
            table.string("bank_account_holder");
            table.text("payment_notes").nullable();
            table.timestamps();
        })
        .await?;

    tx.query("create unique index platform_settings_single_row on platform_settings ((true))")
        .statement()
        .await?;

    Ok(())
}
