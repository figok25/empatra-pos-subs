use laravel::db::AnyTransaction;

use crate::tenant_table;

/// Tenant table. A unit is a name and its abbreviation ("Kilogram", "kg"), with no conversion between units.
/// Both are unique within the tenant whatever the letter case.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("units", |table| {
            table.id();
            table.foreign_id("tenant_id").references("tenants").restrict_on_delete();
            table.string("name");
            table.string("abbreviation").length(20);
            table.boolean("is_active").default(true);
            table.timestamps();

            table.index(["tenant_id", "is_active"]);
        })
        .await?;

    tx.query("create unique index units_tenant_name_unique on units (tenant_id, lower(name))")
        .statement()
        .await?;
    tx.query("create unique index units_tenant_abbreviation_unique on units (tenant_id, lower(abbreviation))")
        .statement()
        .await?;

    tenant_table::secure(tx, "units").await
}
