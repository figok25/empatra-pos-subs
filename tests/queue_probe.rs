use app::jobs::QueueProbe;
use laravel::queue;
use laravel::storage;
use laravel::testing::prelude::*;

fn probe(name: &str) -> QueueProbe {
    QueueProbe {
        name: name.to_string(),
        message: "hello".to_string(),
    }
}

#[laravel::test]
async fn dispatching_queues_the_job_with_its_data(_app: Application) -> laravel::Result<()> {
    let queue = queue::fake();

    probe("queued").dispatch().await?;

    queue.assert_pushed_times::<QueueProbe>(1);
    queue.assert_pushed_where::<QueueProbe>(|job| job.name == "queued" && job.message == "hello");

    Ok(())
}

#[laravel::test]
async fn the_job_writes_its_output_when_handled(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;

    app.job(probe("handled")).await.assert_succeeded();

    disk.assert_contents("queue-probe/handled.txt", "hello|tenant=none")
        .await;

    Ok(())
}

#[laravel::test]
async fn the_dispatching_context_reaches_the_job(_app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;

    laravel::context::add("tenant", "acme".to_string());

    // Tests run jobs on the sync connection, so this checks the job reads the
    // context. Crossing a real worker is checked by hand with `queue:probe`.
    probe("context").dispatch().await?;

    disk.assert_contents("queue-probe/context.txt", "hello|tenant=acme")
        .await;

    Ok(())
}

#[laravel::test]
async fn the_probe_command_queues_the_job(app: Application) {
    let queue = queue::fake();

    app.command("queue:probe manual").await.assert_successful();

    queue.assert_pushed_where::<QueueProbe>(|job| job.name == "manual");
}
