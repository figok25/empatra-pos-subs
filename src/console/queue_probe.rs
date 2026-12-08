use laravel::console::{Console, command};

use crate::jobs::QueueProbe;

/// Dispatch a probe job to check that the queue worker is running.
#[command("queue:probe")]
pub async fn queue_probe(
    /// The name used for the probe's output file.
    name: String,
    console: &mut Console,
) -> laravel::Result<()> {
    laravel::context::add("tenant", "probe-tenant".to_string());

    QueueProbe {
        name: name.clone(),
        message: "hello from the queue".to_string(),
    }
    .dispatch()
    .await?;

    console.info(format!(
        "Queued. Once the worker runs it, see storage/app/private/queue-probe/{name}.txt"
    ));

    Ok(())
}
