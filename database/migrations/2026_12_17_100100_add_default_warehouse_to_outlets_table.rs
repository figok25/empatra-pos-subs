use laravel::db::AnyTransaction;

/// The foreign key is composite, `(tenant_id, default_warehouse_id)`: the database skips row-level security when
/// it checks a foreign key, so a key on the id alone would let an outlet of one tenant point at the warehouse of
/// another. With no warehouse chosen the key is not checked.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("outlets", |table| {
            table.foreign_id("default_warehouse_id").nullable();

            table
                .foreign(["tenant_id", "default_warehouse_id"])
                .references("warehouses", ["tenant_id", "id"])
                .restrict_on_delete();
        })
        .await
}
