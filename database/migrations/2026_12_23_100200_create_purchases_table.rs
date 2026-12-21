use laravel::db::AnyTransaction;

use crate::tenant_table;

/// Tenant table. A purchase is a draft until its goods are received: a draft may be edited and deleted and has no
/// number; receiving it gives it its number (`PUR-2026-000001`, unique within the tenant), adds the stock, and makes
/// it final. Not append-only, because `status` changes (draft to received, later voided). `total` is the sum of
/// the lines' `line_total`, kept so the list need not add the lines up.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("purchases", |table| {
            table.id();
            table.foreign_id("tenant_id").references("tenants").restrict_on_delete();
            table.string("number").length(30).nullable();
            table.foreign_id("supplier_id");
            table.foreign_id("warehouse_id");
            table.date("purchased_on");
            table.date("due_on").nullable();
            table.text("note").nullable();
            table.decimal("total", 14, 2).default(0);
            table.string("status").length(10).default("draft");
            table.foreign_id("created_by_id").nullable().references("users").null_on_delete();
            table.foreign_id("received_by_id").nullable().references("users").null_on_delete();
            table.timestamp("received_at").nullable();
            table.timestamps();

            table.unique(["tenant_id", "number"]);
            table.index(["tenant_id", "purchased_on"]);
            table
                .foreign(["tenant_id", "supplier_id"])
                .references("suppliers", ["tenant_id", "id"])
                .restrict_on_delete();
            table
                .foreign(["tenant_id", "warehouse_id"])
                .references("warehouses", ["tenant_id", "id"])
                .restrict_on_delete();
        })
        .await?;

    for statement in [
        "alter table purchases add constraint purchases_status_valid check (status in ('draft', 'received', 'voided'))",
        // A draft has no number; every other status has one.
        "alter table purchases add constraint purchases_number_matches_status check (\
            (status = 'draft' and number is null) or (status <> 'draft' and number is not null))",
        "alter table purchases add constraint purchases_total_not_negative check (total >= 0)",
        "alter table purchases add constraint purchases_due_not_before_purchase check (\
            due_on is null or due_on >= purchased_on)",
    ] {
        tx.query(statement).statement().await?;
    }

    tenant_table::secure(tx, "purchases").await
}
