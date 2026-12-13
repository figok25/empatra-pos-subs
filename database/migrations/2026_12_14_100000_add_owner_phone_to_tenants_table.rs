use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("tenants", |table| {
            table.string("owner_phone").nullable();
        })
        .await
}
