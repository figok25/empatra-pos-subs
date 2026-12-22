use laravel::db::AnyTransaction;

use crate::tenant_table;

/// Tenant table. A sale is complete from the moment it is saved (paid in full, stock already taken): there is no
/// draft. It is never edited; only `status` changes, once, when it is voided (patch 4.7). `number` is the document
/// number (`SAL-2026-000001`). `idempotency_key` is chosen by the client for each attempt to sell, so a resent
/// request finds the sale it already made instead of selling twice (D91).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("sales", |table| {
            table.id();
            table.foreign_id("tenant_id").references("tenants").restrict_on_delete();
            table.string("number").length(30);
            table.string("idempotency_key").length(64);
            table.foreign_id("outlet_id");
            table.foreign_id("warehouse_id");
            table.foreign_id("member_id").nullable();
            table.decimal("total", 14, 2);
            table.string("status").length(10).default("completed");
            table.foreign_id("created_by_id").nullable().references("users").null_on_delete();
            table.timestamps();

            table.unique(["tenant_id", "number"]);
            table.unique(["tenant_id", "idempotency_key"]);
            table.index(["tenant_id", "created_at"]);
            table.index(["tenant_id", "outlet_id"]);
            table
                .foreign(["tenant_id", "outlet_id"])
                .references("outlets", ["tenant_id", "id"])
                .restrict_on_delete();
            table
                .foreign(["tenant_id", "warehouse_id"])
                .references("warehouses", ["tenant_id", "id"])
                .restrict_on_delete();
            table
                .foreign(["tenant_id", "member_id"])
                .references("members", ["tenant_id", "id"])
                .restrict_on_delete();
        })
        .await?;

    for statement in [
        "alter table sales add constraint sales_status_valid check (status in ('completed', 'voided'))",
        "alter table sales add constraint sales_total_positive check (total > 0)",
        "alter table sales add constraint sales_key_length check (char_length(idempotency_key) between 16 and 64)",
    ] {
        tx.query(statement).statement().await?;
    }

    tenant_table::secure(tx, "sales").await
}
