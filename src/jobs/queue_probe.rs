use laravel::context;
use laravel::queue::{Queueable, job};
use laravel::storage;

/// Phase 0 probe: proves that a worker runs a job and that the tenant in the
/// dispatching context reaches it. Delete it once real jobs exist.
#[derive(Queueable)]
pub struct QueueProbe {
    pub name: String,
    pub message: String,
}

#[job]
impl QueueProbe {
    async fn handle(self) -> laravel::Result<()> {
        let tenant: Option<String> = context::get("tenant");
        let tenant = tenant.unwrap_or_else(|| "none".to_string());

        storage::put(
            &format!("queue-probe/{}.txt", self.name),
            format!("{}|tenant={tenant}", self.message),
        )
        .await?;

        Ok(())
    }
}
