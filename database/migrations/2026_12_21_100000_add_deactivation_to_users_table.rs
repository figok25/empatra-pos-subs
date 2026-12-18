use laravel::db::AnyTransaction;

/// `deactivated_at` is empty for everyone who exists today, so every current user stays able to sign in. The unique
/// index on `(tenant_id, id)` is the target of composite foreign keys from tenant tables (`user_outlets`): the
/// database skips row-level security when it checks a foreign key, so a key on `user_id` alone could point at a
/// user of another tenant. A super admin has no tenant, and a null in a unique index never conflicts.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.timestamp("deactivated_at").nullable();

            table.unique(["tenant_id", "id"]);
        })
        .await
}
