use app::actions::{Limited, PlanLimits};
use app::models::{AuditLog, Outlet, Subscription, Tenant, User, within_tenant};
use laravel::db;
use laravel::testing::prelude::*;

struct Shop {
    tenant: Tenant,
    admin: User,
}

/// A tenant on a running trial whose plan allows `max_outlets` outlets (`None` is unlimited).
async fn shop(max_outlets: Option<i32>) -> laravel::Result<Shop> {
    let tenant = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &tenant)
        .create()
        .max_outlets(max_outlets)
        .plan_name("Starter")
        .await?;

    Ok(Shop {
        admin: User::factory().tenant_admin(&tenant).create().await?,
        tenant,
    })
}

async fn outlet_of(tenant: &Tenant, code: &str) -> laravel::Result<Outlet> {
    Outlet::factory().for_(Outlet::tenant, tenant).create().code(code).await
}

fn form(code: &str, name: &str) -> [(&'static str, String); 2] {
    [("code", code.to_string()), ("name", name.to_string())]
}

#[laravel::test]
async fn an_admin_sees_only_their_own_outlets(app: Application) -> laravel::Result<()> {
    let shop = shop(Some(5)).await?;
    let other = Tenant::factory().create().await?;
    outlet_of(&shop.tenant, "B-PUSAT").await?;
    outlet_of(&shop.tenant, "A-CABANG").await?;
    outlet_of(&other, "MILIK-LAIN").await?;

    app.get("/admin/outlets")
        .acting_as(&shop.admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/outlets/Index")
        .equals("outlets.total", 2)
        .has_count("outlets.data", 2)
        .equals("usage.active", 2)
        .equals("usage.max", 5);

    Ok(())
}

#[laravel::test]
async fn the_list_is_searchable_filterable_and_has_25_rows_a_page(app: Application) -> laravel::Result<()> {
    let shop = shop(None).await?;
    for number in 0..26 {
        outlet_of(&shop.tenant, &format!("CAB-{number:02}")).await?;
    }
    Outlet::factory()
        .for_(Outlet::tenant, &shop.tenant)
        .inactive()
        .create()
        .code("TUTUP")
        .name("Toko Lama")
        .await?;

    app.get("/admin/outlets")
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .equals("outlets.total", 27)
        .has_count("outlets.data", 25);
    app.get("/admin/outlets?page=2")
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .has_count("outlets.data", 2);
    app.get("/admin/outlets?q=tutup")
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .equals("outlets.total", 1);
    app.get("/admin/outlets?status=nonaktif")
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .equals("outlets.total", 1)
        .equals("outlets.data.0.code", "TUTUP");

    Ok(())
}

#[laravel::test]
async fn an_admin_adds_an_outlet_and_the_code_is_kept_in_capitals(app: Application) -> laravel::Result<()> {
    let shop = shop(Some(2)).await?;

    app.post("/admin/outlets")
        .acting_as(&shop.admin)
        .form([
            ("code", "cab-01"),
            ("name", "Cabang Satu"),
            ("phone", "+62 341 123-456"),
            ("manager_name", "Sari"),
            ("tenant_id", "999"),
        ])
        .await
        .assert_redirect();

    let outlets = within_tenant_of(&shop.tenant, async || Outlet::query().get().await).await?;
    assert_eq!(outlets.len(), 1);
    assert_eq!(outlets[0].code, "CAB-01");
    assert_eq!(outlets[0].tenant_id, shop.tenant.id);
    assert!(outlets[0].is_active);
    assert_eq!(outlets[0].manager_name.as_deref(), Some("Sari"));

    Ok(())
}

#[laravel::test]
async fn a_code_is_unique_within_a_tenant_but_not_across_tenants(app: Application) -> laravel::Result<()> {
    let shop = shop(None).await?;
    let other = self::shop(None).await?;
    outlet_of(&shop.tenant, "PUSAT").await?;

    app.post("/admin/outlets")
        .acting_as(&shop.admin)
        .header("x-inertia", "true")
        .form(form("pusat", "Kembar"))
        .await
        .assert_status(303)
        .assert_session_has("error", "Kode outlet sudah dipakai outlet lain.");

    app.post("/admin/outlets")
        .acting_as(&other.admin)
        .form(form("pusat", "Punya Tenant Lain"))
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn the_form_errors_are_in_indonesian_with_the_labels_of_the_form(app: Application) -> laravel::Result<()> {
    let shop = shop(None).await?;

    app.post("/admin/outlets")
        .acting_as(&shop.admin)
        .header("x-inertia", "true")
        .form([("code", "bad code!"), ("name", "")])
        .await
        .assert_status(302)
        .assert_invalid(&["code", "name"]);

    let response = app
        .post("/admin/outlets")
        .acting_as(&shop.admin)
        .json(serde_json::json!({ "code": "", "name": "" }))
        .await;
    response
        .assert_status(422)
        .assert_json_path("errors.code.0", "Kode outlet wajib diisi.")
        .assert_json_path("errors.name.0", "Nama outlet wajib diisi.");

    Ok(())
}

#[laravel::test]
async fn the_plan_limit_stops_a_new_outlet_and_names_the_limit_and_the_plan(app: Application) -> laravel::Result<()> {
    let shop = shop(Some(1)).await?;
    outlet_of(&shop.tenant, "PUSAT").await?;

    app.post("/admin/outlets")
        .acting_as(&shop.admin)
        .header("x-inertia", "true")
        .form(form("CAB", "Cabang"))
        .await
        .assert_status(303)
        .assert_session_has(
            "error",
            "Batas outlet paket Starter sudah tercapai (1). Nonaktifkan yang tidak dipakai, atau perpanjang atau pilih paket.",
        );

    assert_eq!(
        within_tenant_of(&shop.tenant, async || Outlet::query().count().await).await?,
        1
    );

    Ok(())
}

#[laravel::test]
async fn deactivating_frees_room_and_reactivating_counts_against_the_limit(app: Application) -> laravel::Result<()> {
    let shop = shop(Some(1)).await?;
    let first = outlet_of(&shop.tenant, "PUSAT").await?;

    app.delete(format!("/admin/outlets/{}/activation", first.id))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();
    app.post("/admin/outlets")
        .acting_as(&shop.admin)
        .form(form("CAB", "Cabang"))
        .await
        .assert_redirect();

    app.post(format!("/admin/outlets/{}/activation", first.id))
        .acting_as(&shop.admin)
        .header("x-inertia", "true")
        .await
        .assert_status(303)
        .assert_session_present("error");

    let entries = within_tenant_of(&shop.tenant, async || {
        AuditLog::query()
            .filter(AuditLog::subject_type.eq("outlet"))
            .get()
            .await
    })
    .await?;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].action, "outlet.deactivated");
    assert_eq!(entries[0].actor_id, Some(shop.admin.id));
    assert_eq!(entries[0].tenant_id, Some(shop.tenant.id));

    Ok(())
}

#[laravel::test]
async fn a_tenant_over_its_limit_keeps_its_outlets_but_cannot_add_or_reactivate(
    app: Application,
) -> laravel::Result<()> {
    // Two active outlets under a plan of one: the tenant moved to a smaller plan.
    let shop = shop(Some(1)).await?;
    let kept = outlet_of(&shop.tenant, "SATU").await?;
    outlet_of(&shop.tenant, "DUA").await?;
    let closed = Outlet::factory()
        .for_(Outlet::tenant, &shop.tenant)
        .inactive()
        .create()
        .code("TUTUP")
        .await?;

    app.post("/admin/outlets")
        .acting_as(&shop.admin)
        .header("x-inertia", "true")
        .form(form("BARU", "Baru"))
        .await
        .assert_status(303);
    app.post(format!("/admin/outlets/{}/activation", closed.id))
        .acting_as(&shop.admin)
        .header("x-inertia", "true")
        .await
        .assert_status(303);
    // Editing and deactivating still work, and nothing was lost.
    app.put(format!("/admin/outlets/{}", kept.id))
        .acting_as(&shop.admin)
        .form(form("SATU", "Nama Baru"))
        .await
        .assert_redirect();
    app.delete(format!("/admin/outlets/{}/activation", kept.id))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();

    assert_eq!(
        within_tenant_of(&shop.tenant, async || Outlet::query().count().await).await?,
        3
    );

    Ok(())
}

#[laravel::test]
async fn another_tenants_outlet_is_a_404_and_stays_untouched(app: Application) -> laravel::Result<()> {
    let shop = shop(None).await?;
    let other = self::shop(None).await?;
    let theirs = outlet_of(&other.tenant, "PUSAT").await?;

    app.get(format!("/admin/outlets/{}/edit", theirs.id))
        .acting_as(&shop.admin)
        .await
        .assert_not_found();
    app.put(format!("/admin/outlets/{}", theirs.id))
        .acting_as(&shop.admin)
        .form(form("PUSAT", "Dibajak"))
        .await
        .assert_not_found();
    app.delete(format!("/admin/outlets/{}/activation", theirs.id))
        .acting_as(&shop.admin)
        .await
        .assert_not_found();
    app.post(format!("/admin/outlets/{}/activation", theirs.id))
        .acting_as(&shop.admin)
        .await
        .assert_not_found();

    let still = within_tenant_of(&other.tenant, async || Outlet::find(theirs.id).await)
        .await?
        .unwrap();
    assert_eq!(still.name, theirs.name);
    assert!(still.is_active);

    Ok(())
}

#[laravel::test]
async fn only_the_tenant_admin_manages_outlets(app: Application) -> laravel::Result<()> {
    let shop = shop(None).await?;
    let cashier = User::factory().cashier(&shop.tenant).create().await?;
    let super_admin = User::factory().create().await?;

    for user in [&cashier, &super_admin] {
        app.get("/admin/outlets").acting_as(user).await.assert_forbidden();
        app.post("/admin/outlets")
            .acting_as(user)
            .form(form("X", "X"))
            .await
            .assert_forbidden();
    }

    Ok(())
}

#[laravel::test]
async fn a_tenant_whose_subscription_has_lapsed_cannot_manage_outlets(app: Application) -> laravel::Result<()> {
    let tenant = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &tenant)
        .ended_days_ago(30)
        .create()
        .await?;
    let admin = User::factory().tenant_admin(&tenant).create().await?;

    app.get("/admin/outlets").acting_as(&admin).await.assert_status(402);

    Ok(())
}

#[laravel::test]
async fn limits_come_from_the_latest_subscription_and_none_means_no_plan(_app: Application) -> laravel::Result<()> {
    let shop = shop(Some(3)).await?;
    let limits = PlanLimits::of(shop.tenant.id).await?;
    assert_eq!(limits.max(Limited::Outlets), Some(3));
    assert!(limits.ensure_room(Limited::Outlets, 2).is_ok());
    assert!(limits.ensure_room(Limited::Outlets, 3).is_err());

    let unlimited = self::shop(None).await?;
    assert!(
        PlanLimits::of(unlimited.tenant.id)
            .await?
            .ensure_room(Limited::Outlets, 1_000_000)
            .is_ok()
    );

    let nobody = Tenant::factory().create().await?;
    assert!(PlanLimits::find(nobody.id).await?.is_none());
    assert!(PlanLimits::of(nobody.id).await.is_err());

    Ok(())
}

/// Runs `work` as `tenant`, the way a request of that tenant's user would.
async fn within_tenant_of<T>(tenant: &Tenant, work: impl AsyncFnOnce() -> laravel::Result<T>) -> laravel::Result<T> {
    laravel::context::add("tenant_id", tenant.id);

    within_tenant(work).await
}

// What the database itself guarantees, as the restricted role the application uses for tenant data.

#[laravel::test]
async fn the_tenant_role_sees_no_outlets_without_a_scope_and_only_its_own_within_one(
    _app: Application,
) -> laravel::Result<()> {
    let one = Tenant::factory().create().await?;
    let two = Tenant::factory().create().await?;
    outlet_of(&one, "A1").await?;
    outlet_of(&one, "A2").await?;
    outlet_of(&two, "B1").await?;

    let without_scope = db::transaction(async |_| {
        db::query!("SET LOCAL ROLE empatra_app").statement().await?;

        Ok(db::query!("SELECT COUNT(*) FROM outlets")
            .scalar::<i64>()
            .await?
            .unwrap_or(0))
    })
    .await?;
    assert_eq!(without_scope, 0);

    assert_eq!(within_tenant_of(&one, async || Outlet::query().count().await).await?, 2);
    assert_eq!(within_tenant_of(&two, async || Outlet::query().count().await).await?, 1);

    Ok(())
}

#[laravel::test]
async fn the_database_refuses_an_outlet_written_for_another_tenant(_app: Application) -> laravel::Result<()> {
    let one = Tenant::factory().create().await?;
    let two = Tenant::factory().create().await?;
    outlet_of(&two, "B1").await?;
    let other_id = two.id as i64;

    let insert = within_tenant_of(&one, async || {
        db::query!("INSERT INTO outlets (tenant_id, code, name) VALUES ({other_id}, 'X', 'X')")
            .insert()
            .await?;

        Ok(())
    })
    .await;
    assert!(insert.is_err());

    let moved = within_tenant_of(&one, async || {
        db::query!("UPDATE outlets SET name = 'dibajak' WHERE tenant_id = {other_id}")
            .update()
            .await
    })
    .await?;
    assert_eq!(moved, 0, "another tenant's row is invisible, so nothing is updated");

    Ok(())
}

#[laravel::test]
async fn the_helper_turned_on_and_forced_row_level_security_and_the_tenant_role_cannot_lock_tenants(
    _app: Application,
) -> laravel::Result<()> {
    let enabled = db::query!("SELECT relrowsecurity FROM pg_class WHERE relname = 'outlets'")
        .scalar::<bool>()
        .await?;
    let forced = db::query!("SELECT relforcerowsecurity FROM pg_class WHERE relname = 'outlets'")
        .scalar::<bool>()
        .await?;
    assert_eq!((enabled, forced), (Some(true), Some(true)));

    let policies = db::query!("SELECT COUNT(*) FROM pg_policies WHERE tablename = 'outlets'")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    assert_eq!(policies, 1);

    // The reason the tenant row is locked outside `within_tenant`: the tenant role has no rights on `tenants`.
    let locked = db::transaction(async |_| {
        db::query!("SET LOCAL ROLE empatra_app").statement().await?;
        db::query!("SELECT id FROM tenants FOR UPDATE").scalar::<i64>().await?;

        Ok(())
    })
    .await;
    assert!(locked.is_err());

    Ok(())
}
