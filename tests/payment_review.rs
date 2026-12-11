use app::actions;
use app::models::{
    AuditLog, BillingPeriod, Invoice, InvoiceStatus, PaymentStatus, Plan, PlatformPayment, PlatformSetting,
    Subscription, SubscriptionStatus, Tenant, User,
};
use laravel::numeric::Decimal;
use laravel::storage;
use laravel::testing::prelude::*;

struct Case {
    super_admin: User,
    tenant: Tenant,
    invoice: Invoice,
    payment: PlatformPayment,
}

async fn case_around(tenant: Tenant, invoice: Invoice) -> laravel::Result<Case> {
    let super_admin = User::factory().create().await?;
    let payment = PlatformPayment::factory()
        .for_(PlatformPayment::invoice, &invoice)
        .for_(PlatformPayment::tenant, &tenant)
        .create()
        .await?;

    Ok(Case {
        super_admin,
        tenant,
        invoice,
        payment,
    })
}

async fn case() -> laravel::Result<Case> {
    let tenant = Tenant::factory().create().await?;
    let invoice = Invoice::factory().for_(Invoice::tenant, &tenant).create().await?;

    case_around(tenant, invoice).await
}

fn approve(case: &Case) -> String {
    format!("/platform/payments/{}/approve", case.payment.id)
}

fn open_subscriptions(subscriptions: &[Subscription]) -> usize {
    subscriptions
        .iter()
        .filter(|subscription| subscription.status.is_open())
        .count()
}

#[laravel::test]
async fn the_super_admin_lists_the_payments_to_review(app: Application) -> laravel::Result<()> {
    let case = case().await?;

    app.get("/platform/payments")
        .acting_as(&case.super_admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("platform/payments/Index")
        .has_count("payments", 1)
        .has_count("invoices", 1)
        .equals("payments.0.id", case.payment.id);

    app.get(format!("/platform/payments/{}", case.payment.id))
        .acting_as(&case.super_admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("platform/payments/Show")
        .equals("invoice.number", case.invoice.number.as_str());

    Ok(())
}

#[laravel::test]
async fn approving_pays_the_invoice_and_starts_a_subscription_from_its_terms(app: Application) -> laravel::Result<()> {
    let tenant = Tenant::factory().create().await?;
    let invoice = Invoice::factory()
        .for_(Invoice::tenant, &tenant)
        .create()
        .plan_name("Bisnis")
        .monthly_price(Decimal::from(249000))
        .amount(Decimal::from(249000))
        .max_outlets(3)
        .has_export(true)
        .await?;
    let case = case_around(tenant, invoice).await?;
    let cashier = User::factory().cashier(&case.tenant).create().await?;

    app.get("/kasir").acting_as(&cashier).await.assert_status(402);

    app.post(approve(&case))
        .acting_as(&case.super_admin)
        .await
        .assert_redirect_to("/platform/payments")
        .assert_session_has("status", "Pembayaran disetujui. Langganan tenant sudah diperpanjang.");

    let payment = PlatformPayment::find_or_fail(case.payment.id).await?;
    assert_eq!(payment.status, PaymentStatus::Verified);
    assert_eq!(payment.reviewed_by, Some(case.super_admin.id));
    assert!(payment.reviewed_at.is_some());
    assert_eq!(
        Invoice::find_or_fail(case.invoice.id).await?.status,
        InvoiceStatus::Paid
    );

    let subscriptions = Subscription::query().get().await?;
    assert_eq!(subscriptions.len(), 1);

    let subscription = &subscriptions[0];
    assert_eq!(subscription.status, SubscriptionStatus::Active);
    assert_eq!(subscription.tenant_id, case.tenant.id);
    assert_eq!(subscription.plan_name, "Bisnis");
    assert_eq!(subscription.price, Decimal::from(249000));
    assert_eq!(subscription.max_outlets, Some(3));
    assert!(subscription.has_export);
    assert_eq!(subscription.ends_at, subscription.starts_at.plus(1.month()));

    app.get("/kasir").acting_as(&cashier).await.assert_ok();

    let entries = AuditLog::query().get().await?;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].action, "payment.verified");
    assert_eq!(entries[0].tenant_id, None);
    assert_eq!(entries[0].details["subscription_id"], subscription.id);

    Ok(())
}

#[laravel::test]
async fn a_yearly_invoice_buys_twelve_months(app: Application) -> laravel::Result<()> {
    let tenant = Tenant::factory().create().await?;
    let invoice = Invoice::factory()
        .for_(Invoice::tenant, &tenant)
        .create()
        .period(BillingPeriod::Yearly)
        .await?;
    let case = case_around(tenant, invoice).await?;

    app.post(approve(&case))
        .acting_as(&case.super_admin)
        .await
        .assert_redirect_to("/platform/payments");

    let subscription = Subscription::query().first().await?.expect("the subscription");
    assert_eq!(subscription.ends_at, subscription.starts_at.plus(12.months()));

    Ok(())
}

#[laravel::test]
async fn a_running_trial_ends_now_and_its_days_are_not_carried(app: Application) -> laravel::Result<()> {
    let case = case().await?;
    let trial = Subscription::factory()
        .for_(Subscription::tenant, &case.tenant)
        .create()
        .await?;

    app.post(approve(&case))
        .acting_as(&case.super_admin)
        .await
        .assert_redirect_to("/platform/payments");

    let trial = Subscription::find_or_fail(trial.id).await?;
    assert_eq!(trial.status, SubscriptionStatus::Expired);
    assert!(trial.ends_at.is_past());

    let subscriptions = Subscription::query().get().await?;
    assert_eq!(subscriptions.len(), 2);
    assert_eq!(open_subscriptions(&subscriptions), 1);

    let paid = subscriptions
        .iter()
        .find(|subscription| subscription.id != trial.id)
        .expect("the new period");
    assert_eq!(paid.status, SubscriptionStatus::Active);
    assert_eq!(paid.ends_at, paid.starts_at.plus(1.month()));

    Ok(())
}

#[laravel::test]
async fn paying_early_adds_the_remaining_time_to_the_new_period(app: Application) -> laravel::Result<()> {
    let case = case().await?;
    let current = Subscription::factory()
        .for_(Subscription::tenant, &case.tenant)
        .active()
        .create()
        .await?;

    app.post(approve(&case))
        .acting_as(&case.super_admin)
        .await
        .assert_redirect_to("/platform/payments");

    let closed = Subscription::find_or_fail(current.id).await?;
    assert_eq!(closed.status, SubscriptionStatus::Expired);
    assert!(closed.ends_at.is_past());

    let subscriptions = Subscription::query().get().await?;
    assert_eq!(open_subscriptions(&subscriptions), 1);

    let paid = subscriptions
        .iter()
        .find(|subscription| subscription.id != current.id)
        .expect("the new period");
    assert_eq!(paid.ends_at, current.ends_at.plus(1.month()));

    Ok(())
}

#[laravel::test]
async fn paying_after_the_end_starts_a_fresh_period_and_keeps_the_old_end_date(
    app: Application,
) -> laravel::Result<()> {
    let case = case().await?;
    let old = Subscription::factory()
        .for_(Subscription::tenant, &case.tenant)
        .active()
        .ended_days_ago(5)
        .create()
        .await?;

    app.post(approve(&case))
        .acting_as(&case.super_admin)
        .await
        .assert_redirect_to("/platform/payments");

    let old_after = Subscription::find_or_fail(old.id).await?;
    assert_eq!(old_after.status, SubscriptionStatus::Expired);
    assert_eq!(old_after.ends_at, old.ends_at);

    let paid = Subscription::query()
        .filter(Subscription::status.eq(SubscriptionStatus::Active))
        .first()
        .await?
        .expect("the new period");
    assert_eq!(paid.ends_at, paid.starts_at.plus(1.month()));

    Ok(())
}

#[laravel::test]
async fn the_invoice_terms_win_over_later_plan_edits(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    let plan = Plan::factory()
        .create()
        .name("Starter")
        .price(Decimal::from(99000))
        .await?;
    PlatformSetting::factory().create().await?;
    let invoice = actions::issue_invoice(&super_admin, &tenant, &plan, BillingPeriod::Monthly).await?;
    let payment = PlatformPayment::factory()
        .for_(PlatformPayment::invoice, &invoice)
        .for_(PlatformPayment::tenant, &tenant)
        .create()
        .await?;

    app.put(format!("/platform/plans/{}", plan.id))
        .acting_as(&super_admin)
        .form([
            ("name", "Starter Baru"),
            ("price", "150000"),
            ("max_outlets", "9"),
            ("has_export", "on"),
            ("is_active", "on"),
        ])
        .await
        .assert_redirect_to("/platform/plans");

    app.post(format!("/platform/payments/{}/approve", payment.id))
        .acting_as(&super_admin)
        .await
        .assert_redirect_to("/platform/payments");

    let subscription = Subscription::query().first().await?.expect("the subscription");
    assert_eq!(subscription.plan_name, "Starter");
    assert_eq!(subscription.price, Decimal::from(99000));
    assert_eq!(subscription.max_outlets, plan.max_outlets);
    assert!(!subscription.has_export);

    Ok(())
}

#[laravel::test]
async fn a_payment_can_only_be_reviewed_once(app: Application) -> laravel::Result<()> {
    let case = case().await?;

    app.post(approve(&case))
        .acting_as(&case.super_admin)
        .await
        .assert_redirect_to("/platform/payments");

    app.post(approve(&case))
        .acting_as(&case.super_admin)
        .await
        .assert_status(409);

    app.post(format!("/platform/payments/{}/reject", case.payment.id))
        .acting_as(&case.super_admin)
        .form([("reason", "Terlambat")])
        .await
        .assert_status(409);

    assert_eq!(Subscription::query().get().await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn a_voided_invoice_cannot_be_approved(app: Application) -> laravel::Result<()> {
    let tenant = Tenant::factory().create().await?;
    let invoice = Invoice::factory()
        .for_(Invoice::tenant, &tenant)
        .create()
        .status(InvoiceStatus::Voided)
        .await?;
    let case = case_around(tenant, invoice).await?;

    app.post(approve(&case))
        .acting_as(&case.super_admin)
        .await
        .assert_status(409);

    assert_eq!(Subscription::query().get().await?.len(), 0);
    assert_eq!(
        PlatformPayment::find_or_fail(case.payment.id).await?.status,
        PaymentStatus::Submitted
    );

    Ok(())
}

#[laravel::test]
async fn rejecting_needs_a_reason_and_keeps_the_invoice_unpaid(app: Application) -> laravel::Result<()> {
    let case = case().await?;
    let admin = User::factory().tenant_admin(&case.tenant).create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &case.tenant)
        .create()
        .await?;
    let reject = format!("/platform/payments/{}/reject", case.payment.id);

    app.post(&reject)
        .acting_as(&case.super_admin)
        .form([("reason", "")])
        .await
        .assert_invalid(&["reason"]);

    app.post(&reject)
        .acting_as(&case.super_admin)
        .form([("reason", "Nominal transfer tidak sesuai")])
        .await
        .assert_redirect_to("/platform/payments")
        .assert_session_has("status", "Pembayaran ditolak. Tenant bisa mengirim bukti baru.");

    let payment = PlatformPayment::find_or_fail(case.payment.id).await?;
    assert_eq!(payment.status, PaymentStatus::Rejected);
    assert_eq!(
        payment.rejection_reason.as_deref(),
        Some("Nominal transfer tidak sesuai")
    );
    assert_eq!(payment.reviewed_by, Some(case.super_admin.id));
    assert_eq!(
        Invoice::find_or_fail(case.invoice.id).await?.status,
        InvoiceStatus::Unpaid
    );
    assert_eq!(Subscription::query().get().await?.len(), 1);

    let entries = AuditLog::query().get().await?;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].action, "payment.rejected");

    app.get(format!("/admin/billing/{}", case.invoice.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("payments.0.rejection_reason", "Nominal transfer tidak sesuai")
        .equals("canPay", true);

    Ok(())
}

#[laravel::test]
async fn an_invoice_with_a_proof_waiting_cannot_be_voided(app: Application) -> laravel::Result<()> {
    let case = case().await?;
    let void = format!("/platform/invoices/{}/void", case.invoice.id);

    app.post(&void).acting_as(&case.super_admin).await.assert_status(409);
    assert_eq!(
        Invoice::find_or_fail(case.invoice.id).await?.status,
        InvoiceStatus::Unpaid
    );

    app.post(format!("/platform/payments/{}/reject", case.payment.id))
        .acting_as(&case.super_admin)
        .form([("reason", "Salah rekening")])
        .await
        .assert_redirect_to("/platform/payments");

    app.post(&void)
        .acting_as(&case.super_admin)
        .await
        .assert_redirect_to("/platform/invoices");

    Ok(())
}

#[laravel::test]
async fn the_super_admin_can_open_the_proof_a_tenant_uploaded(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let tenant = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &tenant)
        .create()
        .await?;
    let admin = User::factory().tenant_admin(&tenant).create().await?;
    let super_admin = User::factory().create().await?;
    let invoice = Invoice::factory().for_(Invoice::tenant, &tenant).create().await?;

    app.post(format!("/admin/billing/{}/payments", invoice.id))
        .acting_as(&admin)
        .attach(
            "proof",
            laravel::http::client::Attachment::fake_image("bukti.png", 32, 32),
        )
        .await
        .assert_redirect_to(format!("/admin/billing/{}", invoice.id));

    let payment = PlatformPayment::query().first().await?.expect("the payment");

    app.get(format!("/platform/payments/{}/proof", payment.id))
        .acting_as(&super_admin)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn only_the_super_admin_reviews_payments(app: Application) -> laravel::Result<()> {
    let case = case().await?;
    let admin = User::factory().tenant_admin(&case.tenant).create().await?;
    let cashier = User::factory().cashier(&case.tenant).create().await?;
    let id = case.payment.id;

    for user in [&admin, &cashier] {
        app.get("/platform/payments").acting_as(user).await.assert_forbidden();
        app.get(format!("/platform/payments/{id}"))
            .acting_as(user)
            .await
            .assert_forbidden();
        app.get(format!("/platform/payments/{id}/proof"))
            .acting_as(user)
            .await
            .assert_forbidden();
        app.post(format!("/platform/payments/{id}/approve"))
            .acting_as(user)
            .await
            .assert_forbidden();

        app.post(format!("/platform/payments/{id}/reject"))
            .acting_as(user)
            .form([("reason", "Diretas")])
            .await
            .assert_forbidden();
    }

    app.get("/platform/payments").await.assert_redirect_to("/login");

    assert_eq!(
        PlatformPayment::find_or_fail(id).await?.status,
        PaymentStatus::Submitted
    );
    assert_eq!(Subscription::query().get().await?.len(), 0);

    Ok(())
}
