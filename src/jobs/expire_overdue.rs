use laravel::queue::{Queueable, job};

use crate::actions;

/// Runs `actions::expire_overdue`. It reads only platform tables, so it needs no tenant.
#[derive(Queueable)]
pub struct ExpireOverdue;

#[job]
impl ExpireOverdue {
    pub async fn handle(self) -> laravel::Result<()> {
        actions::expire_overdue().await?;

        Ok(())
    }
}
