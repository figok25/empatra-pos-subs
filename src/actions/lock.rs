use laravel::db::{self, col};
use laravel::prelude::*;

/// Locks an invoice row until the surrounding transaction ends. Everything that changes an invoice or judges a
/// proof for it (submitting, approving, rejecting, voiding, expiring) takes this lock first and then reads the
/// invoice again, so two of them can never act on a stale picture: a proof cannot be filed for an invoice that is
/// being voided at the same moment, and a payment cannot be approved while it is being rejected.
pub(crate) async fn lock_invoice(id: u64) -> laravel::Result<()> {
    db::table("invoices")
        .filter(col("id").eq(id as i64))
        .lock_for_update()
        .value::<i64>("id")
        .await?
        .or_abort(404)?;

    Ok(())
}

/// Locks a tenant row until the surrounding transaction ends, so two requests that concern the same tenant (such as
/// two invoice requests from a double click) take turns.
pub(crate) async fn lock_tenant(id: u64) -> laravel::Result<()> {
    db::table("tenants")
        .filter(col("id").eq(id as i64))
        .lock_for_update()
        .value::<i64>("id")
        .await?
        .or_abort(404)?;

    Ok(())
}
