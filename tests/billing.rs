use app::models::{AuditLog, Invoice, InvoiceStatus, PaymentStatus, PlatformPayment, Subscription, Tenant, User};
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;

struct Shop {
    tenant: Tenant,
    admin: User,
    cashier: User,
    invoice: Invoice,
}

async fn shop() -> laravel::Result<Shop> {
    let tenant = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &tenant)
        .create()
        .await?;

    Ok(Shop {
        admin: User::factory().tenant_admin(&tenant).create().await?,
        cashier: User::factory().cashier(&tenant).create().await?,
        invoice: Invoice::factory().for_(Invoice::tenant, &tenant).create().await?,
        tenant,
    })
}

fn payments_path(invoice: &Invoice) -> String {
    format!("/admin/billing/{}/payments", invoice.id)
}

fn proof() -> Attachment {
    Attachment::fake_image("bukti.png", 64, 64)
}

/// A file that really starts like a PNG but is far over the 2 MB limit.
fn oversized() -> Attachment {
    let mut data = b"\x89PNG\r\n\x1a\n".to_vec();
    data.resize(3 * 1024 * 1024, 0);

    Attachment::from_data(data, "besar.png")
}

#[laravel::test]
async fn an_admin_sees_only_their_own_tenants_invoices(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    Invoice::factory().create().await?;
    PlatformPayment::factory()
        .for_(PlatformPayment::invoice, &shop.invoice)
        .for_(PlatformPayment::tenant, &shop.tenant)
        .create()
        .await?;

    app.get("/admin/billing")
        .acting_as(&shop.admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/billing/Index")
        .has_count("invoices", 1)
        .equals("invoices.0.id", shop.invoice.id)
        .has_count("payments", 1);

    Ok(())
}

#[laravel::test]
async fn an_unpaid_invoice_shows_the_bank_account_and_the_upload_form(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;

    app.get(format!("/admin/billing/{}", shop.invoice.id))
        .acting_as(&shop.admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/billing/Show")
        .equals("invoice.bank_name", "Bank Contoh")
        .equals("canPay", true);

    Ok(())
}

#[laravel::test]
async fn uploading_a_proof_records_it_without_paying_the_invoice(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let shop = shop().await?;

    app.post(payments_path(&shop.invoice))
        .acting_as(&shop.admin)
        .attach("proof", proof())
        .form([("note", "Transfer atas nama Budi")])
        .await
        .assert_redirect_to(format!("/admin/billing/{}", shop.invoice.id))
        .assert_session_has("status", "Bukti pembayaran terkirim dan menunggu verifikasi.");

    let payments = PlatformPayment::query().get().await?;
    assert_eq!(payments.len(), 1);

    let payment = &payments[0];
    assert_eq!(payment.status, PaymentStatus::Submitted);
    assert_eq!(payment.invoice_id, shop.invoice.id);
    assert_eq!(payment.tenant_id, shop.tenant.id);
    assert_eq!(payment.submitted_by, Some(shop.admin.id));
    assert_eq!(payment.note.as_deref(), Some("Transfer atas nama Budi"));
    assert_eq!(payment.proof_name, "bukti.png");
    assert_eq!(payment.proof_mime, "image/png");
    assert!(
        payment
            .proof_path
            .starts_with(&format!("billing-proofs/{}/", shop.tenant.id))
    );
    disk.assert_exists(&payment.proof_path).await;

    assert_eq!(
        Invoice::find_or_fail(shop.invoice.id).await?.status,
        InvoiceStatus::Unpaid
    );
    assert_eq!(Subscription::query().get().await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn submitting_a_proof_is_a_platform_audit_entry(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let shop = shop().await?;

    app.post(payments_path(&shop.invoice))
        .acting_as(&shop.admin)
        .attach("proof", proof())
        .await
        .assert_redirect_to(format!("/admin/billing/{}", shop.invoice.id));

    let entries = AuditLog::query().get().await?;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].action, "payment.submitted");
    assert_eq!(entries[0].actor_id, Some(shop.admin.id));
    assert_eq!(entries[0].tenant_id, None);
    assert_eq!(entries[0].details["tenant_id"], shop.tenant.id);

    Ok(())
}

#[laravel::test]
async fn a_pdf_proof_is_accepted(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let shop = shop().await?;
    let pdf = Attachment::from_data(b"%PDF-1.4\n%%EOF\n".to_vec(), "bukti.pdf");

    app.post(payments_path(&shop.invoice))
        .acting_as(&shop.admin)
        .attach("proof", pdf)
        .await
        .assert_redirect_to(format!("/admin/billing/{}", shop.invoice.id));

    let payment = PlatformPayment::query().first().await?.expect("the payment");
    assert_eq!(payment.proof_mime, "application/pdf");

    Ok(())
}

#[laravel::test]
async fn only_small_images_and_pdfs_are_accepted(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let shop = shop().await?;

    app.post(payments_path(&shop.invoice))
        .acting_as(&shop.admin)
        .attach("proof", Attachment::fake("catatan.txt", 10))
        .await
        .assert_invalid(&["proof"]);

    app.post(payments_path(&shop.invoice))
        .acting_as(&shop.admin)
        .attach("proof", oversized())
        .await
        .assert_invalid(&["proof"]);

    app.post(payments_path(&shop.invoice))
        .acting_as(&shop.admin)
        .await
        .assert_invalid(&["proof"]);

    app.post(payments_path(&shop.invoice))
        .acting_as(&shop.admin)
        .attach("proof", proof())
        .form([("note", "a".repeat(501))])
        .await
        .assert_invalid(&["note"]);

    assert_eq!(PlatformPayment::query().get().await?.len(), 0);

    Ok(())
}

#[laravel::test]
async fn a_proof_cannot_be_sent_twice_while_one_is_waiting_or_accepted(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let shop = shop().await?;

    for status in [PaymentStatus::Submitted, PaymentStatus::Verified] {
        let invoice = Invoice::factory().for_(Invoice::tenant, &shop.tenant).create().await?;
        let factory = PlatformPayment::factory()
            .for_(PlatformPayment::invoice, &invoice)
            .for_(PlatformPayment::tenant, &shop.tenant);
        match status {
            PaymentStatus::Verified => factory.verified().create().await?,
            _ => factory.create().await?,
        };

        app.post(payments_path(&invoice))
            .acting_as(&shop.admin)
            .attach("proof", proof())
            .await
            .assert_status(409);

        assert_eq!(
            PlatformPayment::query()
                .filter(PlatformPayment::invoice_id.eq(invoice.id))
                .get()
                .await?
                .len(),
            1
        );
    }

    Ok(())
}

#[laravel::test]
async fn a_rejected_proof_can_be_replaced(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let shop = shop().await?;
    PlatformPayment::factory()
        .for_(PlatformPayment::invoice, &shop.invoice)
        .for_(PlatformPayment::tenant, &shop.tenant)
        .rejected()
        .create()
        .await?;

    app.get(format!("/admin/billing/{}", shop.invoice.id))
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .equals("canPay", true);

    app.post(payments_path(&shop.invoice))
        .acting_as(&shop.admin)
        .attach("proof", proof())
        .await
        .assert_redirect_to(format!("/admin/billing/{}", shop.invoice.id));

    let payments = PlatformPayment::query()
        .filter(PlatformPayment::invoice_id.eq(shop.invoice.id))
        .get()
        .await?;
    assert_eq!(payments.len(), 2);
    assert_eq!(
        payments
            .iter()
            .filter(|payment| payment.status == PaymentStatus::Submitted)
            .count(),
        1
    );

    Ok(())
}

#[laravel::test]
async fn a_voided_or_paid_invoice_cannot_be_paid(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let shop = shop().await?;
    let paid = Invoice::factory()
        .paid()
        .for_(Invoice::tenant, &shop.tenant)
        .create()
        .await?;

    app.post(payments_path(&paid))
        .acting_as(&shop.admin)
        .attach("proof", proof())
        .await
        .assert_status(409);

    assert_eq!(PlatformPayment::query().get().await?.len(), 0);

    Ok(())
}

#[laravel::test]
async fn another_tenants_invoice_and_proof_are_not_found(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let shop = shop().await?;
    let other = Tenant::factory().create().await?;
    let foreign_invoice = Invoice::factory().for_(Invoice::tenant, &other).create().await?;
    let foreign_payment = PlatformPayment::factory()
        .for_(PlatformPayment::invoice, &foreign_invoice)
        .for_(PlatformPayment::tenant, &other)
        .create()
        .await?;

    app.get(format!("/admin/billing/{}", foreign_invoice.id))
        .acting_as(&shop.admin)
        .await
        .assert_status(404);

    app.post(payments_path(&foreign_invoice))
        .acting_as(&shop.admin)
        .attach("proof", proof())
        .await
        .assert_status(404);

    app.get(format!("/admin/billing/payments/{}/proof", foreign_payment.id))
        .acting_as(&shop.admin)
        .await
        .assert_status(404);

    assert_eq!(PlatformPayment::query().get().await?.len(), 1);
    disk.assert_missing(&format!("billing-proofs/{}", shop.tenant.id)).await;

    Ok(())
}

#[laravel::test]
async fn an_admin_can_open_their_own_proof(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let shop = shop().await?;

    app.post(payments_path(&shop.invoice))
        .acting_as(&shop.admin)
        .attach("proof", proof())
        .await
        .assert_redirect_to(format!("/admin/billing/{}", shop.invoice.id));

    let payment = PlatformPayment::query().first().await?.expect("the payment");

    app.get(format!("/admin/billing/payments/{}/proof", payment.id))
        .acting_as(&shop.admin)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn only_the_tenant_admin_reaches_billing(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let shop = shop().await?;
    let payment = PlatformPayment::factory()
        .for_(PlatformPayment::invoice, &shop.invoice)
        .for_(PlatformPayment::tenant, &shop.tenant)
        .create()
        .await?;
    let super_admin = User::factory().create().await?;

    for user in [&shop.cashier, &super_admin] {
        app.get("/admin/billing").acting_as(user).await.assert_forbidden();
        app.get(format!("/admin/billing/{}", shop.invoice.id))
            .acting_as(user)
            .await
            .assert_forbidden();
        app.get(format!("/admin/billing/payments/{}/proof", payment.id))
            .acting_as(user)
            .await
            .assert_forbidden();

        app.post(payments_path(&shop.invoice))
            .acting_as(user)
            .attach("proof", proof())
            .await
            .assert_forbidden();
    }

    app.get("/admin/billing").await.assert_redirect_to("/login");

    assert_eq!(PlatformPayment::query().get().await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn a_lapsed_tenant_can_still_pay_but_a_suspended_one_cannot(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let lapsed = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &lapsed)
        .expired()
        .ended_days_ago(30)
        .create()
        .await?;
    let lapsed_admin = User::factory().tenant_admin(&lapsed).create().await?;
    let invoice = Invoice::factory().for_(Invoice::tenant, &lapsed).create().await?;

    app.get("/admin/billing").acting_as(&lapsed_admin).await.assert_ok();

    app.post(payments_path(&invoice))
        .acting_as(&lapsed_admin)
        .attach("proof", proof())
        .await
        .assert_redirect_to(format!("/admin/billing/{}", invoice.id));

    let suspended = Tenant::factory().suspended().create().await?;
    let suspended_admin = User::factory().tenant_admin(&suspended).create().await?;

    app.get("/admin/billing")
        .acting_as(&suspended_admin)
        .await
        .assert_forbidden();

    Ok(())
}
