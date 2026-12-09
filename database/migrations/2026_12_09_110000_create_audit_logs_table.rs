use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("audit_logs", |table| {
            table.id();
            table.foreign_id("tenant_id").nullable().references("tenants").restrict_on_delete();
            table.foreign_id("actor_id").nullable().references("users").null_on_delete();
            table.string("action");
            table.string("subject_type");
            table.big_integer("subject_id");
            table.jsonb("details");
            table.timestamp("created_at").use_current();

            table.index(["tenant_id", "created_at"]);
            table.index(["subject_type", "subject_id"]);
        })
        .await?;

    for statement in [
        "alter table audit_logs enable row level security",
        "alter table audit_logs force row level security",
        "create policy audit_logs_select on audit_logs for select
            using (tenant_id = nullif(current_setting('app.tenant_id', true), '')::bigint)",
        "create policy audit_logs_insert on audit_logs for insert
            with check (tenant_id is null or tenant_id = nullif(current_setting('app.tenant_id', true), '')::bigint)",
        "grant select, insert on audit_logs to empatra_app",
        "grant usage, select on sequence audit_logs_id_seq to empatra_app",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
