use app::actions::{self, Expired};
use app::jobs::ExpireOverdue;
use app::models::{AuditLog, Invoice, InvoiceStatus, PlatformPayment, Subscription, SubscriptionStatus, Tenant, User};
use laravel::testing::prelude::*;

fn days_ago(days: i32) -> laravel::time::ZonedDateTime {
    laravel::now().minus(days.days())
}

#[laravel::test]
async fn an_overdue_unpaid_invoice_expires_and_the_others_do_not(_app: Application) -> laravel::Result<()> {
    let overdue = Invoice::factory().create().due_at(days_ago(1)).await?;
    let not_due = Invoice::factory().create().await?;
    let paid = Invoice::factory().paid().create().due_at(days_ago(1)).await?;
    let voided = Invoice::factory()
        .create()
        .status(InvoiceStatus::Voided)
        .due_at(days_ago(1))
        .await?;

    let expired = actions::expire_overdue().await?;

    assert_eq!(
        expired,
        Expired {
            invoices: 1,
            subscriptions: 0
        }
    );
    assert_eq!(Invoice::find_or_fail(overdue.id).await?.status, InvoiceStatus::Expired);
    assert_eq!(Invoice::find_or_fail(not_due.id).await?.status, InvoiceStatus::Unpaid);
    assert_eq!(Invoice::find_or_fail(paid.id).await?.status, InvoiceStatus::Paid);
    assert_eq!(Invoice::find_or_fail(voided.id).await?.status, InvoiceStatus::Voided);

    Ok(())
}

#[laravel::test]
async fn an_invoice_with_a_proof_waiting_is_not_expired_but_a_rejected_one_is(
    _app: Application,
) -> laravel::Result<()> {
    let tenant = Tenant::factory().create().await?;
    let waiting = Invoice::factory()
        .for_(Invoice::tenant, &tenant)
        .create()
        .due_at(days_ago(2))
        .await?;
    let rejected = Invoice::factory()
        .for_(Invoice::tenant, &tenant)
        .create()
        .due_at(days_ago(2))
        .await?;
    PlatformPayment::factory()
        .for_(PlatformPayment::invoice, &waiting)
        .for_(PlatformPayment::tenant, &tenant)
        .create()
        .await?;
    PlatformPayment::factory()
        .for_(PlatformPayment::invoice, &rejected)
        .for_(PlatformPayment::tenant, &tenant)
        .rejected()
        .create()
        .await?;

    let expired = actions::expire_overdue().await?;

    assert_eq!(expired.invoices, 1);
    assert_eq!(Invoice::find_or_fail(waiting.id).await?.status, InvoiceStatus::Unpaid);
    assert_eq!(Invoice::find_or_fail(rejected.id).await?.status, InvoiceStatus::Expired);

    Ok(())
}

#[laravel::test]
async fn finished_subscriptions_expire_and_running_ones_do_not(_app: Application) -> laravel::Result<()> {
    let ended_trial = Subscription::factory().ended_days_ago(1).create().await?;
    let ended_paid = Subscription::factory().active().ended_days_ago(40).create().await?;
    let running = Subscription::factory().active().create().await?;
    let already_expired = Subscription::factory().expired().ended_days_ago(5).create().await?;
    let canceled = Subscription::factory()
        .create()
        .status(SubscriptionStatus::Canceled)
        .starts_at(days_ago(20))
        .ends_at(days_ago(2))
        .await?;

    let expired = actions::expire_overdue().await?;

    assert_eq!(
        expired,
        Expired {
            invoices: 0,
            subscriptions: 2
        }
    );

    for (id, status) in [
        (ended_trial.id, SubscriptionStatus::Expired),
        (ended_paid.id, SubscriptionStatus::Expired),
        (running.id, SubscriptionStatus::Active),
        (already_expired.id, SubscriptionStatus::Expired),
        (canceled.id, SubscriptionStatus::Canceled),
    ] {
        assert_eq!(Subscription::find_or_fail(id).await?.status, status);
    }

    Ok(())
}

#[laravel::test]
async fn expiring_never_changes_what_a_tenant_may_do(app: Application) -> laravel::Result<()> {
    let in_grace = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &in_grace)
        .ended_days_ago(3)
        .create()
        .await?;
    let grace_cashier = User::factory().cashier(&in_grace).create().await?;

    let lapsed = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &lapsed)
        .ended_days_ago(10)
        .create()
        .await?;
    let lapsed_cashier = User::factory().cashier(&lapsed).create().await?;

    app.get("/kasir").acting_as(&grace_cashier).await.assert_ok();
    app.get("/kasir").acting_as(&lapsed_cashier).await.assert_status(402);

    assert_eq!(actions::expire_overdue().await?.subscriptions, 2);

    app.get("/kasir").acting_as(&grace_cashier).await.assert_ok();
    app.get("/kasir").acting_as(&lapsed_cashier).await.assert_status(402);

    Ok(())
}

#[laravel::test]
async fn each_change_is_a_system_audit_entry_and_a_second_run_changes_nothing(
    _app: Application,
) -> laravel::Result<()> {
    let invoice = Invoice::factory().create().due_at(days_ago(1)).await?;
    let subscription = Subscription::factory().ended_days_ago(1).create().await?;

    actions::expire_overdue().await?;

    let entries = AuditLog::query().get().await?;
    assert_eq!(entries.len(), 2);
    assert!(
        entries
            .iter()
            .all(|entry| entry.actor_id.is_none() && entry.tenant_id.is_none())
    );

    let invoice_entry = entries
        .iter()
        .find(|entry| entry.action == "invoice.expired")
        .expect("invoice entry");
    assert_eq!(invoice_entry.subject_id, invoice.id);
    assert_eq!(invoice_entry.details["tenant_id"], invoice.tenant_id);

    let subscription_entry = entries
        .iter()
        .find(|entry| entry.action == "subscription.expired")
        .expect("subscription entry");
    assert_eq!(subscription_entry.subject_id, subscription.id);

    let again = actions::expire_overdue().await?;

    assert_eq!(
        again,
        Expired {
            invoices: 0,
            subscriptions: 0
        }
    );
    assert_eq!(AuditLog::query().get().await?.len(), 2);

    Ok(())
}

#[laravel::test]
async fn the_job_runs_the_expiry(app: Application) -> laravel::Result<()> {
    let invoice = Invoice::factory().create().due_at(days_ago(1)).await?;

    app.job(ExpireOverdue).await.assert_succeeded();

    assert_eq!(Invoice::find_or_fail(invoice.id).await?.status, InvoiceStatus::Expired);

    Ok(())
}

#[laravel::test]
async fn the_command_queues_the_job(app: Application) -> laravel::Result<()> {
    let invoice = Invoice::factory().create().due_at(days_ago(1)).await?;

    app.command("billing:expire")
        .await
        .assert_successful()
        .assert_output_contains("Job ExpireOverdue dikirim ke antrean.");

    assert_eq!(Invoice::find_or_fail(invoice.id).await?.status, InvoiceStatus::Expired);

    Ok(())
}

#[laravel::test]
async fn the_scheduler_runs_the_job_every_night(app: Application) -> laravel::Result<()> {
    app.command("schedule:list")
        .await
        .assert_successful()
        .assert_output_contains("ExpireOverdue")
        .assert_output_contains("0 19 * * *");

    Ok(())
}
