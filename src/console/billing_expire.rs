use laravel::console::{Console, command};

use crate::jobs::ExpireOverdue;

/// Queue the job that expires overdue invoices and finished subscriptions, as the scheduler does every night.
#[command("billing:expire")]
async fn billing_expire(console: &mut Console) -> laravel::Result<()> {
    ExpireOverdue.dispatch().await?;
    console.line("Job ExpireOverdue dikirim ke antrean.");

    Ok(())
}
