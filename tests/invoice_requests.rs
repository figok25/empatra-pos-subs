use app::models::{
    AuditLog, BillingPeriod, Invoice, InvoiceStatus, Plan, PlatformPayment, PlatformSetting, Subscription, Tenant, User,
};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

struct Shop {
    tenant: Tenant,
    admin: User,
}

async fn shop() -> laravel::Result<Shop> {
    let tenant = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &tenant)
        .create()
        .await?;

    Ok(Shop {
        admin: User::factory().tenant_admin(&tenant).create().await?,
        tenant,
    })
}

fn request(plan: &Plan, period: &str) -> [(&'static str, String); 2] {
    [("plan_id", plan.id.to_string()), ("period", period.to_string())]
}

#[laravel::test]
async fn the_request_page_lists_only_active_plans_with_yearly_prices(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    PlatformSetting::factory().create().await?;
    Plan::factory().create().price(Decimal::from(249000)).await?;
    Plan::factory().archived().create().await?;
    let active = Plan::query().filter(Plan::is_active.eq(true)).get().await?.len();

    app.get("/admin/billing/invoices/create")
        .acting_as(&shop.admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/billing/Request")
        .has_count("plans", active)
        .equals(&format!("plans.{}.yearly_price", active - 1), "2490000.00")
        .equals("hasBankAccount", true);

    Ok(())
}

#[laravel::test]
async fn an_admin_requests_a_monthly_invoice_for_their_own_tenant(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let other = Tenant::factory().create().await?;
    let plan = Plan::factory()
        .create()
        .name("Bisnis")
        .price(Decimal::from(249000))
        .await?;
    PlatformSetting::factory().create().await?;

    app.post("/admin/billing/invoices")
        .acting_as(&shop.admin)
        .form([
            ("plan_id", plan.id.to_string()),
            ("period", "monthly".to_string()),
            ("tenant_id", other.id.to_string()),
        ])
        .await
        .assert_redirect();

    let invoices = Invoice::query().get().await?;
    assert_eq!(invoices.len(), 1);
    assert_eq!(invoices[0].tenant_id, shop.tenant.id);
    assert_eq!(invoices[0].status, InvoiceStatus::Unpaid);
    assert_eq!(invoices[0].plan_name, "Bisnis");
    assert_eq!(invoices[0].amount, Decimal::from(249000));

    Ok(())
}

#[laravel::test]
async fn a_yearly_request_charges_ten_months(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let plan = Plan::factory().create().price(Decimal::from(249000)).await?;
    PlatformSetting::factory().create().await?;

    app.post("/admin/billing/invoices")
        .acting_as(&shop.admin)
        .form(request(&plan, "yearly"))
        .await
        .assert_redirect();

    let invoice = &Invoice::query().get().await?[0];
    assert_eq!(invoice.period, BillingPeriod::Yearly);
    assert_eq!(invoice.amount, Decimal::from(2490000));

    Ok(())
}

#[laravel::test]
async fn a_tenant_request_is_audited_as_a_platform_action_with_the_tenant_in_details(
    app: Application,
) -> laravel::Result<()> {
    let shop = shop().await?;
    let plan = Plan::factory().create().await?;
    PlatformSetting::factory().create().await?;

    app.post("/admin/billing/invoices")
        .acting_as(&shop.admin)
        .form(request(&plan, "monthly"))
        .await
        .assert_redirect();

    let entries = AuditLog::query().get().await?;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].action, "invoice.issued");
    assert_eq!(entries[0].tenant_id, None);
    assert_eq!(entries[0].actor_id, Some(shop.admin.id));
    assert_eq!(entries[0].details["tenant_id"], shop.tenant.id);
    assert_eq!(entries[0].details["requested_by_tenant"], true);

    Ok(())
}

#[laravel::test]
async fn a_second_request_returns_the_unpaid_invoice_instead_of_a_new_one(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let plan = Plan::factory().create().await?;
    PlatformSetting::factory().create().await?;
    let unpaid = Invoice::factory().for_(Invoice::tenant, &shop.tenant).create().await?;

    app.post("/admin/billing/invoices")
        .acting_as(&shop.admin)
        .form(request(&plan, "monthly"))
        .await
        .assert_redirect_to(format!("/admin/billing/{}", unpaid.id))
        .assert_session_has(
            "status",
            "Masih ada invoice yang belum dibayar. Bayar atau batalkan invoice ini dulu.",
        );

    assert_eq!(Invoice::query().get().await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn a_paid_or_other_tenants_invoice_does_not_block_a_new_request(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let plan = Plan::factory().create().await?;
    PlatformSetting::factory().create().await?;
    Invoice::factory()
        .for_(Invoice::tenant, &shop.tenant)
        .paid()
        .create()
        .await?;
    Invoice::factory().create().await?;

    app.post("/admin/billing/invoices")
        .acting_as(&shop.admin)
        .form(request(&plan, "monthly"))
        .await
        .assert_redirect();

    let own = Invoice::query()
        .filter(Invoice::tenant_id.eq(shop.tenant.id))
        .get()
        .await?;
    assert_eq!(own.len(), 2);

    Ok(())
}

#[laravel::test]
async fn the_request_page_points_to_the_unpaid_invoice(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    PlatformSetting::factory().create().await?;
    let unpaid = Invoice::factory().for_(Invoice::tenant, &shop.tenant).create().await?;

    app.get("/admin/billing/invoices/create")
        .acting_as(&shop.admin)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("unpaidInvoiceId", unpaid.id);

    Ok(())
}

#[laravel::test]
async fn nothing_is_issued_before_the_platform_has_a_bank_account(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let plan = Plan::factory().create().await?;

    app.get("/admin/billing/invoices/create")
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .equals("hasBankAccount", false);

    app.post("/admin/billing/invoices")
        .acting_as(&shop.admin)
        .form(request(&plan, "monthly"))
        .await
        .assert_status(422);

    assert_eq!(Invoice::query().get().await?.len(), 0);
    assert_eq!(AuditLog::query().get().await?.len(), 0);

    Ok(())
}

#[laravel::test]
async fn an_archived_plan_or_a_bad_period_is_rejected(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let archived = Plan::factory().archived().create().await?;
    let plan = Plan::factory().create().await?;
    PlatformSetting::factory().create().await?;

    app.post("/admin/billing/invoices")
        .acting_as(&shop.admin)
        .form(request(&archived, "monthly"))
        .await
        .assert_invalid(&["plan_id"]);

    app.post("/admin/billing/invoices")
        .acting_as(&shop.admin)
        .form(request(&plan, "weekly"))
        .await
        .assert_invalid(&["period"]);

    assert_eq!(Invoice::query().get().await?.len(), 0);

    Ok(())
}

#[laravel::test]
async fn a_tenant_whose_subscription_ended_can_still_request_an_invoice(app: Application) -> laravel::Result<()> {
    let tenant = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &tenant)
        .expired()
        .ended_days_ago(30)
        .create()
        .await?;
    let admin = User::factory().tenant_admin(&tenant).create().await?;
    let plan = Plan::factory().create().await?;
    PlatformSetting::factory().create().await?;

    app.post("/admin/billing/invoices")
        .acting_as(&admin)
        .form(request(&plan, "monthly"))
        .await
        .assert_redirect();

    assert_eq!(Invoice::query().get().await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn a_suspended_tenant_cannot_request_an_invoice(app: Application) -> laravel::Result<()> {
    let tenant = Tenant::factory().suspended().create().await?;
    let admin = User::factory().tenant_admin(&tenant).create().await?;
    let plan = Plan::factory().create().await?;
    PlatformSetting::factory().create().await?;

    app.post("/admin/billing/invoices")
        .acting_as(&admin)
        .form(request(&plan, "monthly"))
        .await
        .assert_forbidden();

    assert_eq!(Invoice::query().get().await?.len(), 0);

    Ok(())
}

#[laravel::test]
async fn only_a_tenant_admin_requests_invoices(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let cashier = User::factory().cashier(&shop.tenant).create().await?;
    let super_admin = User::factory().create().await?;
    let plan = Plan::factory().create().await?;
    PlatformSetting::factory().create().await?;

    app.get("/admin/billing/invoices/create")
        .await
        .assert_redirect_to("/login");
    app.post("/admin/billing/invoices")
        .form(request(&plan, "monthly"))
        .await
        .assert_redirect_to("/login");

    for user in [&cashier, &super_admin] {
        app.get("/admin/billing/invoices/create")
            .acting_as(user)
            .await
            .assert_forbidden();
        app.post("/admin/billing/invoices")
            .acting_as(user)
            .form(request(&plan, "monthly"))
            .await
            .assert_forbidden();
    }

    assert_eq!(Invoice::query().get().await?.len(), 0);

    Ok(())
}

#[laravel::test]
async fn an_admin_cancels_their_own_unpaid_invoice(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let invoice = Invoice::factory().for_(Invoice::tenant, &shop.tenant).create().await?;

    app.delete(format!("/admin/billing/{}", invoice.id))
        .acting_as(&shop.admin)
        .await
        .assert_redirect_to("/admin/billing")
        .assert_session_has("status", "Invoice dibatalkan.");

    assert_eq!(Invoice::find_or_fail(invoice.id).await?.status, InvoiceStatus::Voided);

    let entries = AuditLog::query().get().await?;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].action, "invoice.voided");
    assert_eq!(entries[0].tenant_id, None);
    assert_eq!(entries[0].details["tenant_id"], shop.tenant.id);
    assert_eq!(entries[0].details["voided_by_tenant"], true);

    Ok(())
}

#[laravel::test]
async fn after_cancelling_the_admin_can_request_again(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let plan = Plan::factory().create().await?;
    PlatformSetting::factory().create().await?;
    let invoice = Invoice::factory().for_(Invoice::tenant, &shop.tenant).create().await?;

    app.delete(format!("/admin/billing/{}", invoice.id))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();
    app.post("/admin/billing/invoices")
        .acting_as(&shop.admin)
        .form(request(&plan, "monthly"))
        .await
        .assert_redirect();

    let unpaid = Invoice::query()
        .filter(Invoice::tenant_id.eq(shop.tenant.id) & Invoice::status.eq(InvoiceStatus::Unpaid))
        .get()
        .await?;
    assert_eq!(unpaid.len(), 1);
    assert_ne!(unpaid[0].id, invoice.id);

    Ok(())
}

#[laravel::test]
async fn an_invoice_with_a_proof_waiting_cannot_be_cancelled(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let invoice = Invoice::factory().for_(Invoice::tenant, &shop.tenant).create().await?;
    PlatformPayment::factory()
        .for_(PlatformPayment::invoice, &invoice)
        .for_(PlatformPayment::tenant, &shop.tenant)
        .create()
        .await?;

    app.get(format!("/admin/billing/{}", invoice.id))
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .equals("canCancel", false);

    app.delete(format!("/admin/billing/{}", invoice.id))
        .acting_as(&shop.admin)
        .await
        .assert_status(409);

    assert_eq!(Invoice::find_or_fail(invoice.id).await?.status, InvoiceStatus::Unpaid);

    Ok(())
}

#[laravel::test]
async fn a_rejected_proof_does_not_stop_cancelling(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let invoice = Invoice::factory().for_(Invoice::tenant, &shop.tenant).create().await?;
    PlatformPayment::factory()
        .for_(PlatformPayment::invoice, &invoice)
        .for_(PlatformPayment::tenant, &shop.tenant)
        .rejected()
        .create()
        .await?;

    app.delete(format!("/admin/billing/{}", invoice.id))
        .acting_as(&shop.admin)
        .await
        .assert_redirect_to("/admin/billing");

    Ok(())
}

#[laravel::test]
async fn a_paid_invoice_cannot_be_cancelled(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let invoice = Invoice::factory()
        .for_(Invoice::tenant, &shop.tenant)
        .paid()
        .create()
        .await?;

    app.delete(format!("/admin/billing/{}", invoice.id))
        .acting_as(&shop.admin)
        .await
        .assert_status(409);

    assert_eq!(Invoice::find_or_fail(invoice.id).await?.status, InvoiceStatus::Paid);

    Ok(())
}

#[laravel::test]
async fn another_tenants_invoice_is_a_404_and_stays_untouched(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let other = Tenant::factory().create().await?;
    let foreign = Invoice::factory().for_(Invoice::tenant, &other).create().await?;

    app.delete(format!("/admin/billing/{}", foreign.id))
        .acting_as(&shop.admin)
        .await
        .assert_status(404);

    assert_eq!(Invoice::find_or_fail(foreign.id).await?.status, InvoiceStatus::Unpaid);
    assert_eq!(AuditLog::query().get().await?.len(), 0);

    Ok(())
}

#[laravel::test]
async fn only_a_tenant_admin_cancels_invoices(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let cashier = User::factory().cashier(&shop.tenant).create().await?;
    let invoice = Invoice::factory().for_(Invoice::tenant, &shop.tenant).create().await?;
    let path = format!("/admin/billing/{}", invoice.id);

    app.delete(&path).await.assert_redirect_to("/login");
    app.delete(&path).acting_as(&cashier).await.assert_forbidden();

    assert_eq!(Invoice::find_or_fail(invoice.id).await?.status, InvoiceStatus::Unpaid);

    Ok(())
}
