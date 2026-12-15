use app::models::{AuditLog, Invoice, InvoiceStatus, Plan, PlatformPayment, PlatformSetting, Tenant, User};
use laravel::testing::prelude::*;
use serde_json::json;

fn two_hundred(letters: usize) -> String {
    "a".repeat(letters)
}

#[laravel::test]
async fn validation_messages_are_in_indonesian(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;

    app.post("/platform/plans")
        .acting_as(&super_admin)
        .header("accept", "application/json")
        .json(json!({ "name": "", "slug": "x", "price": "12.345", "max_outlets": 0 }))
        .await
        .assert_status(422)
        .assert_json_path("errors.name.0", "Nama paket wajib diisi.")
        .assert_json_path("errors.slug.0", "Kode paket minimal 2 karakter.")
        .assert_json_path("errors.price.0", "Harga per bulan maksimal 2 angka di belakang koma.")
        .assert_json_path("errors.max_outlets.0", "Batas outlet minimal 1.");

    Ok(())
}

#[laravel::test]
async fn long_text_and_taken_values_are_reported_in_indonesian(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    Tenant::factory().create().slug("warung").await?;

    app.post("/platform/tenants")
        .acting_as(&super_admin)
        .header("accept", "application/json")
        .json(json!({
            "name": two_hundred(300),
            "slug": "warung",
            "admin_name": "Owner",
            "admin_email": "bukan-email",
            "admin_password": "pendek",
            "admin_password_confirmation": "lain",
            "owner_phone": "abc",
        }))
        .await
        .assert_status(422)
        .assert_json_path("errors.name.0", "Nama usaha maksimal 255 karakter.")
        .assert_json_path("errors.slug.0", "Kode tenant sudah dipakai.")
        .assert_json_path(
            "errors.admin_email.0",
            "Email admin harus berupa alamat email yang valid.",
        )
        .assert_json_path("errors.owner_phone.0", "Format telepon pemilik tidak valid.");

    Ok(())
}

#[laravel::test]
async fn a_wrong_type_is_reported_in_indonesian_too(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;

    app.post(format!("/platform/tenants/{}/trial/extension", tenant.id))
        .acting_as(&super_admin)
        .header("accept", "application/json")
        .json(json!({ "days": "banyak" }))
        .await
        .assert_status(422)
        .assert_json_path("errors.days.0", "Tambahan hari tidak valid.");

    Ok(())
}

#[laravel::test]
async fn a_refused_form_goes_back_with_the_reason_instead_of_an_error_page(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    let invoice = Invoice::factory()
        .for_(Invoice::tenant, &tenant)
        .create()
        .status(InvoiceStatus::Voided)
        .await?;
    let payment = PlatformPayment::factory()
        .for_(PlatformPayment::invoice, &invoice)
        .for_(PlatformPayment::tenant, &tenant)
        .create()
        .await?;

    app.post(format!("/platform/payments/{}/approve", payment.id))
        .acting_as(&super_admin)
        .header("x-inertia", "true")
        .header("referer", format!("http://localhost/platform/payments/{}", payment.id))
        .await
        .assert_status(303)
        .assert_session_has(
            "error",
            "Invoice ini sudah tidak bisa dibayar, jadi pembayarannya tidak bisa disetujui.",
        );

    Ok(())
}

#[laravel::test]
async fn a_bare_refusal_gets_a_general_indonesian_sentence(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    let paying = Invoice::factory()
        .for_(Invoice::tenant, &tenant)
        .paid()
        .create()
        .await?;

    app.post(format!("/platform/invoices/{}/void", paying.id))
        .acting_as(&super_admin)
        .header("x-inertia", "true")
        .await
        .assert_status(303)
        .assert_session_has("error", "Hanya invoice yang belum dibayar yang bisa dibatalkan.");

    Ok(())
}

#[laravel::test]
async fn without_inertia_the_status_is_kept(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    let paying = Invoice::factory()
        .for_(Invoice::tenant, &tenant)
        .paid()
        .create()
        .await?;

    app.post(format!("/platform/invoices/{}/void", paying.id))
        .acting_as(&super_admin)
        .await
        .assert_status(409);

    Ok(())
}

#[laravel::test]
async fn the_super_admin_cannot_issue_a_second_unpaid_invoice(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    let plan = Plan::factory().create().await?;
    PlatformSetting::factory().create().await?;
    let form = [
        ("tenant_id", tenant.id.to_string()),
        ("plan_id", plan.id.to_string()),
        ("period", "monthly".to_string()),
    ];

    app.post("/platform/invoices")
        .acting_as(&super_admin)
        .form(form.clone())
        .await
        .assert_redirect();
    let first = Invoice::query().first().await?.unwrap();

    app.post("/platform/invoices")
        .acting_as(&super_admin)
        .header("x-inertia", "true")
        .form(form)
        .await
        .assert_status(303)
        .assert_session_has(
            "error",
            format!(
                "Tenant ini masih punya invoice yang belum dibayar ({}). Bayar atau batalkan invoice itu dulu.",
                first.number
            ),
        );

    assert_eq!(Invoice::query().get().await?.len(), 1);
    assert_eq!(AuditLog::query().get().await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn a_paid_or_voided_invoice_does_not_stop_the_next_one(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    let plan = Plan::factory().create().await?;
    PlatformSetting::factory().create().await?;
    Invoice::factory()
        .for_(Invoice::tenant, &tenant)
        .paid()
        .create()
        .await?;
    Invoice::factory()
        .for_(Invoice::tenant, &tenant)
        .create()
        .status(InvoiceStatus::Voided)
        .await?;

    app.post("/platform/invoices")
        .acting_as(&super_admin)
        .form([
            ("tenant_id", tenant.id.to_string()),
            ("plan_id", plan.id.to_string()),
            ("period", "monthly".to_string()),
        ])
        .await
        .assert_redirect();

    assert_eq!(Invoice::query().get().await?.len(), 3);

    Ok(())
}
