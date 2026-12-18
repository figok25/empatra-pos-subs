use app::models::{AuditLog, Member, Subscription, Supplier, Tenant, User, within_tenant};
use laravel::db;
use laravel::testing::prelude::*;

struct Shop {
    tenant: Tenant,
    admin: User,
}

/// A tenant on a running trial whose plan does (or does not) include the Member feature.
async fn shop(has_members: bool) -> laravel::Result<Shop> {
    let tenant = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &tenant)
        .create()
        .has_members(has_members)
        .await?;

    Ok(Shop {
        admin: User::factory().tenant_admin(&tenant).create().await?,
        tenant,
    })
}

async fn supplier_of(tenant: &Tenant, code: &str, name: &str) -> laravel::Result<Supplier> {
    Supplier::factory()
        .for_(Supplier::tenant, tenant)
        .create()
        .code(code)
        .name(name)
        .await
}

async fn member_of(tenant: &Tenant, code: &str, name: &str) -> laravel::Result<Member> {
    Member::factory()
        .for_(Member::tenant, tenant)
        .create()
        .code(code)
        .name(name)
        .await
}

fn member_fields(name: &str) -> Vec<(&'static str, String)> {
    vec![
        ("name", name.to_string()),
        ("phone", "0812 3456 7890".to_string()),
        ("joined_on", "2026-12-01".to_string()),
    ]
}

/// Runs `work` as `tenant`, the way a request of that tenant's user would.
async fn within_tenant_of<T>(tenant: &Tenant, work: impl AsyncFnOnce() -> laravel::Result<T>) -> laravel::Result<T> {
    laravel::context::add("tenant_id", tenant.id);

    within_tenant(work).await
}

async fn codes_of_suppliers(tenant: &Tenant) -> laravel::Result<Vec<String>> {
    let all = within_tenant_of(tenant, async || {
        Supplier::query().order_by(Supplier::id.asc()).get().await
    })
    .await?;

    Ok(all.into_iter().map(|supplier| supplier.code).collect())
}

async fn codes_of_members(tenant: &Tenant) -> laravel::Result<Vec<String>> {
    let all = within_tenant_of(tenant, async || Member::query().order_by(Member::id.asc()).get().await).await?;

    Ok(all.into_iter().map(|member| member.code).collect())
}

// Suppliers

#[laravel::test]
async fn an_admin_sees_only_their_own_suppliers_and_can_search_and_filter(app: Application) -> laravel::Result<()> {
    let shop = shop(true).await?;
    let other = self::shop(true).await?;
    Supplier::factory()
        .for_(Supplier::tenant, &shop.tenant)
        .create()
        .code("SUP-000001")
        .name("Toko Jaya")
        .contact_person("Pak Budi")
        .phone("0341555111")
        .await?;
    Supplier::factory()
        .for_(Supplier::tenant, &shop.tenant)
        .inactive()
        .create()
        .code("SUP-000002")
        .name("Grosir Lama")
        .await?;
    supplier_of(&other.tenant, "SUP-000001", "Milik Lain").await?;

    app.get("/admin/suppliers")
        .acting_as(&shop.admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/suppliers/Index")
        .equals("suppliers.total", 2);
    for query in ["jaya", "budi", "555111"] {
        app.get(format!("/admin/suppliers?q={query}"))
            .acting_as(&shop.admin)
            .await
            .assert_inertia()
            .equals("suppliers.total", 1)
            .equals("suppliers.data.0.code", "SUP-000001");
    }
    app.get("/admin/suppliers?status=nonaktif")
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .equals("suppliers.data.0.name", "Grosir Lama");

    Ok(())
}

#[laravel::test]
async fn codes_are_handed_out_in_order_and_each_tenant_and_kind_counts_alone(app: Application) -> laravel::Result<()> {
    let shop = shop(true).await?;
    let other = self::shop(true).await?;

    for name in ["Satu", "Dua"] {
        app.post("/admin/suppliers")
            .acting_as(&shop.admin)
            .form([("name", name)])
            .await
            .assert_redirect();
    }
    app.post("/admin/members")
        .acting_as(&shop.admin)
        .form(member_fields("Sari"))
        .await
        .assert_redirect();
    app.post("/admin/suppliers")
        .acting_as(&other.admin)
        .form([("name", "Lain")])
        .await
        .assert_redirect();

    assert_eq!(codes_of_suppliers(&shop.tenant).await?, ["SUP-000001", "SUP-000002"]);
    assert_eq!(codes_of_members(&shop.tenant).await?, ["MBR-000001"]);
    assert_eq!(codes_of_suppliers(&other.tenant).await?, ["SUP-000001"]);

    Ok(())
}

#[laravel::test]
async fn a_code_typed_by_hand_is_kept_and_the_counter_skips_it(app: Application) -> laravel::Result<()> {
    let shop = shop(true).await?;

    app.post("/admin/suppliers")
        .acting_as(&shop.admin)
        .form([("name", "Manual"), ("code", "sup-000002")])
        .await
        .assert_redirect();
    for name in ["Satu", "Dua"] {
        app.post("/admin/suppliers")
            .acting_as(&shop.admin)
            .form([("name", name)])
            .await
            .assert_redirect();
    }

    // The first automatic code is 1, the next would be 2 (taken by hand), so it moves on to 3.
    assert_eq!(
        codes_of_suppliers(&shop.tenant).await?,
        ["SUP-000002", "SUP-000001", "SUP-000003"]
    );

    Ok(())
}

#[laravel::test]
async fn a_supplier_code_is_unique_within_a_tenant_and_a_blank_code_on_edit_keeps_the_old_one(
    app: Application,
) -> laravel::Result<()> {
    let shop = shop(true).await?;
    let other = self::shop(true).await?;
    let first = supplier_of(&shop.tenant, "SUP-000001", "Satu").await?;
    supplier_of(&shop.tenant, "SUP-000002", "Dua").await?;

    app.post("/admin/suppliers")
        .acting_as(&shop.admin)
        .header("x-inertia", "true")
        .form([("name", "Kembar"), ("code", "sup-000001")])
        .await
        .assert_status(303)
        .assert_session_has("error", "Kode supplier sudah dipakai supplier lain.");
    app.put(format!("/admin/suppliers/{}", first.id))
        .acting_as(&shop.admin)
        .header("x-inertia", "true")
        .form([("name", "Satu"), ("code", "SUP-000002")])
        .await
        .assert_status(303)
        .assert_session_has("error", "Kode supplier sudah dipakai supplier lain.");
    app.post("/admin/suppliers")
        .acting_as(&other.admin)
        .form([("name", "Tenant Lain"), ("code", "SUP-000001")])
        .await
        .assert_redirect();

    app.put(format!("/admin/suppliers/{}", first.id))
        .acting_as(&shop.admin)
        .form([("name", "Satu Baru")])
        .await
        .assert_redirect();
    let kept = within_tenant_of(&shop.tenant, async || Supplier::find(first.id).await)
        .await?
        .unwrap();
    assert_eq!((kept.code.as_str(), kept.name.as_str()), ("SUP-000001", "Satu Baru"));

    Ok(())
}

#[laravel::test]
async fn supplier_form_errors_use_the_labels_of_the_form(app: Application) -> laravel::Result<()> {
    let shop = shop(true).await?;

    app.post("/admin/suppliers")
        .acting_as(&shop.admin)
        .json(serde_json::json!({ "name": "", "email": "bukan-email", "phone": "abc", "code": "kode salah!" }))
        .await
        .assert_status(422)
        .assert_json_path("errors.name.0", "Nama supplier wajib diisi.")
        .assert_json_path("errors.email.0", "Format email tidak valid.")
        .assert_json_path("errors.phone.0", "Format telepon tidak valid.")
        .assert_json_path(
            "errors.code.0",
            "Kode supplier hanya boleh berisi huruf, angka, tanda hubung, dan garis bawah.",
        );

    Ok(())
}

#[laravel::test]
async fn another_tenants_supplier_is_a_404_and_deactivating_is_audited_once(app: Application) -> laravel::Result<()> {
    let shop = shop(true).await?;
    let other = self::shop(true).await?;
    let theirs = supplier_of(&other.tenant, "SUP-000001", "Milik Lain").await?;
    let mine = supplier_of(&shop.tenant, "SUP-000001", "Punya Saya").await?;

    app.get(format!("/admin/suppliers/{}/edit", theirs.id))
        .acting_as(&shop.admin)
        .await
        .assert_not_found();
    app.put(format!("/admin/suppliers/{}", theirs.id))
        .acting_as(&shop.admin)
        .form([("name", "Dibajak")])
        .await
        .assert_not_found();
    app.delete(format!("/admin/suppliers/{}/activation", theirs.id))
        .acting_as(&shop.admin)
        .await
        .assert_not_found();

    for _ in 0..2 {
        app.delete(format!("/admin/suppliers/{}/activation", mine.id))
            .acting_as(&shop.admin)
            .await
            .assert_redirect();
    }
    app.post(format!("/admin/suppliers/{}/activation", mine.id))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();
    let entries = within_tenant_of(&shop.tenant, async || {
        AuditLog::query()
            .filter(AuditLog::subject_type.eq("supplier"))
            .order_by(AuditLog::id.asc())
            .get()
            .await
    })
    .await?;
    let actions: Vec<&str> = entries.iter().map(|entry| entry.action.as_str()).collect();
    assert_eq!(actions, ["supplier.deactivated", "supplier.activated"]);

    let still = within_tenant_of(&other.tenant, async || Supplier::find(theirs.id).await)
        .await?
        .unwrap();
    assert_eq!(still.name, "Milik Lain");
    assert!(still.is_active);

    Ok(())
}

// Members

#[laravel::test]
async fn an_admin_adds_a_member_and_sees_only_their_own(app: Application) -> laravel::Result<()> {
    let shop = shop(true).await?;
    let other = self::shop(true).await?;
    member_of(&other.tenant, "MBR-000001", "Milik Lain").await?;

    app.post("/admin/members")
        .acting_as(&shop.admin)
        .form({
            let mut fields = member_fields("Sari Dewi");
            fields.push(("email", "sari@contoh.id".to_string()));
            fields.push(("tenant_id", "999".to_string()));
            fields
        })
        .await
        .assert_redirect();

    let members = within_tenant_of(&shop.tenant, async || Member::query().get().await).await?;
    assert_eq!(members.len(), 1);
    assert_eq!(members[0].code, "MBR-000001");
    assert_eq!(members[0].tenant_id, shop.tenant.id);
    assert_eq!(members[0].joined_on.to_string(), "2026-12-01");
    assert_eq!(members[0].email.as_deref(), Some("sari@contoh.id"));

    app.get("/admin/members?q=0812")
        .acting_as(&shop.admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/members/Index")
        .equals("members.total", 1)
        .equals("members.data.0.name", "Sari Dewi");

    Ok(())
}

#[laravel::test]
async fn member_form_errors_use_the_labels_of_the_form(app: Application) -> laravel::Result<()> {
    let shop = shop(true).await?;

    app.post("/admin/members")
        .acting_as(&shop.admin)
        .json(serde_json::json!({ "name": "", "phone": "", "joined_on": "" }))
        .await
        .assert_status(422)
        .assert_json_path("errors.name.0", "Nama member wajib diisi.")
        .assert_json_path("errors.phone.0", "Telepon wajib diisi.")
        .assert_json_path("errors.joined_on.0", "Tanggal bergabung wajib diisi.");

    app.post("/admin/members")
        .acting_as(&shop.admin)
        .json(serde_json::json!({ "name": "A", "phone": "081", "joined_on": "kemarin" }))
        .await
        .assert_status(422)
        .assert_json_path("errors.joined_on.0", "Format tanggal bergabung tidak valid.");

    Ok(())
}

#[laravel::test]
async fn two_members_may_share_a_phone_but_not_a_code(app: Application) -> laravel::Result<()> {
    let shop = shop(true).await?;

    for name in ["Ibu", "Anak"] {
        app.post("/admin/members")
            .acting_as(&shop.admin)
            .form(member_fields(name))
            .await
            .assert_redirect();
    }
    assert_eq!(codes_of_members(&shop.tenant).await?, ["MBR-000001", "MBR-000002"]);

    app.post("/admin/members")
        .acting_as(&shop.admin)
        .header("x-inertia", "true")
        .form({
            let mut fields = member_fields("Kembar");
            fields.push(("code", "mbr-000001".to_string()));
            fields
        })
        .await
        .assert_status(303)
        .assert_session_has("error", "Kode member sudah dipakai member lain.");

    Ok(())
}

#[laravel::test]
async fn another_tenants_member_is_a_404_and_deactivating_is_audited_once(app: Application) -> laravel::Result<()> {
    let shop = shop(true).await?;
    let other = self::shop(true).await?;
    let theirs = member_of(&other.tenant, "MBR-000001", "Milik Lain").await?;
    let mine = member_of(&shop.tenant, "MBR-000001", "Punya Saya").await?;

    app.get(format!("/admin/members/{}/edit", theirs.id))
        .acting_as(&shop.admin)
        .await
        .assert_not_found();
    app.put(format!("/admin/members/{}", theirs.id))
        .acting_as(&shop.admin)
        .form(member_fields("Dibajak"))
        .await
        .assert_not_found();
    app.delete(format!("/admin/members/{}/activation", theirs.id))
        .acting_as(&shop.admin)
        .await
        .assert_not_found();

    for _ in 0..2 {
        app.delete(format!("/admin/members/{}/activation", mine.id))
            .acting_as(&shop.admin)
            .await
            .assert_redirect();
    }
    let entries = within_tenant_of(&shop.tenant, async || {
        AuditLog::query()
            .filter(AuditLog::subject_type.eq("member"))
            .get()
            .await
    })
    .await?;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].action, "member.deactivated");

    let still = within_tenant_of(&other.tenant, async || Member::find(theirs.id).await)
        .await?
        .unwrap();
    assert_eq!(still.name, "Milik Lain");

    Ok(())
}

// The Member feature follows the plan.

#[laravel::test]
async fn a_plan_without_members_closes_the_member_pages_but_keeps_the_data_and_the_suppliers(
    app: Application,
) -> laravel::Result<()> {
    let shop = shop(false).await?;
    let member = member_of(&shop.tenant, "MBR-000001", "Sari").await?;

    for path in [
        "/admin/members",
        "/admin/members/create",
        &format!("/admin/members/{}/edit", member.id),
    ] {
        app.get(path).acting_as(&shop.admin).await.assert_status(403);
    }
    app.post("/admin/members")
        .acting_as(&shop.admin)
        .form(member_fields("Baru"))
        .await
        .assert_status(403);
    app.delete(format!("/admin/members/{}/activation", member.id))
        .acting_as(&shop.admin)
        .await
        .assert_status(403);
    // A plain GET: with the header `x-inertia` a GET is answered 409 whenever the assets were built (the version
    // check), which made this test pass on a machine without a build and fail on one with it.
    app.get("/admin/members")
        .acting_as(&shop.admin)
        .await
        .assert_status(403)
        .assert_inertia()
        .equals(
            "error.message",
            "Fitur Member tidak tersedia di paket Anda. Perpanjang atau pilih paket yang menyertakannya.",
        );

    // The menu leaves Member out, the suppliers stay, and the member is still there.
    app.get("/admin/suppliers")
        .acting_as(&shop.admin)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("features.members", false);
    // The error page needs the role to decide who gets the link to the billing page.
    app.get("/admin/suppliers")
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .equals("role", "tenant_admin");
    assert_eq!(codes_of_members(&shop.tenant).await?, ["MBR-000001"]);

    Ok(())
}

#[laravel::test]
async fn a_plan_with_members_opens_the_member_pages_and_tells_the_menu(app: Application) -> laravel::Result<()> {
    let shop = shop(true).await?;

    app.get("/admin/members")
        .acting_as(&shop.admin)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("features.members", true);

    Ok(())
}

// Who may open the pages, and what the database guarantees.

#[laravel::test]
async fn only_the_tenant_admin_with_a_live_subscription_manages_suppliers_and_members(
    app: Application,
) -> laravel::Result<()> {
    let shop = shop(true).await?;
    let cashier = User::factory().cashier(&shop.tenant).create().await?;
    for path in ["/admin/suppliers", "/admin/members"] {
        app.get(path).acting_as(&cashier).await.assert_forbidden();
    }

    let lapsed = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &lapsed)
        .ended_days_ago(30)
        .create()
        .await?;
    let admin = User::factory().tenant_admin(&lapsed).create().await?;
    for path in ["/admin/suppliers", "/admin/members"] {
        app.get(path).acting_as(&admin).await.assert_status(402);
    }

    Ok(())
}

#[laravel::test]
async fn the_tenant_role_sees_only_its_own_rows_and_cannot_write_for_others(_app: Application) -> laravel::Result<()> {
    let one = Tenant::factory().create().await?;
    let two = Tenant::factory().create().await?;
    supplier_of(&one, "SUP-000001", "A").await?;
    supplier_of(&two, "SUP-000001", "B").await?;
    member_of(&one, "MBR-000001", "A").await?;
    member_of(&two, "MBR-000001", "B").await?;
    let (one_id, two_id) = (one.id as i64, two.id as i64);
    db::query!("INSERT INTO tenant_counters (tenant_id, name, last_value) VALUES ({one_id}, 'member', 5), ({two_id}, 'member', 9)")
        .insert()
        .await?;

    let without_scope = db::transaction(async |_| {
        db::query!("SET LOCAL ROLE empatra_app").statement().await?;
        let suppliers = db::query!("SELECT COUNT(*) FROM suppliers")
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        let members = db::query!("SELECT COUNT(*) FROM members")
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        let counters = db::query!("SELECT COUNT(*) FROM tenant_counters")
            .scalar::<i64>()
            .await?
            .unwrap_or(0);

        Ok((suppliers, members, counters))
    })
    .await?;
    assert_eq!(without_scope, (0, 0, 0), "no scope, no rows");

    assert_eq!(
        within_tenant_of(&one, async || Supplier::query().count().await).await?,
        1
    );
    assert_eq!(within_tenant_of(&one, async || Member::query().count().await).await?, 1);
    let counters = within_tenant_of(&one, async || {
        Ok(db::query!("SELECT COUNT(*) FROM tenant_counters")
            .scalar::<i64>()
            .await?
            .unwrap_or(0))
    })
    .await?;
    assert_eq!(counters, 1);

    let other_id = two.id as i64;
    let supplier = within_tenant_of(&one, async || {
        db::query!("INSERT INTO suppliers (tenant_id, code, name) VALUES ({other_id}, 'X', 'X')")
            .insert()
            .await?;

        Ok(())
    })
    .await;
    let counter = within_tenant_of(&one, async || {
        db::query!("INSERT INTO tenant_counters (tenant_id, name, last_value) VALUES ({other_id}, 'supplier', 1)")
            .insert()
            .await?;

        Ok(())
    })
    .await;
    assert!(supplier.is_err() && counter.is_err());

    Ok(())
}

#[laravel::test]
async fn the_counter_keeps_the_last_number_and_the_database_keeps_codes_unique(
    app: Application,
) -> laravel::Result<()> {
    let shop = shop(true).await?;
    for name in ["Satu", "Dua", "Tiga"] {
        app.post("/admin/suppliers")
            .acting_as(&shop.admin)
            .form([("name", name)])
            .await
            .assert_redirect();
    }
    let tenant_id = shop.tenant.id as i64;
    let last = db::query!("SELECT last_value FROM tenant_counters WHERE tenant_id = {tenant_id} AND name = 'supplier'")
        .scalar::<i64>()
        .await?;
    assert_eq!(last, Some(3));

    let repeated = db::transaction(async |_| {
        db::query!("INSERT INTO suppliers (tenant_id, code, name) VALUES ({tenant_id}, 'SUP-000001', 'Kembar')")
            .insert()
            .await
    })
    .await;
    assert!(repeated.is_err());

    Ok(())
}
