use laravel::db::AnyTransaction;

/// The line printed at the bottom of an outlet's receipts ("Terima kasih", a return policy, a social handle). The
/// table is already tenant-secured and `empatra_app` holds table-level rights, so the new column needs nothing more.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query("alter table outlets add column receipt_footer varchar(255)")
        .statement()
        .await?;

    Ok(())
}
