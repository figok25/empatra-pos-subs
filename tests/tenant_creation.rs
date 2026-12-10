use app::models::{AuditLog, Plan, Role, Subscription, SubscriptionStatus, Tenant, User};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

const NEW_TENANT: [(&str, &str); 6] = [
    ("name", "Toko Maju"),
    ("slug", "toko-maju"),
    ("admin_name", "Budi"),
    ("admin_email", "budi@tokomaju.test"),
    ("admin_password", "password123"),
    ("admin_password_confirmation", "password123"),
];

#[laravel::test]
async fn the_super_admin_sees_the_new_tenant_form(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;

    app.get("/platform/tenants/create")
        .acting_as(&super_admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("platform/tenants/Create");

    Ok(())
}

#[laravel::test]
async fn creating_a_tenant_also_creates_its_admin_and_an_audit_entry(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;

    app.post("/platform/tenants")
        .acting_as(&super_admin)
        .form(NEW_TENANT)
        .await
        .assert_redirect_to("/platform")
        .assert_session_has("status", "Tenant berhasil dibuat.");

    let tenants = Tenant::query().filter(Tenant::slug.eq("toko-maju")).get().await?;
    assert_eq!(tenants.len(), 1);
    assert_eq!(tenants[0].name, "Toko Maju");

    let admins = User::query().filter(User::email.eq("budi@tokomaju.test")).get().await?;
    assert_eq!(admins.len(), 1);
    assert_eq!(admins[0].role, Role::TenantAdmin);
    assert_eq!(admins[0].tenant_id, Some(tenants[0].id));

    let entries = AuditLog::query().get().await?;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].action, "tenant.created");
    assert_eq!(entries[0].actor_id, Some(super_admin.id));
    assert_eq!(entries[0].tenant_id, None);
    assert_eq!(entries[0].subject_id, tenants[0].id);
    assert_eq!(entries[0].details["slug"], "toko-maju");

    Ok(())
}

#[laravel::test]
async fn the_new_admin_can_log_in_to_their_own_area(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;

    app.post("/platform/tenants")
        .acting_as(&super_admin)
        .form(NEW_TENANT)
        .await
        .assert_redirect_to("/platform");

    let login = app
        .post("/login")
        .form([("email", "budi@tokomaju.test"), ("password", "password123")])
        .await;
    login.assert_redirect_to("/dashboard");

    app.get("/dashboard")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/admin");

    Ok(())
}

#[laravel::test]
async fn a_taken_slug_or_email_is_refused(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    Tenant::factory().create().slug("toko-maju").await?;
    User::factory().create().email("budi@tokomaju.test").await?;

    app.post("/platform/tenants")
        .acting_as(&super_admin)
        .form(NEW_TENANT)
        .await
        .assert_invalid(&["slug", "admin_email"]);

    assert_eq!(Tenant::query().get().await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn a_malformed_slug_or_password_is_refused(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;

    app.post("/platform/tenants")
        .acting_as(&super_admin)
        .form([
            ("name", "Toko Maju"),
            ("slug", "Bad Slug!"),
            ("admin_name", "Budi"),
            ("admin_email", "budi@tokomaju.test"),
            ("admin_password", "password123"),
            ("admin_password_confirmation", "something-else"),
        ])
        .await
        .assert_invalid(&["slug", "admin_password"]);

    assert_eq!(Tenant::query().get().await?.len(), 0);

    Ok(())
}

#[laravel::test]
async fn only_the_super_admin_can_create_tenants(app: Application) -> laravel::Result<()> {
    let tenant = Tenant::factory().create().await?;
    let admin = User::factory().tenant_admin(&tenant).create().await?;
    let cashier = User::factory().cashier(&tenant).create().await?;

    for user in [&admin, &cashier] {
        app.get("/platform/tenants/create")
            .acting_as(user)
            .await
            .assert_forbidden();

        app.post("/platform/tenants")
            .acting_as(user)
            .form(NEW_TENANT)
            .await
            .assert_forbidden();
    }

    app.post("/platform/tenants")
        .form(NEW_TENANT)
        .await
        .assert_redirect_to("/login");

    assert_eq!(Tenant::query().get().await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn a_tenant_can_start_with_a_trial_on_a_plan(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let plan = Plan::factory()
        .create()
        .name("Bisnis")
        .price(Decimal::from(249000))
        .max_outlets(3)
        .has_export(true)
        .await?;

    app.post("/platform/tenants")
        .acting_as(&super_admin)
        .form(with_trial(&plan, "14"))
        .await
        .assert_redirect_to("/platform");

    let tenant = Tenant::query()
        .filter(Tenant::slug.eq("toko-maju"))
        .first()
        .await?
        .expect("the tenant");
    let subscriptions = Subscription::query()
        .filter(Subscription::tenant_id.eq(tenant.id))
        .get()
        .await?;
    assert_eq!(subscriptions.len(), 1);

    let trial = &subscriptions[0];
    assert_eq!(trial.status, SubscriptionStatus::Trialing);
    assert_eq!(trial.plan_id, plan.id);
    assert_eq!(trial.plan_name, "Bisnis");
    assert_eq!(trial.price, Decimal::from(249000));
    assert_eq!(trial.max_outlets, Some(3));
    assert_eq!(trial.max_users, plan.max_users);
    assert!(trial.has_export);
    assert!(!trial.has_members);
    assert_eq!(trial.ends_at, trial.starts_at.plus(14.days()));

    let actions: Vec<String> = AuditLog::query()
        .get()
        .await?
        .into_iter()
        .map(|entry| entry.action)
        .collect();
    assert_eq!(actions, ["tenant.created", "subscription.trial_started"]);

    Ok(())
}

#[laravel::test]
async fn a_tenant_without_a_trial_has_no_subscription(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;

    app.post("/platform/tenants")
        .acting_as(&super_admin)
        .form(NEW_TENANT)
        .await
        .assert_redirect_to("/platform");

    assert_eq!(Subscription::query().get().await?.len(), 0);

    Ok(())
}

#[laravel::test]
async fn a_trial_needs_a_plan_and_a_sensible_length(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let plan = Plan::factory().create().await?;

    app.post("/platform/tenants")
        .acting_as(&super_admin)
        .form([&NEW_TENANT[..], &[("start_trial", "on")]].concat())
        .await
        .assert_invalid(&["trial_plan_id", "trial_days"]);

    for days in ["0", "91"] {
        app.post("/platform/tenants")
            .acting_as(&super_admin)
            .form(with_trial(&plan, days))
            .await
            .assert_invalid(&["trial_days"]);
    }

    assert_eq!(Tenant::query().get().await?.len(), 0);

    Ok(())
}

#[laravel::test]
async fn a_trial_cannot_use_an_archived_plan(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let plan = Plan::factory().archived().create().await?;

    app.post("/platform/tenants")
        .acting_as(&super_admin)
        .form(with_trial(&plan, "14"))
        .await
        .assert_invalid(&["trial_plan_id"]);

    assert_eq!(Tenant::query().get().await?.len(), 0);

    Ok(())
}

#[laravel::test]
async fn the_new_tenant_form_offers_only_active_plans(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    Plan::factory().create().name("Starter").await?;
    Plan::factory().archived().create().name("Lama").await?;

    app.get("/platform/tenants/create")
        .acting_as(&super_admin)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("plans", 1)
        .equals("plans.0.name", "Starter");

    Ok(())
}

fn with_trial(plan: &Plan, days: &str) -> Vec<(String, String)> {
    NEW_TENANT
        .iter()
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .chain([
            ("start_trial".to_string(), "on".to_string()),
            ("trial_plan_id".to_string(), plan.id.to_string()),
            ("trial_days".to_string(), days.to_string()),
        ])
        .collect()
}
