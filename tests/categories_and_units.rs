use app::models::{AuditLog, Category, Subscription, Tenant, Unit, User, within_tenant};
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

async fn category_of(tenant: &Tenant, name: &str) -> laravel::Result<Category> {
    Category::factory()
        .for_(Category::tenant, tenant)
        .create()
        .name(name)
        .await
}

async fn unit_of(tenant: &Tenant, name: &str, abbreviation: &str) -> laravel::Result<Unit> {
    Unit::factory()
        .for_(Unit::tenant, tenant)
        .create()
        .name(name)
        .abbreviation(abbreviation)
        .await
}

/// Runs `work` as `tenant`, the way a request of that tenant's user would.
async fn within_tenant_of<T>(tenant: &Tenant, work: impl AsyncFnOnce() -> laravel::Result<T>) -> laravel::Result<T> {
    laravel::context::add("tenant_id", tenant.id);

    within_tenant(work).await
}

// Categories

#[laravel::test]
async fn an_admin_sees_only_their_own_categories_and_can_search_and_filter(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let other = self::shop().await?;
    category_of(&shop.tenant, "Minuman").await?;
    Category::factory()
        .for_(Category::tenant, &shop.tenant)
        .inactive()
        .create()
        .name("Musiman")
        .await?;
    category_of(&other.tenant, "Milik Lain").await?;

    app.get("/admin/categories")
        .acting_as(&shop.admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/categories/Index")
        .equals("categories.total", 2);
    app.get("/admin/categories?q=minum")
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .equals("categories.total", 1);
    app.get("/admin/categories?status=nonaktif")
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .equals("categories.data.0.name", "Musiman");

    Ok(())
}

#[laravel::test]
async fn a_category_code_is_optional_and_kept_in_capitals(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;

    app.post("/admin/categories")
        .acting_as(&shop.admin)
        .form([("name", "Minuman"), ("code", "mnm"), ("tenant_id", "999")])
        .await
        .assert_redirect();
    // Two categories without a code do not clash.
    app.post("/admin/categories")
        .acting_as(&shop.admin)
        .form([("name", "Makanan"), ("code", "")])
        .await
        .assert_redirect();
    app.post("/admin/categories")
        .acting_as(&shop.admin)
        .form([("name", "Alat tulis")])
        .await
        .assert_redirect();

    let all = within_tenant_of(&shop.tenant, async || {
        Category::query().order_by(Category::id.asc()).get().await
    })
    .await?;
    assert_eq!(all.len(), 3);
    assert_eq!(all[0].code.as_deref(), Some("MNM"));
    assert_eq!(all[1].code, None);
    assert!(
        all.iter()
            .all(|category| category.tenant_id == shop.tenant.id && category.is_active)
    );

    Ok(())
}

#[laravel::test]
async fn a_category_name_is_unique_within_a_tenant_whatever_the_case(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let other = self::shop().await?;
    let first = category_of(&shop.tenant, "Minuman").await?;
    let second = category_of(&shop.tenant, "Makanan").await?;

    app.post("/admin/categories")
        .acting_as(&shop.admin)
        .header("x-inertia", "true")
        .form([("name", "MINUMAN")])
        .await
        .assert_status(303)
        .assert_session_has("error", "Nama kategori sudah dipakai kategori lain.");
    // Renaming onto another category's name is refused too; keeping its own name (in other letters) is fine.
    app.put(format!("/admin/categories/{}", second.id))
        .acting_as(&shop.admin)
        .header("x-inertia", "true")
        .form([("name", "minuman")])
        .await
        .assert_status(303)
        .assert_session_has("error", "Nama kategori sudah dipakai kategori lain.");
    app.put(format!("/admin/categories/{}", first.id))
        .acting_as(&shop.admin)
        .form([("name", "MINUMAN")])
        .await
        .assert_redirect();
    // Another tenant may use the same name.
    app.post("/admin/categories")
        .acting_as(&other.admin)
        .form([("name", "Minuman")])
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn a_category_code_is_unique_within_a_tenant(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    app.post("/admin/categories")
        .acting_as(&shop.admin)
        .form([("name", "Minuman"), ("code", "MNM")])
        .await
        .assert_redirect();

    app.post("/admin/categories")
        .acting_as(&shop.admin)
        .header("x-inertia", "true")
        .form([("name", "Minuman dingin"), ("code", "mnm")])
        .await
        .assert_status(303)
        .assert_session_has("error", "Kode kategori sudah dipakai kategori lain.");

    Ok(())
}

#[laravel::test]
async fn category_form_errors_use_the_labels_of_the_form(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;

    app.post("/admin/categories")
        .acting_as(&shop.admin)
        .json(serde_json::json!({ "name": "", "code": "kode salah!" }))
        .await
        .assert_status(422)
        .assert_json_path("errors.name.0", "Nama kategori wajib diisi.")
        .assert_json_path(
            "errors.code.0",
            "Kode kategori hanya boleh berisi huruf, angka, tanda hubung, dan garis bawah.",
        );

    Ok(())
}

#[laravel::test]
async fn another_tenants_category_is_a_404_and_stays_untouched(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let other = self::shop().await?;
    let theirs = category_of(&other.tenant, "Minuman").await?;

    app.get(format!("/admin/categories/{}/edit", theirs.id))
        .acting_as(&shop.admin)
        .await
        .assert_not_found();
    app.put(format!("/admin/categories/{}", theirs.id))
        .acting_as(&shop.admin)
        .form([("name", "Dibajak")])
        .await
        .assert_not_found();
    app.delete(format!("/admin/categories/{}/activation", theirs.id))
        .acting_as(&shop.admin)
        .await
        .assert_not_found();

    let still = within_tenant_of(&other.tenant, async || Category::find(theirs.id).await)
        .await?
        .unwrap();
    assert_eq!(still.name, "Minuman");
    assert!(still.is_active);

    Ok(())
}

#[laravel::test]
async fn deactivating_and_reactivating_a_category_is_audited_once(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let category = category_of(&shop.tenant, "Minuman").await?;

    app.delete(format!("/admin/categories/{}/activation", category.id))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();
    app.delete(format!("/admin/categories/{}/activation", category.id))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();
    app.post(format!("/admin/categories/{}/activation", category.id))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();

    let entries = within_tenant_of(&shop.tenant, async || {
        AuditLog::query()
            .filter(AuditLog::subject_type.eq("category"))
            .order_by(AuditLog::id.asc())
            .get()
            .await
    })
    .await?;
    let actions: Vec<&str> = entries.iter().map(|entry| entry.action.as_str()).collect();
    assert_eq!(actions, ["category.deactivated", "category.activated"]);
    assert_eq!(entries[0].actor_id, Some(shop.admin.id));

    Ok(())
}

// Units

#[laravel::test]
async fn an_admin_sees_only_their_own_units_and_can_search(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let other = self::shop().await?;
    unit_of(&shop.tenant, "Kilogram", "kg").await?;
    unit_of(&shop.tenant, "Botol", "btl").await?;
    unit_of(&other.tenant, "Karung", "krg").await?;

    app.get("/admin/units")
        .acting_as(&shop.admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/units/Index")
        .equals("units.total", 2);
    app.get("/admin/units?q=btl")
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .equals("units.total", 1)
        .equals("units.data.0.name", "Botol");

    Ok(())
}

#[laravel::test]
async fn a_unit_name_and_abbreviation_are_each_unique_within_a_tenant_whatever_the_case(
    app: Application,
) -> laravel::Result<()> {
    let shop = shop().await?;
    let other = self::shop().await?;
    let kilo = unit_of(&shop.tenant, "Kilogram", "kg").await?;
    unit_of(&shop.tenant, "Botol", "btl").await?;

    app.post("/admin/units")
        .acting_as(&shop.admin)
        .header("x-inertia", "true")
        .form([("name", "KILOGRAM"), ("abbreviation", "kilo")])
        .await
        .assert_status(303)
        .assert_session_has("error", "Nama satuan sudah dipakai satuan lain.");
    app.post("/admin/units")
        .acting_as(&shop.admin)
        .header("x-inertia", "true")
        .form([("name", "Kilo besar"), ("abbreviation", "KG")])
        .await
        .assert_status(303)
        .assert_session_has("error", "Singkatan satuan sudah dipakai satuan lain.");
    app.put(format!("/admin/units/{}", kilo.id))
        .acting_as(&shop.admin)
        .form([("name", "kilogram"), ("abbreviation", "KG")])
        .await
        .assert_redirect();
    app.post("/admin/units")
        .acting_as(&other.admin)
        .form([("name", "Kilogram"), ("abbreviation", "kg")])
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn unit_form_errors_use_the_labels_of_the_form(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;

    app.post("/admin/units")
        .acting_as(&shop.admin)
        .json(serde_json::json!({ "name": "", "abbreviation": "" }))
        .await
        .assert_status(422)
        .assert_json_path("errors.name.0", "Nama satuan wajib diisi.")
        .assert_json_path("errors.abbreviation.0", "Singkatan wajib diisi.");

    Ok(())
}

#[laravel::test]
async fn another_tenants_unit_is_a_404_and_deactivating_is_audited_once(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let other = self::shop().await?;
    let theirs = unit_of(&other.tenant, "Kilogram", "kg").await?;
    let mine = unit_of(&shop.tenant, "Botol", "btl").await?;

    app.get(format!("/admin/units/{}/edit", theirs.id))
        .acting_as(&shop.admin)
        .await
        .assert_not_found();
    app.put(format!("/admin/units/{}", theirs.id))
        .acting_as(&shop.admin)
        .form([("name", "Dibajak"), ("abbreviation", "x")])
        .await
        .assert_not_found();
    app.delete(format!("/admin/units/{}/activation", theirs.id))
        .acting_as(&shop.admin)
        .await
        .assert_not_found();

    app.delete(format!("/admin/units/{}/activation", mine.id))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();
    app.delete(format!("/admin/units/{}/activation", mine.id))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();
    let entries = within_tenant_of(&shop.tenant, async || {
        AuditLog::query().filter(AuditLog::subject_type.eq("unit")).get().await
    })
    .await?;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].action, "unit.deactivated");

    let still = within_tenant_of(&other.tenant, async || Unit::find(theirs.id).await)
        .await?
        .unwrap();
    assert!(still.is_active);

    Ok(())
}

// Both pages: who may open them.

#[laravel::test]
async fn only_the_tenant_admin_with_a_live_subscription_manages_categories_and_units(
    app: Application,
) -> laravel::Result<()> {
    let shop = shop().await?;
    let cashier = User::factory().cashier(&shop.tenant).create().await?;
    for path in ["/admin/categories", "/admin/units"] {
        app.get(path).acting_as(&cashier).await.assert_forbidden();
    }
    app.post("/admin/categories")
        .acting_as(&cashier)
        .form([("name", "X")])
        .await
        .assert_forbidden();

    let lapsed = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &lapsed)
        .ended_days_ago(30)
        .create()
        .await?;
    let admin = User::factory().tenant_admin(&lapsed).create().await?;
    for path in ["/admin/categories", "/admin/units"] {
        app.get(path).acting_as(&admin).await.assert_status(402);
    }

    Ok(())
}

// What the database itself guarantees.

#[laravel::test]
async fn the_tenant_role_sees_only_its_own_categories_and_units_and_cannot_write_for_others(
    _app: Application,
) -> laravel::Result<()> {
    let one = Tenant::factory().create().await?;
    let two = Tenant::factory().create().await?;
    category_of(&one, "A").await?;
    category_of(&two, "B").await?;
    unit_of(&one, "Kilogram", "kg").await?;
    unit_of(&two, "Botol", "btl").await?;

    let (categories, units) = db::transaction(async |_| {
        db::query!("SET LOCAL ROLE empatra_app").statement().await?;
        let categories = db::query!("SELECT COUNT(*) FROM categories")
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        let units = db::query!("SELECT COUNT(*) FROM units")
            .scalar::<i64>()
            .await?
            .unwrap_or(0);

        Ok((categories, units))
    })
    .await?;
    assert_eq!((categories, units), (0, 0), "no scope, no rows");

    assert_eq!(
        within_tenant_of(&one, async || Category::query().count().await).await?,
        1
    );
    assert_eq!(within_tenant_of(&one, async || Unit::query().count().await).await?, 1);

    let other_id = two.id as i64;
    let category = within_tenant_of(&one, async || {
        db::query!("INSERT INTO categories (tenant_id, name) VALUES ({other_id}, 'X')")
            .insert()
            .await?;

        Ok(())
    })
    .await;
    let unit = within_tenant_of(&one, async || {
        db::query!("INSERT INTO units (tenant_id, name, abbreviation) VALUES ({other_id}, 'X', 'x')")
            .insert()
            .await?;

        Ok(())
    })
    .await;
    assert!(category.is_err() && unit.is_err());

    Ok(())
}

#[laravel::test]
async fn the_unique_indexes_hold_even_when_the_action_check_is_skipped(_app: Application) -> laravel::Result<()> {
    let tenant = Tenant::factory().create().await?;
    category_of(&tenant, "Minuman").await?;
    unit_of(&tenant, "Kilogram", "kg").await?;
    let id = tenant.id as i64;

    let name = db::transaction(async |_| {
        db::query!("INSERT INTO categories (tenant_id, name) VALUES ({id}, 'MINUMAN')")
            .insert()
            .await
    })
    .await;
    let abbreviation = db::transaction(async |_| {
        db::query!("INSERT INTO units (tenant_id, name, abbreviation) VALUES ({id}, 'Lain', 'KG')")
            .insert()
            .await
    })
    .await;
    assert!(name.is_err() && abbreviation.is_err());

    Ok(())
}
