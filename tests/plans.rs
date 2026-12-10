use app::models::{AuditLog, Plan, Tenant, User};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

const NEW_PLAN: [(&str, &str); 9] = [
    ("name", "Bisnis"),
    ("slug", "bisnis"),
    ("price", "249000"),
    ("max_outlets", "3"),
    ("max_users", "10"),
    ("max_products", ""),
    ("has_members", "on"),
    ("has_export", "on"),
    ("is_active", "on"),
];

fn logged_price(value: &serde_json::Value) -> Decimal {
    value
        .as_str()
        .expect("a price is logged as text")
        .parse()
        .expect("a logged price is a number")
}

#[laravel::test]
async fn the_super_admin_sees_plans_from_cheapest_to_priciest(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    Plan::factory()
        .create()
        .name("Pro")
        .price(Decimal::from(499000))
        .await?;
    Plan::factory()
        .create()
        .name("Starter")
        .price(Decimal::from(99000))
        .await?;

    app.get("/platform/plans")
        .acting_as(&super_admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("platform/plans/Index")
        .has_count("plans", 2)
        .equals("plans.0.name", "Starter")
        .equals("plans.1.name", "Pro");

    Ok(())
}

#[laravel::test]
async fn the_super_admin_sees_the_new_plan_form(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;

    app.get("/platform/plans/create")
        .acting_as(&super_admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("platform/plans/Create");

    Ok(())
}

#[laravel::test]
async fn creating_a_plan_stores_it_and_writes_an_audit_entry(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;

    app.post("/platform/plans")
        .acting_as(&super_admin)
        .form(NEW_PLAN)
        .await
        .assert_redirect_to("/platform/plans")
        .assert_session_has("status", "Paket berhasil dibuat.");

    let plans = Plan::query().get().await?;
    assert_eq!(plans.len(), 1);
    assert_eq!(plans[0].name, "Bisnis");
    assert_eq!(plans[0].slug, "bisnis");
    assert_eq!(plans[0].price, Decimal::from(249000));
    assert_eq!(plans[0].max_outlets, Some(3));
    assert_eq!(plans[0].max_users, Some(10));
    assert!(plans[0].has_members);
    assert!(plans[0].has_export);
    assert!(!plans[0].has_accounting_reports);
    assert!(plans[0].is_active);

    let entries = AuditLog::query().get().await?;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].action, "plan.created");
    assert_eq!(entries[0].actor_id, Some(super_admin.id));
    assert_eq!(entries[0].tenant_id, None);
    assert_eq!(entries[0].subject_id, plans[0].id);
    assert_eq!(logged_price(&entries[0].details["price"]), Decimal::from(249000));

    Ok(())
}

#[laravel::test]
async fn a_blank_limit_means_unlimited(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;

    app.post("/platform/plans")
        .acting_as(&super_admin)
        .form(NEW_PLAN)
        .await
        .assert_redirect_to("/platform/plans");

    let plan = Plan::query().first().await?.expect("the plan should exist");
    assert_eq!(plan.max_products, None);

    Ok(())
}

#[laravel::test]
async fn unticked_boxes_are_stored_as_false(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;

    app.post("/platform/plans")
        .acting_as(&super_admin)
        .form([("name", "Starter"), ("slug", "starter"), ("price", "0")])
        .await
        .assert_redirect_to("/platform/plans");

    let plan = Plan::query().first().await?.expect("the plan should exist");
    assert_eq!(plan.price, Decimal::from(0));
    assert!(!plan.has_members);
    assert!(!plan.has_export);
    assert!(!plan.has_accounting_reports);
    assert!(!plan.is_active);

    Ok(())
}

#[laravel::test]
async fn a_taken_or_malformed_slug_is_refused(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    Plan::factory().create().slug("bisnis").await?;

    app.post("/platform/plans")
        .acting_as(&super_admin)
        .form(NEW_PLAN)
        .await
        .assert_invalid(&["slug"]);

    app.post("/platform/plans")
        .acting_as(&super_admin)
        .form([("name", "Baru"), ("slug", "Bad Slug!"), ("price", "1000")])
        .await
        .assert_invalid(&["slug"]);

    assert_eq!(Plan::query().get().await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn a_negative_price_or_a_zero_limit_is_refused(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;

    app.post("/platform/plans")
        .acting_as(&super_admin)
        .form([
            ("name", "Baru"),
            ("slug", "baru"),
            ("price", "-1"),
            ("max_outlets", "0"),
            ("max_users", "0"),
        ])
        .await
        .assert_invalid(&["price", "max_outlets", "max_users"]);

    assert_eq!(Plan::query().get().await?.len(), 0);

    Ok(())
}

#[laravel::test]
async fn a_price_with_more_than_two_decimals_is_refused(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;

    app.post("/platform/plans")
        .acting_as(&super_admin)
        .form([("name", "Baru"), ("slug", "baru"), ("price", "1000.123")])
        .await
        .assert_invalid(&["price"]);

    Ok(())
}

#[laravel::test]
async fn the_super_admin_sees_the_edit_form_with_the_plan(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let plan = Plan::factory().create().name("Starter").await?;

    app.get(format!("/platform/plans/{}/edit", plan.id))
        .acting_as(&super_admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("platform/plans/Edit")
        .equals("plan.name", "Starter")
        .equals("plan.slug", plan.slug.as_str());

    Ok(())
}

#[laravel::test]
async fn updating_a_plan_changes_it_and_records_before_and_after(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let plan = Plan::factory()
        .create()
        .name("Starter")
        .price(Decimal::from(99000))
        .await?;

    app.put(format!("/platform/plans/{}", plan.id))
        .acting_as(&super_admin)
        .form([
            ("name", "Starter Plus"),
            ("price", "129000"),
            ("max_outlets", "2"),
            ("has_export", "on"),
            ("is_active", "on"),
        ])
        .await
        .assert_redirect_to("/platform/plans")
        .assert_session_has("status", "Paket berhasil diperbarui.");

    let plan = Plan::find_or_fail(plan.id).await?;
    assert_eq!(plan.name, "Starter Plus");
    assert_eq!(plan.price, Decimal::from(129000));
    assert_eq!(plan.max_outlets, Some(2));
    assert_eq!(plan.max_users, None);
    assert!(plan.has_export);

    let entries = AuditLog::query().get().await?;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].action, "plan.updated");
    assert_eq!(entries[0].subject_id, plan.id);
    assert_eq!(
        logged_price(&entries[0].details["before"]["price"]),
        Decimal::from(99000)
    );
    assert_eq!(
        logged_price(&entries[0].details["after"]["price"]),
        Decimal::from(129000)
    );

    Ok(())
}

#[laravel::test]
async fn the_slug_cannot_be_changed_by_an_update(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let plan = Plan::factory().create().slug("starter").await?;

    app.put(format!("/platform/plans/{}", plan.id))
        .acting_as(&super_admin)
        .form([
            ("name", "Starter"),
            ("slug", "hijacked"),
            ("price", "99000"),
            ("is_active", "on"),
        ])
        .await
        .assert_redirect_to("/platform/plans");

    assert_eq!(Plan::find_or_fail(plan.id).await?.slug, "starter");

    Ok(())
}

#[laravel::test]
async fn an_update_that_changes_nothing_writes_no_audit_entry(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let plan = Plan::factory().create().await?;

    app.put(format!("/platform/plans/{}", plan.id))
        .acting_as(&super_admin)
        .form([
            ("name", plan.name.as_str()),
            ("price", "99000"),
            ("max_outlets", "1"),
            ("max_users", "2"),
            ("max_products", "500"),
            ("is_active", "on"),
        ])
        .await
        .assert_redirect_to("/platform/plans");

    assert_eq!(AuditLog::query().get().await?.len(), 0);

    Ok(())
}

#[laravel::test]
async fn a_plan_is_archived_by_unticking_active(app: Application) -> laravel::Result<()> {
    let super_admin = User::factory().create().await?;
    let plan = Plan::factory().create().await?;

    app.put(format!("/platform/plans/{}", plan.id))
        .acting_as(&super_admin)
        .form([
            ("name", plan.name.as_str()),
            ("price", "99000"),
            ("max_outlets", "1"),
            ("max_users", "2"),
            ("max_products", "500"),
        ])
        .await
        .assert_redirect_to("/platform/plans");

    assert!(!Plan::find_or_fail(plan.id).await?.is_active);
    assert_eq!(Plan::query().get().await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn only_the_super_admin_manages_plans(app: Application) -> laravel::Result<()> {
    let tenant = Tenant::factory().create().await?;
    let admin = User::factory().tenant_admin(&tenant).create().await?;
    let cashier = User::factory().cashier(&tenant).create().await?;
    let plan = Plan::factory().create().name("Starter").await?;
    let edit = format!("/platform/plans/{}/edit", plan.id);
    let update = format!("/platform/plans/{}", plan.id);

    for user in [&admin, &cashier] {
        app.get("/platform/plans").acting_as(user).await.assert_forbidden();
        app.get("/platform/plans/create")
            .acting_as(user)
            .await
            .assert_forbidden();
        app.get(&edit).acting_as(user).await.assert_forbidden();

        app.post("/platform/plans")
            .acting_as(user)
            .form(NEW_PLAN)
            .await
            .assert_forbidden();

        app.put(&update)
            .acting_as(user)
            .form([("name", "Diretas"), ("price", "1")])
            .await
            .assert_forbidden();
    }

    app.get("/platform/plans").await.assert_redirect_to("/login");

    let plans = Plan::query().get().await?;
    assert_eq!(plans.len(), 1);
    assert_eq!(plans[0].name, "Starter");

    Ok(())
}
