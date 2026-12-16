use app::models::{AuditLog, Outlet, Subscription, Tenant, User, Warehouse, within_tenant};
use laravel::db;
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
        .max_outlets(None::<i32>)
        .await?;

    Ok(Shop {
        admin: User::factory().tenant_admin(&tenant).create().await?,
        tenant,
    })
}

async fn warehouse_of(tenant: &Tenant, code: &str) -> laravel::Result<Warehouse> {
    Warehouse::factory()
        .for_(Warehouse::tenant, tenant)
        .create()
        .code(code)
        .await
}

async fn outlet_with(tenant: &Tenant, code: &str, warehouse: &Warehouse) -> laravel::Result<Outlet> {
    Outlet::factory()
        .for_(Outlet::tenant, tenant)
        .create()
        .code(code)
        .name(format!("Outlet {code}"))
        .default_warehouse_id(warehouse.id)
        .await
}

fn form(code: &str, name: &str) -> [(&'static str, String); 2] {
    [("code", code.to_string()), ("name", name.to_string())]
}

/// Runs `work` as `tenant`, the way a request of that tenant's user would.
async fn within_tenant_of<T>(tenant: &Tenant, work: impl AsyncFnOnce() -> laravel::Result<T>) -> laravel::Result<T> {
    laravel::context::add("tenant_id", tenant.id);

    within_tenant(work).await
}

#[laravel::test]
async fn an_admin_sees_only_their_own_warehouses_and_can_search_and_filter(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let other = self::shop().await?;
    warehouse_of(&shop.tenant, "UTAMA").await?;
    Warehouse::factory()
        .for_(Warehouse::tenant, &shop.tenant)
        .inactive()
        .create()
        .code("LAMA")
        .await?;
    warehouse_of(&other.tenant, "MILIK-LAIN").await?;

    app.get("/admin/warehouses")
        .acting_as(&shop.admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/warehouses/Index")
        .equals("warehouses.total", 2);
    app.get("/admin/warehouses?q=utama")
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .equals("warehouses.total", 1);
    app.get("/admin/warehouses?status=nonaktif")
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .equals("warehouses.data.0.code", "LAMA");

    Ok(())
}

#[laravel::test]
async fn an_admin_adds_a_warehouse_with_the_code_in_capitals(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;

    app.post("/admin/warehouses")
        .acting_as(&shop.admin)
        .form([
            ("code", "gd-01"),
            ("name", "Gudang Satu"),
            ("address", "Jl. Merdeka 1"),
            ("tenant_id", "999"),
        ])
        .await
        .assert_redirect();

    let all = within_tenant_of(&shop.tenant, async || Warehouse::query().get().await).await?;
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].code, "GD-01");
    assert_eq!(all[0].tenant_id, shop.tenant.id);
    assert!(all[0].is_active);

    Ok(())
}

#[laravel::test]
async fn a_code_is_unique_within_a_tenant_but_not_across_tenants(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let other = self::shop().await?;
    warehouse_of(&shop.tenant, "UTAMA").await?;

    app.post("/admin/warehouses")
        .acting_as(&shop.admin)
        .header("x-inertia", "true")
        .form(form("utama", "Kembar"))
        .await
        .assert_status(303)
        .assert_session_has("error", "Kode gudang sudah dipakai gudang lain.");
    app.post("/admin/warehouses")
        .acting_as(&other.admin)
        .form(form("utama", "Punya Tenant Lain"))
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn the_form_errors_use_the_labels_of_the_form(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;

    app.post("/admin/warehouses")
        .acting_as(&shop.admin)
        .json(serde_json::json!({ "code": "", "name": "" }))
        .await
        .assert_status(422)
        .assert_json_path("errors.code.0", "Kode gudang wajib diisi.")
        .assert_json_path("errors.name.0", "Nama gudang wajib diisi.");

    Ok(())
}

#[laravel::test]
async fn another_tenants_warehouse_is_a_404_and_stays_untouched(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let other = self::shop().await?;
    let theirs = warehouse_of(&other.tenant, "UTAMA").await?;

    app.get(format!("/admin/warehouses/{}/edit", theirs.id))
        .acting_as(&shop.admin)
        .await
        .assert_not_found();
    app.put(format!("/admin/warehouses/{}", theirs.id))
        .acting_as(&shop.admin)
        .form(form("UTAMA", "Dibajak"))
        .await
        .assert_not_found();
    app.delete(format!("/admin/warehouses/{}/activation", theirs.id))
        .acting_as(&shop.admin)
        .await
        .assert_not_found();

    let still = within_tenant_of(&other.tenant, async || Warehouse::find(theirs.id).await)
        .await?
        .unwrap();
    assert_eq!(still.name, theirs.name);
    assert!(still.is_active);

    Ok(())
}

#[laravel::test]
async fn only_the_tenant_admin_with_a_live_subscription_manages_warehouses(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let cashier = User::factory().cashier(&shop.tenant).create().await?;
    app.get("/admin/warehouses")
        .acting_as(&cashier)
        .await
        .assert_forbidden();
    app.post("/admin/warehouses")
        .acting_as(&cashier)
        .form(form("X", "X"))
        .await
        .assert_forbidden();

    let lapsed = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &lapsed)
        .ended_days_ago(30)
        .create()
        .await?;
    let admin = User::factory().tenant_admin(&lapsed).create().await?;
    app.get("/admin/warehouses").acting_as(&admin).await.assert_status(402);

    Ok(())
}

#[laravel::test]
async fn deactivating_and_reactivating_a_warehouse_is_audited_once(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let warehouse = warehouse_of(&shop.tenant, "UTAMA").await?;

    app.delete(format!("/admin/warehouses/{}/activation", warehouse.id))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();
    // Doing it again changes nothing and writes nothing.
    app.delete(format!("/admin/warehouses/{}/activation", warehouse.id))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();
    app.post(format!("/admin/warehouses/{}/activation", warehouse.id))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();

    let entries = within_tenant_of(&shop.tenant, async || {
        AuditLog::query()
            .filter(AuditLog::subject_type.eq("warehouse"))
            .order_by(AuditLog::id.asc())
            .get()
            .await
    })
    .await?;
    let actions: Vec<&str> = entries.iter().map(|entry| entry.action.as_str()).collect();
    assert_eq!(actions, ["warehouse.deactivated", "warehouse.activated"]);
    assert_eq!(entries[0].actor_id, Some(shop.admin.id));

    Ok(())
}

#[laravel::test]
async fn a_warehouse_that_is_an_outlets_default_cannot_be_deactivated_until_that_changes(
    app: Application,
) -> laravel::Result<()> {
    let shop = shop().await?;
    let warehouse = warehouse_of(&shop.tenant, "UTAMA").await?;
    let outlet = outlet_with(&shop.tenant, "PUSAT", &warehouse).await?;

    app.delete(format!("/admin/warehouses/{}/activation", warehouse.id))
        .acting_as(&shop.admin)
        .header("x-inertia", "true")
        .await
        .assert_status(303)
        .assert_session_has(
            "error",
            "Gudang ini masih menjadi gudang default outlet Outlet PUSAT. Ganti gudang default outlet itu lebih dulu.",
        );
    assert!(
        within_tenant_of(&shop.tenant, async || Warehouse::find(warehouse.id).await)
            .await?
            .unwrap()
            .is_active
    );

    // Clearing the outlet's default frees the warehouse.
    app.put(format!("/admin/outlets/{}", outlet.id))
        .acting_as(&shop.admin)
        .form(form("PUSAT", "Outlet PUSAT"))
        .await
        .assert_redirect();
    app.delete(format!("/admin/warehouses/{}/activation", warehouse.id))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();
    assert!(
        !within_tenant_of(&shop.tenant, async || Warehouse::find(warehouse.id).await)
            .await?
            .unwrap()
            .is_active
    );

    Ok(())
}

#[laravel::test]
async fn the_refusal_names_a_few_outlets_and_counts_the_rest(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let warehouse = warehouse_of(&shop.tenant, "UTAMA").await?;
    for code in ["A", "B", "C", "D", "E"] {
        outlet_with(&shop.tenant, code, &warehouse).await?;
    }

    app.delete(format!("/admin/warehouses/{}/activation", warehouse.id))
        .acting_as(&shop.admin)
        .header("x-inertia", "true")
        .await
        .assert_status(303)
        .assert_session_has(
            "error",
            "Gudang ini masih menjadi gudang default outlet Outlet A, Outlet B, Outlet C dan 2 outlet lain. Ganti gudang default outlet itu lebih dulu.",
        );

    Ok(())
}

#[laravel::test]
async fn an_outlet_picks_only_an_active_warehouse_of_its_own_tenant(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let other = self::shop().await?;
    let mine = warehouse_of(&shop.tenant, "UTAMA").await?;
    let closed = Warehouse::factory()
        .for_(Warehouse::tenant, &shop.tenant)
        .inactive()
        .create()
        .code("TUTUP")
        .await?;
    let theirs = warehouse_of(&other.tenant, "UTAMA").await?;

    app.post("/admin/outlets")
        .acting_as(&shop.admin)
        .form([
            ("code", "PUSAT".to_string()),
            ("name", "Pusat".to_string()),
            ("default_warehouse_id", mine.id.to_string()),
        ])
        .await
        .assert_redirect();
    let saved = within_tenant_of(&shop.tenant, async || Outlet::query().first().await)
        .await?
        .unwrap();
    assert_eq!(saved.default_warehouse_id, Some(mine.id));

    for refused in [closed.id, theirs.id, 999_999] {
        app.post("/admin/outlets")
            .acting_as(&shop.admin)
            .header("x-inertia", "true")
            .form([
                ("code", "BARU".to_string()),
                ("name", "Baru".to_string()),
                ("default_warehouse_id", refused.to_string()),
            ])
            .await
            .assert_status(303)
            .assert_session_has("error", "Gudang default tidak ditemukan atau sudah tidak aktif.");
    }
    assert_eq!(
        within_tenant_of(&shop.tenant, async || Outlet::query().count().await).await?,
        1
    );

    Ok(())
}

#[laravel::test]
async fn the_outlet_pages_offer_active_warehouses_and_name_the_default(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let other = self::shop().await?;
    let mine = warehouse_of(&shop.tenant, "UTAMA").await?;
    Warehouse::factory()
        .for_(Warehouse::tenant, &shop.tenant)
        .inactive()
        .create()
        .code("TUTUP")
        .await?;
    warehouse_of(&other.tenant, "ASING").await?;
    let outlet = outlet_with(&shop.tenant, "PUSAT", &mine).await?;

    app.get("/admin/outlets/create")
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .has_count("warehouses", 1)
        .equals("warehouses.0.code", "UTAMA");
    app.get(format!("/admin/outlets/{}/edit", outlet.id))
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .has_count("warehouses", 1)
        .equals("outlet.default_warehouse_id", mine.id);
    app.get("/admin/outlets")
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .has_count("warehouses", 1)
        .equals("warehouses.0.name", mine.name.as_str());

    Ok(())
}

// What the database itself guarantees.

#[laravel::test]
async fn the_composite_key_stops_an_outlet_from_pointing_at_another_tenants_warehouse(
    _app: Application,
) -> laravel::Result<()> {
    let one = Tenant::factory().create().await?;
    let two = Tenant::factory().create().await?;
    let mine = warehouse_of(&one, "UTAMA").await?;
    let theirs = warehouse_of(&two, "UTAMA").await?;
    let outlet = outlet_with(&one, "PUSAT", &mine).await?;
    let (outlet_id, theirs_id, mine_id) = (outlet.id as i64, theirs.id as i64, mine.id as i64);

    // Superuser skips row-level security, so only the foreign key can refuse this.
    let across = db::transaction(async |_| {
        db::query!("UPDATE outlets SET default_warehouse_id = {theirs_id} WHERE id = {outlet_id}")
            .update()
            .await
    })
    .await;
    assert!(
        across.is_err(),
        "a warehouse of another tenant must be refused by the database"
    );

    let same = db::query!("UPDATE outlets SET default_warehouse_id = {mine_id} WHERE id = {outlet_id}")
        .update()
        .await?;
    assert_eq!(same, 1);

    Ok(())
}

#[laravel::test]
async fn the_tenant_role_sees_no_warehouses_without_a_scope_and_only_its_own_within_one(
    _app: Application,
) -> laravel::Result<()> {
    let one = Tenant::factory().create().await?;
    let two = Tenant::factory().create().await?;
    warehouse_of(&one, "A1").await?;
    warehouse_of(&one, "A2").await?;
    warehouse_of(&two, "B1").await?;

    let without_scope = db::transaction(async |_| {
        db::query!("SET LOCAL ROLE empatra_app").statement().await?;

        Ok(db::query!("SELECT COUNT(*) FROM warehouses")
            .scalar::<i64>()
            .await?
            .unwrap_or(0))
    })
    .await?;
    assert_eq!(without_scope, 0);
    assert_eq!(
        within_tenant_of(&one, async || Warehouse::query().count().await).await?,
        2
    );
    assert_eq!(
        within_tenant_of(&two, async || Warehouse::query().count().await).await?,
        1
    );

    let other_id = two.id as i64;
    let insert = within_tenant_of(&one, async || {
        db::query!("INSERT INTO warehouses (tenant_id, code, name) VALUES ({other_id}, 'X', 'X')")
            .insert()
            .await?;

        Ok(())
    })
    .await;
    assert!(insert.is_err());

    Ok(())
}

#[laravel::test]
async fn the_helper_secured_the_table_and_the_outlet_key_is_composite(_app: Application) -> laravel::Result<()> {
    let forced = db::query!("SELECT relforcerowsecurity FROM pg_class WHERE relname = 'warehouses'")
        .scalar::<bool>()
        .await?;
    assert_eq!(forced, Some(true));

    let columns = db::query!(
        "SELECT COUNT(*) FROM information_schema.key_column_usage
         WHERE table_name = 'outlets' AND constraint_name IN
            (SELECT constraint_name FROM information_schema.table_constraints
             WHERE table_name = 'outlets' AND constraint_type = 'FOREIGN KEY')
           AND column_name IN ('tenant_id', 'default_warehouse_id')"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);
    assert!(
        columns >= 3,
        "the default-warehouse key covers tenant_id and the warehouse id"
    );

    Ok(())
}
