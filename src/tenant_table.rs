//! The one place that turns a new table into a tenant table. Every business table runs `secure` at the end of
//! its own migration, so no table can ship without row-level security. See `docs/tenant-isolation.md`.

use laravel::db::AnyTransaction;
use laravel::db::sqlx::AssertSqlSafe;

/// Makes `table` a tenant table. It must already have a `tenant_id` column (`NOT NULL`, a foreign key to
/// `tenants`) and an `id` sequence named `<table>_id_seq`. This:
///
/// - turns row-level security on and forces it, so even the table's owner is held to the policy;
/// - lets a row be seen and written only when its `tenant_id` equals `app.tenant_id`;
/// - adds a unique index on `(tenant_id, id)`, which child tables use as the target of a composite foreign key
///   (the database skips row-level security when it checks a foreign key, so only a composite key stops a row of
///   one tenant from pointing at a row of another);
/// - gives the `empatra_app` role its table rights.
pub async fn secure(tx: &mut AnyTransaction<'_>, table: &str) -> laravel::Result<()> {
    apply(tx, table, "select, insert, update, delete").await
}

/// Like `secure`, for a table whose rows are only ever appended (a history): `empatra_app` may read its own
/// tenant's rows and insert, never update or delete.
///
/// It also takes `update` and `delete` away from `empatra_runtime`, the login the application connects with in
/// production (`docs/database-production.md`): by default that role holds every right on every table of the owner.
pub async fn secure_append_only(tx: &mut AnyTransaction<'_>, table: &str) -> laravel::Result<()> {
    apply(tx, table, "select, insert").await?;
    revoke_runtime_writes(tx, table).await
}

/// Takes `update` and `delete` on `table` away from `empatra_runtime`. The role exists only where production-style
/// roles were set up (staging, production), not in a local or test database that connects as a superuser, so the
/// statement runs only when the role is there. `secure_append_only` calls this; it is public for an append-only
/// table that was secured before the helper did.
pub async fn revoke_runtime_writes(tx: &mut AnyTransaction<'_>, table: &str) -> laravel::Result<()> {
    let statement = format!(
        "do $$ begin \
            if exists (select 1 from pg_roles where rolname = 'empatra_runtime') then \
                revoke update, delete on {table} from empatra_runtime; \
            end if; \
        end $$"
    );

    tx.query(AssertSqlSafe(statement.as_str())).statement().await?;

    Ok(())
}

async fn apply(tx: &mut AnyTransaction<'_>, table: &str, rights: &str) -> laravel::Result<()> {
    let nullif = "nullif(current_setting('app.tenant_id', true), '')::bigint";

    let statements = [
        format!("alter table {table} enable row level security"),
        format!("alter table {table} force row level security"),
        format!(
            "create policy tenant_isolation on {table} using (tenant_id = {nullif}) with check (tenant_id = {nullif})"
        ),
        format!("create unique index {table}_tenant_id_id_unique on {table} (tenant_id, id)"),
        format!("grant {rights} on {table} to empatra_app"),
        format!("grant usage, select on sequence {table}_id_seq to empatra_app"),
    ];

    for statement in &statements {
        tx.query(AssertSqlSafe(statement.as_str())).statement().await?;
    }

    Ok(())
}
