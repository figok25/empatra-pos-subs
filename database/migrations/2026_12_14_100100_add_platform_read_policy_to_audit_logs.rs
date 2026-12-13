use laravel::db::AnyTransaction;

/// Platform entries have no tenant, so the tenant policy never lets anyone read them. This policy lets the
/// platform activity page read them, but only inside `AuditLog::within_platform_scope`, which sets `app.scope`.
/// A query that forgets the scope still reads nothing.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "create policy audit_logs_platform_select on audit_logs for select
            using (tenant_id is null and current_setting('app.scope', true) = 'platform')",
    )
    .statement()
    .await?;

    Ok(())
}
