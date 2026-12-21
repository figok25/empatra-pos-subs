use app::actions::{ExpenseInput, create_expense};
use app::models::{AuditLog, Expense, ExpenseCategory, Outlet, Subscription, Tenant, User, within_tenant};
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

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

async fn category_of(tenant: &Tenant, name: &str) -> laravel::Result<ExpenseCategory> {
    ExpenseCategory::factory()
        .for_(ExpenseCategory::tenant, tenant)
        .create()
        .name(name)
        .await
}

async fn outlet_of(tenant: &Tenant, code: &str) -> laravel::Result<Outlet> {
    Outlet::factory().for_(Outlet::tenant, tenant).create().code(code).await
}

async fn within_tenant_of<T>(tenant: &Tenant, work: impl AsyncFnOnce() -> laravel::Result<T>) -> laravel::Result<T> {
    laravel::context::add("tenant_id", tenant.id);

    within_tenant(work).await
}

async fn expense_count(tenant: &Tenant) -> laravel::Result<u64> {
    within_tenant_of(tenant, async || Expense::query().count().await).await
}

fn year_in_jakarta() -> i16 {
    laravel::now().in_tz("Asia/Jakarta").unwrap().year()
}

fn body(category: &ExpenseCategory) -> serde_json::Value {
    json!({
        "category_id": category.id,
        "description": "Listrik bulan ini",
        "amount": "150000",
        "spent_on": "2026-12-20",
        "payment_method": "transfer",
    })
}

/// Saves an expense the way the handler does: the tenant is in the request's context.
async fn spend(
    shop: &Shop,
    category: &ExpenseCategory,
    outlet: Option<&Outlet>,
    date: &str,
) -> laravel::Result<Expense> {
    laravel::context::add("tenant_id", shop.tenant.id);

    create_expense(
        &shop.admin,
        ExpenseInput {
            outlet_id: outlet.map(|outlet| outlet.id),
            category_id: category.id,
            description: "Biaya".to_string(),
            amount: "1000".parse().unwrap(),
            spent_on: date.parse().unwrap(),
            payment_method: "cash".to_string(),
        },
    )
    .await
}

#[laravel::test]
async fn the_form_saves_an_expense_audits_it_and_shows_it(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let category = category_of(&shop.tenant, "Listrik").await?;
    let outlet = outlet_of(&shop.tenant, "PUSAT").await?;

    let mut with_outlet = body(&category);
    with_outlet["outlet_id"] = json!(outlet.id);
    with_outlet["description"] = json!("  Listrik toko  ");
    with_outlet["amount"] = json!(150000.5);
    with_outlet["tenant_id"] = json!(999);
    app.post("/admin/expenses")
        .acting_as(&shop.admin)
        .json(with_outlet)
        .await
        .assert_redirect();
    // No outlet at all: a cost of the whole business.
    app.post("/admin/expenses")
        .acting_as(&shop.admin)
        .json(body(&category))
        .await
        .assert_redirect();

    let (saved, entries) = within_tenant_of(&shop.tenant, async || {
        Ok((
            Expense::query().order_by(Expense::id.asc()).get().await?,
            AuditLog::query()
                .filter(AuditLog::subject_type.eq("expense"))
                .order_by(AuditLog::id.asc())
                .get()
                .await?,
        ))
    })
    .await?;
    let year = year_in_jakarta();
    assert_eq!(saved.len(), 2);
    assert_eq!(saved[0].tenant_id, shop.tenant.id);
    assert_eq!(saved[0].number, format!("EXP-{year}-000001"));
    assert_eq!(saved[1].number, format!("EXP-{year}-000002"));
    assert_eq!(saved[0].description, "Listrik toko");
    assert_eq!(saved[0].amount.to_string(), "150000.50");
    assert_eq!(saved[0].outlet_id, Some(outlet.id));
    assert_eq!(saved[1].outlet_id, None);
    assert_eq!(saved[0].status, "final");
    assert_eq!(saved[0].created_by_id, Some(shop.admin.id));
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].action, "expense.created");
    assert_eq!(entries[0].actor_id, Some(shop.admin.id));

    app.get(format!("/admin/expenses/{}", saved[1].id))
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .component("admin/expenses/Show")
        .equals("expense.number", saved[1].number.as_str())
        .equals("category", "Listrik")
        .equals("outlet", serde_json::Value::Null);
    app.get("/admin/expenses")
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .component("admin/expenses/Index")
        .equals("expenses.total", 2);

    Ok(())
}

#[laravel::test]
async fn the_form_refuses_what_makes_no_sense(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let other = self::shop().await?;
    let category = category_of(&shop.tenant, "Listrik").await?;
    let closed = ExpenseCategory::factory()
        .for_(ExpenseCategory::tenant, &shop.tenant)
        .inactive()
        .create()
        .await?;
    let foreign_category = category_of(&other.tenant, "Sewa").await?;
    let foreign_outlet = outlet_of(&other.tenant, "LAIN").await?;
    let closed_outlet = Outlet::factory()
        .for_(Outlet::tenant, &shop.tenant)
        .inactive()
        .create()
        .await?;
    let post = |changes: serde_json::Value| {
        let mut data = body(&category);
        for (key, value) in changes.as_object().unwrap() {
            data[key] = value.clone();
        }

        app.post("/admin/expenses").acting_as(&shop.admin).json(data)
    };

    // Amount: zero, negative, three decimals, missing. Date: tomorrow's calendar or later, missing, not a date.
    // Method: unknown. Description: empty.
    for changes in [
        json!({ "amount": "0" }),
        json!({ "amount": "-5" }),
        json!({ "amount": "10.001" }),
        json!({ "amount": null }),
        json!({ "spent_on": "2999-01-01" }),
        json!({ "spent_on": null }),
        json!({ "spent_on": "kemarin" }),
        json!({ "payment_method": "kartu" }),
        json!({ "description": "   " }),
        json!({ "description": null }),
        json!({ "category_id": closed.id }),
        json!({ "category_id": foreign_category.id }),
        json!({ "outlet_id": foreign_outlet.id }),
        json!({ "outlet_id": closed_outlet.id }),
    ] {
        post(changes.clone()).await.assert_status(422);
    }
    assert_eq!(expense_count(&shop.tenant).await?, 0);
    assert_eq!(expense_count(&other.tenant).await?, 0);

    // Control: the same form with nothing wrong goes through, and a past date is fine.
    post(json!({ "spent_on": "2026-01-05" })).await.assert_redirect();
    assert_eq!(expense_count(&shop.tenant).await?, 1);

    Ok(())
}

#[laravel::test]
async fn today_in_jakarta_is_allowed_and_tomorrow_is_not(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let category = category_of(&shop.tenant, "Listrik").await?;

    // 17:30 UTC on 20 December is already 21 December, half past midnight, in Jakarta.
    app.travel_to("2026-12-20T17:30:00Z".parse::<laravel::time::Timestamp>().unwrap());
    assert!(spend(&shop, &category, None, "2026-12-21").await.is_ok());
    assert!(spend(&shop, &category, None, "2026-12-22").await.is_err());

    Ok(())
}

#[laravel::test]
async fn each_tenant_counts_its_own_numbers_and_a_refused_expense_gives_its_number_back(
    app: Application,
) -> laravel::Result<()> {
    let one = shop().await?;
    let two = shop().await?;
    let category_one = category_of(&one.tenant, "Listrik").await?;
    let category_two = category_of(&two.tenant, "Listrik").await?;

    app.travel_to("2026-12-31T16:59:00Z".parse::<laravel::time::Timestamp>().unwrap());
    let last_of_year = spend(&one, &category_one, None, "2026-12-31").await?;
    let other_tenant = spend(&two, &category_two, None, "2026-12-31").await?;
    // Refused after the category check, so it must not use up a number.
    laravel::context::add("tenant_id", one.tenant.id);
    let refused = create_expense(
        &one.admin,
        ExpenseInput {
            outlet_id: Some(999_999),
            category_id: category_one.id,
            description: "x".to_string(),
            amount: "1".parse().unwrap(),
            spent_on: "2026-12-31".parse().unwrap(),
            payment_method: "cash".to_string(),
        },
    )
    .await;
    assert!(refused.is_err());
    app.travel_to("2026-12-31T17:00:00Z".parse::<laravel::time::Timestamp>().unwrap());
    let first_of_year = spend(&one, &category_one, None, "2027-01-01").await?;

    assert_eq!(last_of_year.number, "EXP-2026-000001");
    assert_eq!(other_tenant.number, "EXP-2026-000001");
    assert_eq!(first_of_year.number, "EXP-2027-000001");

    Ok(())
}

#[laravel::test]
async fn the_database_refuses_what_the_action_would_refuse(_app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let other = self::shop().await?;
    let category = category_of(&shop.tenant, "Listrik").await?;
    let foreign_outlet = outlet_of(&other.tenant, "LAIN").await?;
    let foreign_category = category_of(&other.tenant, "Sewa").await?;
    let (tenant_id, category_id) = (shop.tenant.id as i64, category.id as i64);
    let (foreign_outlet_id, foreign_category_id) = (foreign_outlet.id as i64, foreign_category.id as i64);

    // Control: a plain insert works, so the refusals below are about the one thing each changes.
    let control = within_tenant_of(&shop.tenant, async || {
        db::query!(
            "INSERT INTO expenses (tenant_id, number, category_id, description, amount, spent_on, payment_method) \
             VALUES ({tenant_id}, 'EXP-C', {category_id}, 'x', 10, '2026-12-20', 'cash')"
        )
        .insert()
        .await
    })
    .await;
    assert!(control.is_ok());

    let zero = within_tenant_of(&shop.tenant, async || {
        db::query!(
            "INSERT INTO expenses (tenant_id, number, category_id, description, amount, spent_on, payment_method) \
             VALUES ({tenant_id}, 'EXP-Z', {category_id}, 'x', 0, '2026-12-20', 'cash')"
        )
        .insert()
        .await
    })
    .await;
    let method = within_tenant_of(&shop.tenant, async || {
        db::query!(
            "INSERT INTO expenses (tenant_id, number, category_id, description, amount, spent_on, payment_method) \
             VALUES ({tenant_id}, 'EXP-M', {category_id}, 'x', 10, '2026-12-20', 'kartu')"
        )
        .insert()
        .await
    })
    .await;
    let duplicate = within_tenant_of(&shop.tenant, async || {
        db::query!(
            "INSERT INTO expenses (tenant_id, number, category_id, description, amount, spent_on, payment_method) \
             VALUES ({tenant_id}, 'EXP-C', {category_id}, 'x', 10, '2026-12-20', 'cash')"
        )
        .insert()
        .await
    })
    .await;
    let outlet = within_tenant_of(&shop.tenant, async || {
        db::query!(
            "INSERT INTO expenses (tenant_id, number, outlet_id, category_id, description, amount, spent_on, payment_method) \
             VALUES ({tenant_id}, 'EXP-O', {foreign_outlet_id}, {category_id}, 'x', 10, '2026-12-20', 'cash')"
        )
        .insert()
        .await
    })
    .await;
    let category_of_other = within_tenant_of(&shop.tenant, async || {
        db::query!(
            "INSERT INTO expenses (tenant_id, number, category_id, description, amount, spent_on, payment_method) \
             VALUES ({tenant_id}, 'EXP-K', {foreign_category_id}, 'x', 10, '2026-12-20', 'cash')"
        )
        .insert()
        .await
    })
    .await;
    assert!(zero.is_err() && method.is_err() && duplicate.is_err() && outlet.is_err() && category_of_other.is_err());

    Ok(())
}

#[laravel::test]
async fn the_pages_are_for_the_tenant_admin_alone_and_show_only_own_expenses(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let other = self::shop().await?;
    let category = category_of(&shop.tenant, "Listrik").await?;
    let closed = ExpenseCategory::factory()
        .for_(ExpenseCategory::tenant, &shop.tenant)
        .inactive()
        .create()
        .name("Lama")
        .await?;
    let foreign_category = category_of(&other.tenant, "Sewa").await?;
    spend(&shop, &category, None, "2026-12-20").await?;
    let foreign = spend(&other, &foreign_category, None, "2026-12-20").await?;

    app.get(format!("/admin/expenses/{}", foreign.id))
        .acting_as(&shop.admin)
        .await
        .assert_status(404);
    app.get("/admin/expenses")
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .equals("expenses.total", 1);
    // The form offers only the active categories of this tenant.
    app.get("/admin/expenses/create")
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .component("admin/expenses/Create")
        .equals("categories.0.name", "Listrik")
        .missing("categories.1");
    let _ = closed;

    let cashier = User::factory().cashier(&shop.tenant).create().await?;
    app.get("/admin/expenses").acting_as(&cashier).await.assert_status(403);
    app.get("/admin/expenses/create")
        .acting_as(&cashier)
        .await
        .assert_status(403);
    app.post("/admin/expenses")
        .acting_as(&cashier)
        .json(json!({}))
        .await
        .assert_status(403);
    app.get("/admin/expenses").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn expense_categories_are_unique_by_name_and_code_and_deactivation_is_audited_once(
    app: Application,
) -> laravel::Result<()> {
    let shop = shop().await?;
    let other = self::shop().await?;
    let foreign = category_of(&other.tenant, "Sewa").await?;

    app.post("/admin/expense-categories")
        .acting_as(&shop.admin)
        .json(json!({ "name": "Listrik", "code": "lstrk" }))
        .await
        .assert_redirect();
    // The same name in another case, and the same code, are refused; another tenant may use the same name.
    app.post("/admin/expense-categories")
        .acting_as(&shop.admin)
        .json(json!({ "name": "LISTRIK" }))
        .await
        .assert_status(422);
    app.post("/admin/expense-categories")
        .acting_as(&shop.admin)
        .json(json!({ "name": "Air", "code": "LSTRK" }))
        .await
        .assert_status(422);
    app.post("/admin/expense-categories")
        .acting_as(&other.admin)
        .json(json!({ "name": "Listrik" }))
        .await
        .assert_redirect();

    let saved = within_tenant_of(&shop.tenant, async || ExpenseCategory::query().get().await).await?;
    assert_eq!(saved.len(), 1);
    assert_eq!(saved[0].code.as_deref(), Some("LSTRK"));

    app.delete(format!("/admin/expense-categories/{}/activation", saved[0].id))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();
    app.delete(format!("/admin/expense-categories/{}/activation", saved[0].id))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();
    app.post(format!("/admin/expense-categories/{}/activation", saved[0].id))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();
    let entries = within_tenant_of(&shop.tenant, async || {
        AuditLog::query()
            .filter(AuditLog::subject_type.eq("expense_category"))
            .order_by(AuditLog::id.asc())
            .get()
            .await
    })
    .await?;
    let actions: Vec<&str> = entries.iter().map(|entry| entry.action.as_str()).collect();
    assert_eq!(actions, ["expense_category.deactivated", "expense_category.activated"]);

    // Another tenant's category is a 404 and stays untouched.
    app.get(format!("/admin/expense-categories/{}/edit", foreign.id))
        .acting_as(&shop.admin)
        .await
        .assert_status(404);
    app.delete(format!("/admin/expense-categories/{}/activation", foreign.id))
        .acting_as(&shop.admin)
        .await
        .assert_status(404);
    let untouched = within_tenant_of(&other.tenant, async || {
        ExpenseCategory::find(foreign.id)
            .await?
            .ok_or_else(|| laravel::Error::msg("gone"))
    })
    .await?;
    assert!(untouched.is_active);

    let cashier = User::factory().cashier(&shop.tenant).create().await?;
    app.get("/admin/expense-categories")
        .acting_as(&cashier)
        .await
        .assert_status(403);

    Ok(())
}
