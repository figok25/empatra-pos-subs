use app::actions;
use app::models::{AuditLog, BillingPeriod, Invoice, InvoiceStatus, Plan, PlatformSetting, Tenant, User};
use laravel::db;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

fn year() -> i32 {
    i32::from(laravel::now().year())
}

fn invoice_form<'a>(tenant: &'a str, plan: &'a str, period: &'a str) -> [(&'a str, &'a str); 3] {
    [("tenant_id", tenant), ("plan_id", plan), ("period", period)]
}

#[laravel::test]
async fn invoices_are_listed_newest_first(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    Invoice::factory().create().number("INV-OLD").await?;
    Invoice::factory().create().number("INV-NEW").await?;

    app.get("/platform/invoices")
        .acting_as(&super_admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("platform/invoices/Index")
        .has_count("invoices", 2)
        .equals("invoices.0.number", "INV-NEW");

    Ok(())
}

#[laravel::test]
async fn the_new_invoice_form_offers_active_plans_and_reports_the_bank_account(
    app: Application,
) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    Tenant::factory().create().await?;
    Plan::factory().create().await?;
    Plan::factory().archived().create().await?;

    app.get("/platform/invoices/create")
        .acting_as(&super_admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("platform/invoices/Create")
        .has_count("plans", 1)
        .has_count("tenants", 1)
        .equals("hasBankAccount", false);

    PlatformSetting::factory().create().await?;

    app.get("/platform/invoices/create")
        .acting_as(&super_admin)
        .await
        .assert_inertia()
        .equals("hasBankAccount", true);

    Ok(())
}

#[laravel::test]
async fn issuing_a_monthly_invoice_numbers_and_snapshots_it(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    let plan = Plan::factory()
        .create()
        .name("Bisnis")
        .price(Decimal::from(249000))
        .await?;
    PlatformSetting::factory().create().await?;

    app.post("/platform/invoices")
        .acting_as(&super_admin)
        .form(invoice_form(&tenant.id.to_string(), &plan.id.to_string(), "monthly"))
        .await
        .assert_redirect_to("/platform/invoices")
        .assert_session_has("status", "Invoice berhasil dibuat.");

    let invoices = Invoice::query().get().await?;
    assert_eq!(invoices.len(), 1);

    let invoice = &invoices[0];
    assert_eq!(invoice.number, format!("INV-{}-000001", year()));
    assert_eq!(invoice.status, InvoiceStatus::Unpaid);
    assert_eq!(invoice.tenant_id, tenant.id);
    assert_eq!(invoice.plan_name, "Bisnis");
    assert_eq!(invoice.amount, Decimal::from(249000));
    assert_eq!(invoice.bank_name, "Bank Contoh");
    assert_eq!(invoice.bank_account_number, "1234567890");
    assert_eq!(invoice.due_at, invoice.issued_at.plus(7.days()));

    let entries = AuditLog::query().get().await?;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].action, "invoice.issued");
    assert_eq!(entries[0].tenant_id, None);
    assert_eq!(entries[0].subject_id, invoice.id);
    assert_eq!(entries[0].details["number"], invoice.number.as_str());

    Ok(())
}

#[laravel::test]
async fn a_yearly_invoice_charges_ten_months(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    let plan = Plan::factory().create().price(Decimal::from(249000)).await?;
    PlatformSetting::factory().create().await?;

    app.post("/platform/invoices")
        .acting_as(&super_admin)
        .form(invoice_form(&tenant.id.to_string(), &plan.id.to_string(), "yearly"))
        .await
        .assert_redirect_to("/platform/invoices");

    let invoice = Invoice::query().first().await?.expect("the invoice");
    assert_eq!(invoice.period, BillingPeriod::Yearly);
    assert_eq!(invoice.period.months(), 12);
    assert_eq!(invoice.amount, Decimal::from(2490000));

    Ok(())
}

#[laravel::test]
async fn invoice_numbers_count_up_within_the_year(_app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    let plan = Plan::factory().create().await?;
    PlatformSetting::factory().create().await?;

    let other = Tenant::factory().create().await?;

    let first = actions::issue_invoice(&super_admin, &tenant, &plan, BillingPeriod::Monthly).await?;
    let second = actions::issue_invoice(&super_admin, &other, &plan, BillingPeriod::Monthly).await?;

    assert_eq!(first.number, format!("INV-{}-000001", year()));
    assert_eq!(second.number, format!("INV-{}-000002", year()));

    Ok(())
}

#[laravel::test]
async fn a_failed_invoice_releases_its_number(_app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    let plan = Plan::factory().create().await?;
    PlatformSetting::factory().create().await?;

    let failed: laravel::Result<()> = db::transaction(async |_| {
        actions::issue_invoice(&super_admin, &tenant, &plan, BillingPeriod::Monthly).await?;

        Err(laravel::Error::new(
            500,
            std::io::Error::other("something failed after the invoice"),
        ))
    })
    .await;
    assert!(failed.is_err());

    let invoice = actions::issue_invoice(&super_admin, &tenant, &plan, BillingPeriod::Monthly).await?;

    assert_eq!(invoice.number, format!("INV-{}-000001", year()));
    assert_eq!(Invoice::query().get().await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn an_invoice_needs_the_bank_account_first(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    let plan = Plan::factory().create().await?;

    app.post("/platform/invoices")
        .acting_as(&super_admin)
        .form(invoice_form(&tenant.id.to_string(), &plan.id.to_string(), "monthly"))
        .await
        .assert_status(422);

    assert_eq!(Invoice::query().get().await?.len(), 0);

    Ok(())
}

#[laravel::test]
async fn an_invoice_needs_a_real_tenant_an_active_plan_and_a_period(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    let archived = Plan::factory().archived().create().await?;
    let active = Plan::factory().create().await?;
    PlatformSetting::factory().create().await?;

    app.post("/platform/invoices")
        .acting_as(&super_admin)
        .form(invoice_form("999999", &active.id.to_string(), "monthly"))
        .await
        .assert_invalid(&["tenant_id"]);

    app.post("/platform/invoices")
        .acting_as(&super_admin)
        .form(invoice_form(
            &tenant.id.to_string(),
            &archived.id.to_string(),
            "monthly",
        ))
        .await
        .assert_invalid(&["plan_id"]);

    app.post("/platform/invoices")
        .acting_as(&super_admin)
        .form(invoice_form(&tenant.id.to_string(), &active.id.to_string(), "weekly"))
        .await
        .assert_invalid(&["period"]);

    assert_eq!(Invoice::query().get().await?.len(), 0);

    Ok(())
}

#[laravel::test]
async fn later_edits_never_change_an_issued_invoice(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let tenant = Tenant::factory().create().await?;
    let plan = Plan::factory()
        .create()
        .name("Starter")
        .price(Decimal::from(99000))
        .await?;
    PlatformSetting::factory().create().await?;
    let invoice = actions::issue_invoice(&super_admin, &tenant, &plan, BillingPeriod::Monthly).await?;

    app.put(format!("/platform/plans/{}", plan.id))
        .acting_as(&super_admin)
        .form([("name", "Starter Baru"), ("price", "150000"), ("is_active", "on")])
        .await
        .assert_redirect_to("/platform/plans");

    app.put("/platform/settings")
        .acting_as(&super_admin)
        .form([
            ("bank_name", "Bank Lain"),
            ("bank_account_number", "999"),
            ("bank_account_holder", "Orang Lain"),
        ])
        .await
        .assert_redirect_to("/platform/settings");

    let invoice = Invoice::find_or_fail(invoice.id).await?;
    assert_eq!(invoice.plan_name, "Starter");
    assert_eq!(invoice.amount, Decimal::from(99000));
    assert_eq!(invoice.bank_name, "Bank Contoh");
    assert_eq!(invoice.bank_account_number, "1234567890");

    Ok(())
}

#[laravel::test]
async fn an_unpaid_invoice_can_be_voided(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let invoice = Invoice::factory().create().await?;

    app.post(format!("/platform/invoices/{}/void", invoice.id))
        .acting_as(&super_admin)
        .await
        .assert_redirect_to("/platform/invoices")
        .assert_session_has("status", "Invoice dibatalkan.");

    assert_eq!(Invoice::find_or_fail(invoice.id).await?.status, InvoiceStatus::Voided);

    let entries = AuditLog::query().get().await?;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].action, "invoice.voided");
    assert_eq!(entries[0].subject_id, invoice.id);

    Ok(())
}

#[laravel::test]
async fn a_paid_invoice_cannot_be_voided(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let invoice = Invoice::factory().paid().create().await?;

    app.post(format!("/platform/invoices/{}/void", invoice.id))
        .acting_as(&super_admin)
        .await
        .assert_status(409);

    assert_eq!(Invoice::find_or_fail(invoice.id).await?.status, InvoiceStatus::Paid);
    assert_eq!(AuditLog::query().get().await?.len(), 0);

    Ok(())
}

#[laravel::test]
async fn only_the_super_admin_manages_invoices(app: Application) -> laravel::Result<()> {
    let tenant = Tenant::factory().create().await?;
    let admin = User::factory().tenant_admin(&tenant).create().await?;
    let cashier = User::factory().cashier(&tenant).create().await?;
    let plan = Plan::factory().create().await?;
    PlatformSetting::factory().create().await?;
    let invoice = Invoice::factory().for_(Invoice::tenant, &tenant).create().await?;
    let void = format!("/platform/invoices/{}/void", invoice.id);

    for user in [&admin, &cashier] {
        app.get("/platform/invoices").acting_as(user).await.assert_forbidden();
        app.get("/platform/invoices/create")
            .acting_as(user)
            .await
            .assert_forbidden();

        app.post("/platform/invoices")
            .acting_as(user)
            .form(invoice_form(&tenant.id.to_string(), &plan.id.to_string(), "monthly"))
            .await
            .assert_forbidden();

        app.post(&void).acting_as(user).await.assert_forbidden();
    }

    app.get("/platform/invoices").await.assert_redirect_to("/login");

    assert_eq!(Invoice::query().get().await?.len(), 1);
    assert_eq!(Invoice::find_or_fail(invoice.id).await?.status, InvoiceStatus::Unpaid);

    Ok(())
}
