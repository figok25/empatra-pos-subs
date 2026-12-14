use app::actions;
use app::models::{
    AuditLog, Invoice, InvoiceStatus, PaymentStatus, PlatformPayment, Subscription, SubscriptionStatus, Tenant, User,
};
use laravel::testing::prelude::*;

fn days_ago(days: i32) -> laravel::time::ZonedDateTime {
    laravel::now().minus(days.days())
}

/// A proof waiting on an invoice that is no longer unpaid. The app no longer lets this happen, but it can exist
/// in data made by earlier versions, so the Super Admin must be able to clear it.
async fn stuck_proof(status: InvoiceStatus) -> laravel::Result<(Tenant, Invoice, PlatformPayment)> {
    let tenant = Tenant::factory().create().await?;
    let invoice = Invoice::factory()
        .for_(Invoice::tenant, &tenant)
        .create()
        .status(status)
        .await?;
    let payment = PlatformPayment::factory()
        .for_(PlatformPayment::invoice, &invoice)
        .for_(PlatformPayment::tenant, &tenant)
        .create()
        .await?;

    Ok((tenant, invoice, payment))
}

#[laravel::test]
async fn a_stuck_proof_on_a_voided_invoice_cannot_be_approved(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let (tenant, invoice, payment) = stuck_proof(InvoiceStatus::Voided).await?;

    app.post(format!("/platform/payments/{}/approve", payment.id))
        .acting_as(&super_admin)
        .await
        .assert_status(409);

    assert_eq!(Invoice::find_or_fail(invoice.id).await?.status, InvoiceStatus::Voided);
    assert_eq!(
        PlatformPayment::find_or_fail(payment.id).await?.status,
        PaymentStatus::Submitted
    );
    let subscriptions = Subscription::query()
        .filter(Subscription::tenant_id.eq(tenant.id) & Subscription::status.eq(SubscriptionStatus::Active))
        .get()
        .await?;
    assert!(subscriptions.is_empty());

    Ok(())
}

#[laravel::test]
async fn a_stuck_proof_can_be_rejected_to_clear_it(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;

    for status in [InvoiceStatus::Voided, InvoiceStatus::Expired] {
        let (_, invoice, payment) = stuck_proof(status).await?;

        app.post(format!("/platform/payments/{}/reject", payment.id))
            .acting_as(&super_admin)
            .form([("reason", "Invoice sudah tidak berlaku.")])
            .await
            .assert_redirect_to("/platform/payments");

        let payment = PlatformPayment::find_or_fail(payment.id).await?;
        assert_eq!(payment.status, PaymentStatus::Rejected);
        assert_eq!(
            payment.rejection_reason.as_deref(),
            Some("Invoice sudah tidak berlaku.")
        );
        assert_eq!(Invoice::find_or_fail(invoice.id).await?.status, status);
    }

    assert_eq!(
        AuditLog::query()
            .filter(AuditLog::action.eq("payment.rejected"))
            .get()
            .await?
            .len(),
        2
    );

    Ok(())
}

#[laravel::test]
async fn the_payment_page_only_offers_approval_while_the_invoice_is_unpaid(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let (_, _, voided) = stuck_proof(InvoiceStatus::Voided).await?;
    let (_, _, open) = stuck_proof(InvoiceStatus::Unpaid).await?;

    app.get(format!("/platform/payments/{}", voided.id))
        .acting_as(&super_admin)
        .await
        .assert_inertia()
        .equals("canApprove", false);
    app.get(format!("/platform/payments/{}", open.id))
        .acting_as(&super_admin)
        .await
        .assert_inertia()
        .equals("canApprove", true);

    Ok(())
}

#[laravel::test]
async fn a_proof_that_was_already_reviewed_cannot_be_reviewed_again(_app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let (_, invoice, payment) = stuck_proof(InvoiceStatus::Unpaid).await?;

    actions::reject_payment(&super_admin, payment.id, "Buram.".to_string()).await?;

    assert!(actions::approve_payment(&super_admin, payment.id).await.is_err());
    assert!(
        actions::reject_payment(&super_admin, payment.id, "Lagi.".to_string())
            .await
            .is_err()
    );
    assert_eq!(Invoice::find_or_fail(invoice.id).await?.status, InvoiceStatus::Unpaid);

    Ok(())
}

#[laravel::test]
async fn the_nightly_job_leaves_a_voided_invoice_and_one_with_a_proof_alone(_app: Application) -> laravel::Result<()> {
    let tenant = Tenant::factory().create().await?;
    let waiting = Invoice::factory()
        .for_(Invoice::tenant, &tenant)
        .create()
        .due_at(days_ago(1))
        .await?;
    PlatformPayment::factory()
        .for_(PlatformPayment::invoice, &waiting)
        .for_(PlatformPayment::tenant, &tenant)
        .create()
        .await?;
    let voided = Invoice::factory()
        .for_(Invoice::tenant, &tenant)
        .create()
        .due_at(days_ago(1))
        .status(InvoiceStatus::Voided)
        .await?;
    let plain = Invoice::factory()
        .for_(Invoice::tenant, &tenant)
        .create()
        .due_at(days_ago(1))
        .await?;

    actions::expire_overdue().await?;

    assert_eq!(Invoice::find_or_fail(waiting.id).await?.status, InvoiceStatus::Unpaid);
    assert_eq!(Invoice::find_or_fail(voided.id).await?.status, InvoiceStatus::Voided);
    assert_eq!(Invoice::find_or_fail(plain.id).await?.status, InvoiceStatus::Expired);

    Ok(())
}
