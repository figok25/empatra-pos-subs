use laravel::db::AnyTransaction;

/// An invoice keeps the plan's monthly price, limits, and features as they were when it was issued. Approving
/// the payment builds the subscription from the invoice, so editing the plan in between never changes what the
/// tenant paid for.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("invoices", |table| {
            table.decimal("monthly_price", 14, 2).nullable();
            table.integer("max_outlets").nullable();
            table.integer("max_users").nullable();
            table.integer("max_products").nullable();
            table.boolean("has_members").nullable();
            table.boolean("has_export").nullable();
            table.boolean("has_accounting_reports").nullable();
        })
        .await?;

    // Invoices that exist already take their terms from their plan, and a yearly amount covers ten months.
    tx.query(
        "update invoices set
            monthly_price = case when invoices.period = 'yearly' then invoices.amount / 10 else invoices.amount end,
            max_outlets = plans.max_outlets,
            max_users = plans.max_users,
            max_products = plans.max_products,
            has_members = plans.has_members,
            has_export = plans.has_export,
            has_accounting_reports = plans.has_accounting_reports
         from plans where plans.id = invoices.plan_id",
    )
    .statement()
    .await?;

    tx.schema()
        .alter("invoices", |table| {
            table.decimal("monthly_price", 14, 2).change();
            table.boolean("has_members").change();
            table.boolean("has_export").change();
            table.boolean("has_accounting_reports").change();
        })
        .await
}
