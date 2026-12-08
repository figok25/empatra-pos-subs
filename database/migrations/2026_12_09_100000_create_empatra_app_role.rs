use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "do $$ begin
            if not exists (select 1 from pg_roles where rolname = 'empatra_app') then
                create role empatra_app nologin;
            end if;
        end $$",
    )
    .statement()
    .await?;

    Ok(())
}
