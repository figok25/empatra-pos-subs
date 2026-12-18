use app::models::{AuditLog, Outlet, Subscription, Tenant, User, UserOutlet, within_tenant};
use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

struct Shop {
    tenant: Tenant,
    admin: User,
}

/// A tenant on a running trial whose plan allows `max_users` users (`None` is unlimited).
async fn shop(max_users: Option<i32>) -> laravel::Result<Shop> {
    let tenant = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &tenant)
        .create()
        .max_users(max_users)
        .max_outlets(None::<i32>)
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

async fn cashier_of(tenant: &Tenant, email: &str) -> laravel::Result<User> {
    User::factory().cashier(tenant).create().email(email).await
}

async fn assign(tenant: &Tenant, user: &User, outlet: &Outlet) -> laravel::Result<()> {
    let (tenant_id, user_id, outlet_id) = (tenant.id as i64, user.id as i64, outlet.id as i64);

    db::query!("INSERT INTO user_outlets (tenant_id, user_id, outlet_id) VALUES ({tenant_id}, {user_id}, {outlet_id})")
        .insert()
        .await?;

    Ok(())
}

/// Runs `work` as `tenant`, the way a request of that tenant's user would.
async fn within_tenant_of<T>(tenant: &Tenant, work: impl AsyncFnOnce() -> laravel::Result<T>) -> laravel::Result<T> {
    laravel::context::add("tenant_id", tenant.id);

    within_tenant(work).await
}

async fn assigned_codes(tenant: &Tenant, user: &User) -> laravel::Result<Vec<String>> {
    let user_id = user.id;
    let mut codes: Vec<String> = within_tenant_of(tenant, async || {
        let rows = UserOutlet::query()
            .filter(UserOutlet::user_id.eq(user_id))
            .get()
            .await?;
        let ids: Vec<u64> = rows.iter().map(|row| row.outlet_id).collect();

        Outlet::query().filter(Outlet::id.is_in(ids)).get().await
    })
    .await?
    .into_iter()
    .map(|outlet| outlet.code)
    .collect();
    codes.sort();

    Ok(codes)
}

async fn user_entries(tenant: &Tenant) -> laravel::Result<Vec<AuditLog>> {
    within_tenant_of(tenant, async || {
        AuditLog::query()
            .filter(AuditLog::subject_type.eq("user"))
            .order_by(AuditLog::id.asc())
            .get()
            .await
    })
    .await
}

async fn sign_in(app: &Application, email: &str, password: &str) -> TestResponse {
    app.post("/login")
        .form([("email", email), ("password", password)])
        .await
}

#[laravel::test]
async fn an_admin_sees_only_the_cashiers_of_their_own_tenant(app: Application) -> laravel::Result<()> {
    let shop = shop(Some(10)).await?;
    let other = self::shop(None).await?;
    cashier_of(&shop.tenant, "a@toko.test").await?;
    let off = cashier_of(&shop.tenant, "b@toko.test").await?;
    cashier_of(&other.tenant, "c@lain.test").await?;
    app.delete(format!("/admin/cashiers/{}/activation", off.id))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();

    app.get("/admin/cashiers")
        .acting_as(&shop.admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/cashiers/Index")
        .equals("cashiers.total", 2)
        .equals("usage.active", 2)
        .equals("usage.max", 10);
    app.get("/admin/cashiers?status=nonaktif")
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .equals("cashiers.total", 1)
        .equals("cashiers.data.0.email", "b@toko.test");
    app.get("/admin/cashiers?q=a@toko")
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .equals("cashiers.total", 1);

    Ok(())
}

#[laravel::test]
async fn an_admin_adds_a_cashier_who_can_then_sign_in(app: Application) -> laravel::Result<()> {
    let shop = shop(Some(5)).await?;
    let pusat = outlet_of(&shop.tenant, "PUSAT").await?;
    outlet_of(&shop.tenant, "CABANG").await?;

    app.post("/admin/cashiers")
        .acting_as(&shop.admin)
        .json(json!({
            "name": "Sari",
            "email": "Sari@Toko.Test",
            "password": "rahasia-123",
            "outlet_ids": [pusat.id],
            "role": "super_admin",
            "tenant_id": 999,
        }))
        .await
        .assert_redirect();

    let cashier = User::query()
        .filter(User::email.eq("sari@toko.test"))
        .first()
        .await?
        .unwrap();
    assert_eq!(
        cashier.role,
        app::models::Role::Cashier,
        "the role never comes from the form"
    );
    assert_eq!(cashier.tenant_id, Some(shop.tenant.id));
    assert!(cashier.deactivated_at.is_none());
    assert_eq!(assigned_codes(&shop.tenant, &cashier).await?, vec!["PUSAT".to_string()]);

    sign_in(&app, "sari@toko.test", "rahasia-123")
        .await
        .assert_authenticated_as(&cashier);

    let entries = user_entries(&shop.tenant).await?;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].action, "user.created");
    assert_eq!(entries[0].actor_id, Some(shop.admin.id));
    assert_eq!(entries[0].details["outlets"], json!(["PUSAT"]));
    assert!(
        !entries[0].details.to_string().contains("rahasia"),
        "a password never reaches the audit trail"
    );

    Ok(())
}

#[laravel::test]
async fn the_form_errors_are_in_indonesian_with_the_labels_of_the_form(app: Application) -> laravel::Result<()> {
    let shop = shop(None).await?;

    app.post("/admin/cashiers")
        .acting_as(&shop.admin)
        .header("x-inertia", "true")
        .form([("name", ""), ("email", "bukan-email"), ("password", "pendek")])
        .await
        .assert_status(302)
        .assert_invalid(&["name", "email", "password"]);

    app.post("/admin/cashiers")
        .acting_as(&shop.admin)
        .json(json!({ "name": "", "email": "", "password": "" }))
        .await
        .assert_status(422)
        .assert_json_path("errors.name.0", "Nama wajib diisi.")
        .assert_json_path("errors.email.0", "Email wajib diisi.")
        .assert_json_path("errors.password.0", "Kata sandi wajib diisi.");
    app.post("/admin/cashiers")
        .acting_as(&shop.admin)
        .json(json!({ "name": "Sari", "email": "sari@toko.test", "password": "pendek" }))
        .await
        .assert_json_path("errors.password.0", "Kata sandi minimal 8 karakter.");

    Ok(())
}

#[laravel::test]
async fn an_email_is_unique_across_the_whole_platform(app: Application) -> laravel::Result<()> {
    let shop = shop(None).await?;
    let other = self::shop(None).await?;
    cashier_of(&other.tenant, "sari@toko.test").await?;

    app.post("/admin/cashiers")
        .acting_as(&shop.admin)
        .header("x-inertia", "true")
        .json(json!({ "name": "Sari", "email": "SARI@toko.test", "password": "rahasia-123" }))
        .await
        .assert_status(303)
        .assert_session_has("error", "Email sudah dipakai.");

    let mine = cashier_of(&shop.tenant, "budi@toko.test").await?;
    app.put(format!("/admin/cashiers/{}", mine.id))
        .acting_as(&shop.admin)
        .header("x-inertia", "true")
        .json(json!({ "name": "Budi", "email": "sari@toko.test" }))
        .await
        .assert_status(303)
        .assert_session_has("error", "Email sudah dipakai.");

    Ok(())
}

#[laravel::test]
async fn the_plan_limit_counts_admins_and_cashiers_and_names_the_plan(app: Application) -> laravel::Result<()> {
    let shop = shop(Some(2)).await?;
    let first = cashier_of(&shop.tenant, "a@toko.test").await?;
    let body = json!({ "name": "Baru", "email": "baru@toko.test", "password": "rahasia-123" });

    // The admin and one cashier fill the plan of two.
    app.post("/admin/cashiers")
        .acting_as(&shop.admin)
        .header("x-inertia", "true")
        .json(body.clone())
        .await
        .assert_status(303)
        .assert_session_has(
            "error",
            "Batas user paket Starter sudah tercapai (2). Nonaktifkan yang tidak dipakai, atau perpanjang atau pilih paket.",
        );

    app.delete(format!("/admin/cashiers/{}/activation", first.id))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();
    app.post("/admin/cashiers")
        .acting_as(&shop.admin)
        .json(body)
        .await
        .assert_redirect();

    // Room is gone again, so the first cashier cannot come back.
    app.post(format!("/admin/cashiers/{}/activation", first.id))
        .acting_as(&shop.admin)
        .header("x-inertia", "true")
        .await
        .assert_status(303)
        .assert_session_present("error");
    assert!(User::find(first.id).await?.unwrap().deactivated_at.is_some());

    Ok(())
}

#[laravel::test]
async fn only_active_outlets_of_the_tenant_can_be_assigned(app: Application) -> laravel::Result<()> {
    let shop = shop(None).await?;
    let other = self::shop(None).await?;
    let theirs = outlet_of(&other.tenant, "LAIN").await?;
    let closed = Outlet::factory()
        .for_(Outlet::tenant, &shop.tenant)
        .inactive()
        .create()
        .code("TUTUP")
        .await?;

    for outlet_id in [theirs.id, closed.id, 99_999] {
        app.post("/admin/cashiers")
            .acting_as(&shop.admin)
            .header("x-inertia", "true")
            .json(json!({ "name": "Sari", "email": "sari@toko.test", "password": "rahasia-123", "outlet_ids": [outlet_id] }))
            .await
            .assert_status(303)
            .assert_session_has("error", "Outlet yang dipilih tidak ditemukan atau sudah tidak aktif.");
    }

    let made = User::query().filter(User::email.eq("sari@toko.test")).exists().await?;
    assert!(
        !made,
        "the whole request rolled back, so no cashier without outlets is left behind"
    );

    Ok(())
}

#[laravel::test]
async fn editing_syncs_the_outlets_audits_the_change_and_keeps_paused_assignments(
    app: Application,
) -> laravel::Result<()> {
    let shop = shop(None).await?;
    let a = outlet_of(&shop.tenant, "A").await?;
    let b = outlet_of(&shop.tenant, "B").await?;
    let paused = Outlet::factory()
        .for_(Outlet::tenant, &shop.tenant)
        .inactive()
        .create()
        .code("JEDA")
        .await?;
    let cashier = cashier_of(&shop.tenant, "sari@toko.test").await?;
    assign(&shop.tenant, &cashier, &a).await?;
    assign(&shop.tenant, &cashier, &paused).await?;

    app.put(format!("/admin/cashiers/{}", cashier.id))
        .acting_as(&shop.admin)
        .json(json!({ "name": "Sari Baru", "email": "sari@toko.test", "outlet_ids": [b.id] }))
        .await
        .assert_redirect();

    assert_eq!(
        assigned_codes(&shop.tenant, &cashier).await?,
        vec!["B".to_string(), "JEDA".to_string()],
        "A was taken back, B was added, and the assignment to the paused outlet stayed"
    );
    assert_eq!(User::find(cashier.id).await?.unwrap().name, "Sari Baru");

    let entries = user_entries(&shop.tenant).await?;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].action, "user.outlets_assigned");
    assert_eq!(entries[0].details["added"], json!(["B"]));
    assert_eq!(entries[0].details["removed"], json!(["A"]));

    // Saving the same outlets again changes nothing and writes no entry.
    app.put(format!("/admin/cashiers/{}", cashier.id))
        .acting_as(&shop.admin)
        .json(json!({ "name": "Sari Baru", "email": "sari@toko.test", "outlet_ids": [b.id] }))
        .await
        .assert_redirect();
    assert_eq!(user_entries(&shop.tenant).await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn a_deactivated_cashier_cannot_sign_in_and_an_open_session_ends(app: Application) -> laravel::Result<()> {
    let shop = shop(None).await?;
    let cashier = cashier_of(&shop.tenant, "sari@toko.test").await?;

    let session = sign_in(&app, "sari@toko.test", "password").await;
    app.get("/kasir").with_cookies_from(&session).await.assert_ok();

    app.delete(format!("/admin/cashiers/{}/activation", cashier.id))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();

    // The session that was already open is sent out on its next request.
    app.get("/kasir")
        .with_cookies_from(&session)
        .await
        .assert_redirect_to("/login")
        .assert_session_has("error", "Akun ini dinonaktifkan. Hubungi admin usaha Anda.");

    // A new sign-in is refused, and the right password is what earns the explanation.
    sign_in(&app, "sari@toko.test", "password")
        .await
        .assert_invalid(&["email"])
        .assert_guest();
    sign_in(&app, "sari@toko.test", "salah")
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    app.post(format!("/admin/cashiers/{}/activation", cashier.id))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();
    sign_in(&app, "sari@toko.test", "password")
        .await
        .assert_authenticated_as(&cashier);

    let actions: Vec<String> = user_entries(&shop.tenant)
        .await?
        .into_iter()
        .map(|entry| entry.action)
        .collect();
    assert_eq!(actions, vec!["user.deactivated", "user.activated"]);

    // Doing what is already done writes nothing more.
    app.post(format!("/admin/cashiers/{}/activation", cashier.id))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();
    assert_eq!(user_entries(&shop.tenant).await?.len(), 2);

    Ok(())
}

#[laravel::test]
async fn a_new_password_ends_the_open_sessions_of_that_cashier(app: Application) -> laravel::Result<()> {
    let shop = shop(None).await?;
    let cashier = cashier_of(&shop.tenant, "sari@toko.test").await?;

    let session = sign_in(&app, "sari@toko.test", "password").await;
    app.get("/kasir").with_cookies_from(&session).await.assert_ok();

    app.put(format!("/admin/cashiers/{}/password", cashier.id))
        .acting_as(&shop.admin)
        .json(json!({ "password": "pendek" }))
        .await
        .assert_status(422)
        .assert_json_path("errors.password.0", "Kata sandi baru minimal 8 karakter.");
    app.put(format!("/admin/cashiers/{}/password", cashier.id))
        .acting_as(&shop.admin)
        .json(json!({ "password": "sandi-baru-99" }))
        .await
        .assert_redirect();

    app.get("/kasir")
        .with_cookies_from(&session)
        .await
        .assert_redirect_to("/login");
    sign_in(&app, "sari@toko.test", "password").await.assert_guest();
    sign_in(&app, "sari@toko.test", "sandi-baru-99")
        .await
        .assert_authenticated_as(&cashier);

    let entries = user_entries(&shop.tenant).await?;
    assert_eq!(entries.last().unwrap().action, "user.password_reset");
    assert!(!entries.last().unwrap().details.to_string().contains("sandi-baru"));

    Ok(())
}

#[laravel::test]
async fn an_admin_reaches_cashiers_of_their_own_tenant_only(app: Application) -> laravel::Result<()> {
    let shop = shop(None).await?;
    let other = self::shop(None).await?;
    let theirs = cashier_of(&other.tenant, "lain@toko.test").await?;
    let super_admin = User::factory().create().await?;

    // Another tenant's cashier, another admin and the super admin all look like "not found".
    for target in [theirs.id, other.admin.id, super_admin.id, shop.admin.id] {
        app.get(format!("/admin/cashiers/{target}/edit"))
            .acting_as(&shop.admin)
            .await
            .assert_not_found();
        app.put(format!("/admin/cashiers/{target}"))
            .acting_as(&shop.admin)
            .json(json!({ "name": "Dibajak", "email": "dibajak@x.test" }))
            .await
            .assert_not_found();
        app.delete(format!("/admin/cashiers/{target}/activation"))
            .acting_as(&shop.admin)
            .await
            .assert_not_found();
        app.get(format!("/admin/cashiers/{target}/password"))
            .acting_as(&shop.admin)
            .await
            .assert_not_found();
        app.put(format!("/admin/cashiers/{target}/password"))
            .acting_as(&shop.admin)
            .json(json!({ "password": "sandi-baru-99" }))
            .await
            .assert_not_found();
    }

    let still = User::find(theirs.id).await?.unwrap();
    assert_eq!(still.name, theirs.name);
    assert!(still.deactivated_at.is_none());
    assert!(
        User::find(shop.admin.id).await?.unwrap().deactivated_at.is_none(),
        "an admin cannot switch themselves off"
    );

    Ok(())
}

#[laravel::test]
async fn only_the_tenant_admin_manages_cashiers(app: Application) -> laravel::Result<()> {
    let shop = shop(None).await?;
    let cashier = cashier_of(&shop.tenant, "sari@toko.test").await?;
    let super_admin = User::factory().create().await?;

    app.get("/admin/cashiers").await.assert_redirect_to("/login");
    for user in [&cashier, &super_admin] {
        app.get("/admin/cashiers").acting_as(user).await.assert_forbidden();
        app.post("/admin/cashiers")
            .acting_as(user)
            .json(json!({ "name": "X", "email": "x@x.test", "password": "rahasia-123" }))
            .await
            .assert_forbidden();
        app.delete(format!("/admin/cashiers/{}/activation", cashier.id))
            .acting_as(user)
            .await
            .assert_forbidden();
    }

    Ok(())
}

#[laravel::test]
async fn a_tenant_whose_subscription_has_lapsed_cannot_manage_cashiers(app: Application) -> laravel::Result<()> {
    let tenant = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &tenant)
        .ended_days_ago(30)
        .create()
        .await?;
    let admin = User::factory().tenant_admin(&tenant).create().await?;

    app.get("/admin/cashiers").acting_as(&admin).await.assert_status(402);

    Ok(())
}

#[laravel::test]
async fn the_cashier_panel_lists_only_the_assigned_active_outlets(app: Application) -> laravel::Result<()> {
    let shop = shop(None).await?;
    let a = outlet_of(&shop.tenant, "A").await?;
    outlet_of(&shop.tenant, "B").await?;
    let closed = Outlet::factory()
        .for_(Outlet::tenant, &shop.tenant)
        .inactive()
        .create()
        .code("TUTUP")
        .await?;
    let sari = cashier_of(&shop.tenant, "sari@toko.test").await?;
    let budi = cashier_of(&shop.tenant, "budi@toko.test").await?;
    let nobody = cashier_of(&shop.tenant, "kosong@toko.test").await?;
    assign(&shop.tenant, &sari, &a).await?;
    assign(&shop.tenant, &sari, &closed).await?;
    assign(&shop.tenant, &budi, &closed).await?;

    app.get("/kasir")
        .acting_as(&sari)
        .await
        .assert_inertia()
        .component("cashier/Home")
        .has_count("outlets", 1)
        .equals("outlets.0.code", "A")
        .equals("assigned", 2);
    // Every assigned outlet is switched off: something is assigned, nothing can be used.
    app.get("/kasir")
        .acting_as(&budi)
        .await
        .assert_inertia()
        .has_count("outlets", 0)
        .equals("assigned", 1);
    app.get("/kasir")
        .acting_as(&nobody)
        .await
        .assert_inertia()
        .has_count("outlets", 0)
        .equals("assigned", 0);
    // An admin may sell at any active outlet.
    app.get("/kasir")
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .has_count("outlets", 2);

    // Switching the outlet on again brings the assignment back with no work.
    app.post(format!("/admin/outlets/{}/activation", closed.id))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();
    app.get("/kasir")
        .acting_as(&budi)
        .await
        .assert_inertia()
        .has_count("outlets", 1);

    Ok(())
}

// What the database itself guarantees.

#[laravel::test]
async fn existing_users_stay_valid_and_the_tenant_role_sees_assignments_only_within_a_scope(
    _app: Application,
) -> laravel::Result<()> {
    let one = shop(None).await?;
    let two = shop(None).await?;
    let user_one = cashier_of(&one.tenant, "satu@toko.test").await?;
    let user_two = cashier_of(&two.tenant, "dua@toko.test").await?;
    let outlet_one = outlet_of(&one.tenant, "A1").await?;
    let outlet_two = outlet_of(&two.tenant, "B1").await?;
    assign(&one.tenant, &user_one, &outlet_one).await?;
    assign(&two.tenant, &user_two, &outlet_two).await?;

    assert!(user_one.deactivated_at.is_none());

    let without_scope = db::transaction(async |_| {
        db::query!("SET LOCAL ROLE empatra_app").statement().await?;

        Ok(db::query!("SELECT COUNT(*) FROM user_outlets")
            .scalar::<i64>()
            .await?
            .unwrap_or(0))
    })
    .await?;
    assert_eq!(without_scope, 0);

    let count =
        |tenant: Tenant| async move { within_tenant_of(&tenant, async || UserOutlet::query().count().await).await };
    assert_eq!(count(one.tenant.clone()).await?, 1);
    assert_eq!(count(two.tenant.clone()).await?, 1);

    // The tenant role has no rights on `users`, which is why `users` is written outside `within_tenant`.
    let read = db::transaction(async |_| {
        db::query!("SET LOCAL ROLE empatra_app").statement().await?;
        db::query!("SELECT COUNT(*) FROM users").scalar::<i64>().await?;

        Ok(())
    })
    .await;
    assert!(read.is_err());

    Ok(())
}

#[laravel::test]
async fn the_database_refuses_an_assignment_that_crosses_tenants(_app: Application) -> laravel::Result<()> {
    let one = shop(None).await?;
    let two = shop(None).await?;
    let user_one = cashier_of(&one.tenant, "satu@toko.test").await?;
    let outlet_one = outlet_of(&one.tenant, "A1").await?;
    let outlet_two = outlet_of(&two.tenant, "B1").await?;

    // Row-level security is skipped by the foreign-key check, so these are the composite keys at work: the
    // superuser of the test writes the row directly, and the keys alone must stop it.
    let (tenant_one, tenant_two) = (one.tenant.id as i64, two.tenant.id as i64);
    let (user_id, outlet_a, outlet_b) = (user_one.id as i64, outlet_one.id as i64, outlet_two.id as i64);

    let wrong_outlet = db::transaction(async |_| {
        db::query!(
            "INSERT INTO user_outlets (tenant_id, user_id, outlet_id) VALUES ({tenant_one}, {user_id}, {outlet_b})"
        )
        .insert()
        .await?;

        Ok(())
    })
    .await;
    assert!(wrong_outlet.is_err(), "an outlet of another tenant");

    let wrong_user = db::transaction(async |_| {
        db::query!(
            "INSERT INTO user_outlets (tenant_id, user_id, outlet_id) VALUES ({tenant_two}, {user_id}, {outlet_b})"
        )
        .insert()
        .await?;

        Ok(())
    })
    .await;
    assert!(wrong_user.is_err(), "a user of another tenant");

    let twice = db::transaction(async |_| {
        for _ in 0..2 {
            db::query!(
                "INSERT INTO user_outlets (tenant_id, user_id, outlet_id) VALUES ({tenant_one}, {user_id}, {outlet_a})"
            )
            .insert()
            .await?;
        }

        Ok(())
    })
    .await;
    assert!(twice.is_err(), "the same pair twice");

    Ok(())
}
