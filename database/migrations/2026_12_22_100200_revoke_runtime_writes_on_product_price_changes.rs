use laravel::db::AnyTransaction;

use crate::tenant_table;

/// `product_price_changes` was secured before `secure_append_only` took `update` and `delete` away from
/// `empatra_runtime` (finding of patch 3.7, decision D96). This does it for the table that already exists.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tenant_table::revoke_runtime_writes(tx, "product_price_changes").await
}
