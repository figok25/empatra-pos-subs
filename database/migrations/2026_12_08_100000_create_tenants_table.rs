use laravel::db::{AnyTransaction, col};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tenants", |table| {
            table.id();
            table.string("name");
            table.string("slug").length(63).unique();
            table.string("status").length(20);
            table.timestamps();

            table.check("tenants_status_check", col("status").is_in(["active", "suspended"]));
        })
        .await
}
