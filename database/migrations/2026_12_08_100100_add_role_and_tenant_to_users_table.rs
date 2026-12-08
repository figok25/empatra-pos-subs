use laravel::db::{AnyTransaction, col};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("role").length(20).nullable();
            table.foreign_id("tenant_id").nullable().references("tenants").restrict_on_delete();
            table.index("tenant_id");
        })
        .await?;

    // Every user that exists before this migration comes from Phase 0, when there were no tenants, so they
    // become platform users. The column gets no default, so a new user must always be given a role explicitly.
    tx.query("update users set role = 'super_admin'").statement().await?;

    tx.schema()
        .alter("users", |table| {
            table.string("role").length(20).change();
        })
        .await?;

    tx.schema()
        .alter("users", |table| {
            table.check(
                "users_role_check",
                col("role").is_in(["super_admin", "tenant_admin", "cashier"]),
            );
            table.check(
                "users_role_tenant_check",
                (col("role").eq("super_admin") & col("tenant_id").is_null())
                    | (col("role").ne("super_admin") & col("tenant_id").is_not_null()),
            );
        })
        .await
}
