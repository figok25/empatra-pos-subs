use app::actions::{PurchaseInput, PurchaseLine, create_purchase_draft, receive_purchase};
use app::models::{
    AuditLog, Product, Purchase, PurchasePayment, Subscription, Supplier, Tenant, Unit, User, Warehouse, within_tenant,
};
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

struct Shop {
    tenant: Tenant,
    admin: User,
    unit: Unit,
    supplier: Supplier,
    warehouse: Warehouse,
}

async fn shop() -> laravel::Result<Shop> {
    let tenant = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &tenant)
        .create()
        .max_products(None::<i32>)
        .max_outlets(None::<i32>)
        .await?;

    Ok(Shop {
        admin: User::factory().tenant_admin(&tenant).create().await?,
        unit: Unit::factory()
            .for_(Unit::tenant, &tenant)
            .create()
            .name("Pieces")
            .abbreviation("pcs")
            .await?,
        supplier: Supplier::factory()
            .for_(Supplier::tenant, &tenant)
            .create()
            .code("SUP1")
            .name("Supplier Satu")
            .await?,
        warehouse: Warehouse::factory()
            .for_(Warehouse::tenant, &tenant)
            .create()
            .code("GD1")
            .name("Gudang Satu")
            .await?,
        tenant,
    })
}

async fn product_of(shop: &Shop, sku: &str) -> laravel::Result<Product> {
    Product::factory()
        .for_(Product::tenant, &shop.tenant)
        .create()
        .unit_id(shop.unit.id)
        .sku(sku)
        .name(format!("Produk {sku}"))
        .await
}

async fn within_tenant_of<T>(tenant: &Tenant, work: impl AsyncFnOnce() -> laravel::Result<T>) -> laravel::Result<T> {
    laravel::context::add("tenant_id", tenant.id);

    within_tenant(work).await
}

/// A draft of one product, saved the way the handler does (the tenant is in the request's context).
async fn draft(
    shop: &Shop,
    product: &Product,
    quantity: &str,
    price: &str,
    due: Option<&str>,
) -> laravel::Result<Purchase> {
    laravel::context::add("tenant_id", shop.tenant.id);

    create_purchase_draft(
        &shop.admin,
        PurchaseInput {
            supplier_id: shop.supplier.id,
            warehouse_id: shop.warehouse.id,
            purchased_on: "2026-12-20".parse().unwrap(),
            due_on: due.map(|date| date.parse().unwrap()),
            note: None,
            lines: vec![PurchaseLine {
                product_id: product.id,
                quantity: quantity.parse().unwrap(),
                unit_price: price.parse().unwrap(),
            }],
        },
    )
    .await
}

/// A received purchase of 5 x 15,000 = 75,000.
async fn received(shop: &Shop, product: &Product) -> laravel::Result<Purchase> {
    let purchase = draft(shop, product, "5", "15000", None).await?;
    laravel::context::add("tenant_id", shop.tenant.id);

    receive_purchase(&shop.admin, purchase.id).await
}

fn pay(amount: &str) -> serde_json::Value {
    json!({ "amount": amount, "paid_on": "2026-12-21", "payment_method": "transfer" })
}

async fn payments_of(tenant: &Tenant, purchase_id: u64) -> laravel::Result<Vec<PurchasePayment>> {
    within_tenant_of(tenant, async || {
        PurchasePayment::query()
            .filter(PurchasePayment::purchase_id.eq(purchase_id))
            .order_by(PurchasePayment::id.asc())
            .get()
            .await
    })
    .await
}

async fn actions_logged(tenant: &Tenant) -> laravel::Result<Vec<String>> {
    within_tenant_of(tenant, async || {
        let entries = AuditLog::query()
            .filter(AuditLog::subject_type.eq("purchase") & AuditLog::action.like("purchase.payment%"))
            .order_by(AuditLog::id.asc())
            .get()
            .await?;

        Ok(entries.into_iter().map(|entry| entry.action).collect())
    })
    .await
}

#[laravel::test]
async fn payments_follow_what_is_paid_and_the_status_is_worked_out(app: Application) -> laravel::Result<()> {
    app.travel_to("2026-12-22T05:00:00Z".parse::<laravel::time::Timestamp>().unwrap());
    let shop = shop().await?;
    let product = product_of(&shop, "A1").await?;
    let waiting = draft(&shop, &product, "1", "1000", None).await?;
    let purchase = received(&shop, &product).await?;
    let url = format!("/admin/purchases/{}/payments", purchase.id);

    // A draft takes no payment.
    app.post(format!("/admin/purchases/{}/payments", waiting.id))
        .acting_as(&shop.admin)
        .json(pay("100"))
        .await
        .assert_status(422);
    assert!(payments_of(&shop.tenant, waiting.id).await?.is_empty());

    let show = format!("/admin/purchases/{}", purchase.id);
    app.get(&show)
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .equals("payment.status", "unpaid")
        .equals("payment.remaining", "75000.00");

    app.post(&url)
        .acting_as(&shop.admin)
        .json(pay("25000"))
        .await
        .assert_redirect();
    app.get(&show)
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .equals("payment.status", "partially_paid")
        .equals("payment.paid", "25000.00")
        .equals("payment.remaining", "50000.00");

    let mut rest = pay("50000");
    rest["note"] = json!("  Pelunasan  ");
    app.post(&url).acting_as(&shop.admin).json(rest).await.assert_redirect();
    app.get(&show)
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .equals("payment.status", "paid")
        .equals("payment.remaining", "0.00")
        .equals("payments.1.note", "Pelunasan");

    // Nothing is left to pay.
    app.post(&url)
        .acting_as(&shop.admin)
        .json(pay("1"))
        .await
        .assert_status(422);
    assert_eq!(payments_of(&shop.tenant, purchase.id).await?.len(), 2);
    assert_eq!(
        actions_logged(&shop.tenant).await?,
        ["purchase.payment_recorded", "purchase.payment_recorded"]
    );

    Ok(())
}

#[laravel::test]
async fn the_form_refuses_what_makes_no_sense(app: Application) -> laravel::Result<()> {
    app.travel_to("2026-12-22T05:00:00Z".parse::<laravel::time::Timestamp>().unwrap());
    let shop = shop().await?;
    let product = product_of(&shop, "A1").await?;
    let purchase = received(&shop, &product).await?;
    let url = format!("/admin/purchases/{}/payments", purchase.id);
    let post = |changes: serde_json::Value| {
        let mut data = pay("1000");
        for (key, value) in changes.as_object().unwrap() {
            data[key] = value.clone();
        }

        app.post(&url).acting_as(&shop.admin).json(data)
    };

    for changes in [
        json!({ "amount": "0" }),
        json!({ "amount": "-5" }),
        json!({ "amount": "10.001" }),
        json!({ "amount": null }),
        // One cent more than is owed.
        json!({ "amount": "75000.01" }),
        // 23 December is tomorrow in Jakarta; 19 December is before the purchase.
        json!({ "paid_on": "2026-12-23" }),
        json!({ "paid_on": "2026-12-19" }),
        json!({ "paid_on": null }),
        json!({ "payment_method": "kartu" }),
        json!({ "note": "x".repeat(256) }),
    ] {
        post(changes.clone()).await.assert_status(422);
    }
    assert!(payments_of(&shop.tenant, purchase.id).await?.is_empty());

    // The same day as the purchase is fine, and so is exactly what is left, after an earlier payment.
    post(json!({ "paid_on": "2026-12-20", "amount": "70000" }))
        .await
        .assert_redirect();
    post(json!({ "amount": "5000.01" })).await.assert_status(422);
    post(json!({ "amount": "5000" })).await.assert_redirect();
    assert_eq!(payments_of(&shop.tenant, purchase.id).await?.len(), 2);

    // A voided purchase takes no payment either.
    let other = received(&shop, &product).await?;
    let other_id = other.id as i64;
    within_tenant_of(&shop.tenant, async || {
        db::query!("UPDATE purchases SET status = 'voided' WHERE id = {other_id}")
            .update()
            .await
    })
    .await?;
    app.post(format!("/admin/purchases/{}/payments", other.id))
        .acting_as(&shop.admin)
        .json(pay("100"))
        .await
        .assert_status(422);

    Ok(())
}

#[laravel::test]
async fn a_payment_is_cancelled_with_a_reason_and_no_longer_counts(app: Application) -> laravel::Result<()> {
    app.travel_to("2026-12-22T05:00:00Z".parse::<laravel::time::Timestamp>().unwrap());
    let shop = shop().await?;
    let product = product_of(&shop, "A1").await?;
    let purchase = received(&shop, &product).await?;
    let other = received(&shop, &product).await?;
    let url = format!("/admin/purchases/{}/payments", purchase.id);

    app.post(&url)
        .acting_as(&shop.admin)
        .json(pay("75000"))
        .await
        .assert_redirect();
    let payment = payments_of(&shop.tenant, purchase.id).await?.remove(0);
    let cancel = format!("/admin/purchases/{}/payments/{}/cancel", purchase.id, payment.id);

    // A reason is required.
    app.post(&cancel)
        .acting_as(&shop.admin)
        .json(json!({}))
        .await
        .assert_status(422);
    app.post(&cancel)
        .acting_as(&shop.admin)
        .json(json!({ "reason": "   " }))
        .await
        .assert_status(422);
    assert_eq!(payments_of(&shop.tenant, purchase.id).await?[0].status, "active");
    // The payment of another purchase cannot be reached through this one.
    app.post(format!("/admin/purchases/{}/payments/{}/cancel", other.id, payment.id))
        .acting_as(&shop.admin)
        .json(json!({ "reason": "Salah" }))
        .await
        .assert_status(404);

    app.post(&cancel)
        .acting_as(&shop.admin)
        .json(json!({ "reason": "Salah nominal" }))
        .await
        .assert_redirect();
    let cancelled = payments_of(&shop.tenant, purchase.id).await?.remove(0);
    assert_eq!(cancelled.status, "cancelled");
    assert_eq!(cancelled.cancel_reason.as_deref(), Some("Salah nominal"));
    assert_eq!(cancelled.cancelled_by_id, Some(shop.admin.id));
    assert!(cancelled.cancelled_at.is_some());

    // It no longer counts, so the whole amount is owed again, and a second cancel is refused.
    app.get(format!("/admin/purchases/{}", purchase.id))
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .equals("payment.status", "unpaid")
        .equals("payment.remaining", "75000.00");
    app.post(&cancel)
        .acting_as(&shop.admin)
        .json(json!({ "reason": "Lagi" }))
        .await
        .assert_status(422);
    app.post(&url)
        .acting_as(&shop.admin)
        .json(pay("75000"))
        .await
        .assert_redirect();
    assert_eq!(
        actions_logged(&shop.tenant).await?,
        [
            "purchase.payment_recorded",
            "purchase.payment_cancelled",
            "purchase.payment_recorded"
        ]
    );

    Ok(())
}

#[laravel::test]
async fn the_list_shows_paid_remaining_overdue_and_what_is_owed_in_all(app: Application) -> laravel::Result<()> {
    app.travel_to("2026-12-22T05:00:00Z".parse::<laravel::time::Timestamp>().unwrap());
    let shop = shop().await?;
    let other = self::shop().await?;
    let product = product_of(&shop, "A1").await?;
    let foreign_product = product_of(&other, "A1").await?;

    // A: 75,000 due yesterday, 20,000 paid. B: 30,000 with no due date, paid in full. C: a draft, owes nothing yet.
    let a = draft(&shop, &product, "5", "15000", Some("2026-12-21")).await?;
    laravel::context::add("tenant_id", shop.tenant.id);
    let a = receive_purchase(&shop.admin, a.id).await?;
    let b = draft(&shop, &product, "3", "10000", None).await?;
    laravel::context::add("tenant_id", shop.tenant.id);
    let b = receive_purchase(&shop.admin, b.id).await?;
    let c = draft(&shop, &product, "1", "99999", None).await?;
    // Another tenant's debt is not counted.
    let foreign = draft(&other, &foreign_product, "1", "5000", None).await?;
    laravel::context::add("tenant_id", other.tenant.id);
    receive_purchase(&other.admin, foreign.id).await?;

    for (purchase, amount) in [(&a, "20000"), (&b, "30000")] {
        app.post(format!("/admin/purchases/{}/payments", purchase.id))
            .acting_as(&shop.admin)
            .json(pay(amount))
            .await
            .assert_redirect();
    }
    // A cancelled payment does not reduce what is owed.
    app.post(format!("/admin/purchases/{}/payments", a.id))
        .acting_as(&shop.admin)
        .json(pay("5000"))
        .await
        .assert_redirect();
    let extra = payments_of(&shop.tenant, a.id).await?.remove(1);
    app.post(format!("/admin/purchases/{}/payments/{}/cancel", a.id, extra.id))
        .acting_as(&shop.admin)
        .json(json!({ "reason": "Salah" }))
        .await
        .assert_redirect();

    let page = app.get("/admin/purchases").acting_as(&shop.admin).await;
    page.assert_inertia()
        .equals("outstanding", "55000.00")
        .equals(&format!("payments.{}.paid", a.id), "20000.00")
        .equals(&format!("payments.{}.remaining", a.id), "55000.00")
        .equals(&format!("payments.{}.status", a.id), "partially_paid")
        .equals(&format!("payments.{}.overdue", a.id), true)
        .equals(&format!("payments.{}.status", b.id), "paid")
        .equals(&format!("payments.{}.overdue", b.id), false)
        .missing(&format!("payments.{}", c.id));

    // Paid up, A is no longer overdue.
    app.post(format!("/admin/purchases/{}/payments", a.id))
        .acting_as(&shop.admin)
        .json(pay("55000"))
        .await
        .assert_redirect();
    app.get("/admin/purchases")
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .equals("outstanding", "0.00")
        .equals(&format!("payments.{}.overdue", a.id), false);

    Ok(())
}

#[laravel::test]
async fn the_database_refuses_what_the_action_would_refuse(_app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let other = self::shop().await?;
    let product = product_of(&shop, "A1").await?;
    let other_product = product_of(&other, "A1").await?;
    let purchase = received(&shop, &product).await?;
    let foreign = received(&other, &other_product).await?;
    let (tenant_id, purchase_id, foreign_id) = (shop.tenant.id as i64, purchase.id as i64, foreign.id as i64);

    // Control: a plain payment insert works, so each refusal below is about the one thing it changes.
    let control = within_tenant_of(&shop.tenant, async || {
        db::query!(
            "INSERT INTO purchase_payments (tenant_id, purchase_id, amount, paid_on, payment_method) \
             VALUES ({tenant_id}, {purchase_id}, 10, '2026-12-21', 'cash')"
        )
        .insert()
        .await
    })
    .await;
    assert!(control.is_ok());

    let zero = within_tenant_of(&shop.tenant, async || {
        db::query!(
            "INSERT INTO purchase_payments (tenant_id, purchase_id, amount, paid_on, payment_method) \
             VALUES ({tenant_id}, {purchase_id}, 0, '2026-12-21', 'cash')"
        )
        .insert()
        .await
    })
    .await;
    let method = within_tenant_of(&shop.tenant, async || {
        db::query!(
            "INSERT INTO purchase_payments (tenant_id, purchase_id, amount, paid_on, payment_method) \
             VALUES ({tenant_id}, {purchase_id}, 10, '2026-12-21', 'kartu')"
        )
        .insert()
        .await
    })
    .await;
    let cancelled_without_reason = within_tenant_of(&shop.tenant, async || {
        db::query!(
            "INSERT INTO purchase_payments (tenant_id, purchase_id, amount, paid_on, payment_method, status, cancelled_at) \
             VALUES ({tenant_id}, {purchase_id}, 10, '2026-12-21', 'cash', 'cancelled', now())"
        )
        .insert()
        .await
    })
    .await;
    let active_with_reason = within_tenant_of(&shop.tenant, async || {
        db::query!(
            "INSERT INTO purchase_payments (tenant_id, purchase_id, amount, paid_on, payment_method, cancel_reason) \
             VALUES ({tenant_id}, {purchase_id}, 10, '2026-12-21', 'cash', 'x')"
        )
        .insert()
        .await
    })
    .await;
    let foreign_purchase = within_tenant_of(&shop.tenant, async || {
        db::query!(
            "INSERT INTO purchase_payments (tenant_id, purchase_id, amount, paid_on, payment_method) \
             VALUES ({tenant_id}, {foreign_id}, 10, '2026-12-21', 'cash')"
        )
        .insert()
        .await
    })
    .await;
    assert!(
        zero.is_err()
            && method.is_err()
            && cancelled_without_reason.is_err()
            && active_with_reason.is_err()
            && foreign_purchase.is_err()
    );

    Ok(())
}

#[laravel::test]
async fn the_actions_are_for_the_tenant_admin_alone_and_stay_inside_the_tenant(
    app: Application,
) -> laravel::Result<()> {
    app.travel_to("2026-12-22T05:00:00Z".parse::<laravel::time::Timestamp>().unwrap());
    let shop = shop().await?;
    let other = self::shop().await?;
    let product = product_of(&shop, "A1").await?;
    let other_product = product_of(&other, "A1").await?;
    let purchase = received(&shop, &product).await?;
    let foreign = received(&other, &other_product).await?;
    app.post(format!("/admin/purchases/{}/payments", purchase.id))
        .acting_as(&shop.admin)
        .json(pay("100"))
        .await
        .assert_redirect();
    let payment = payments_of(&shop.tenant, purchase.id).await?.remove(0);

    // Another tenant's purchase is a 404.
    app.post(format!("/admin/purchases/{}/payments", foreign.id))
        .acting_as(&shop.admin)
        .json(pay("100"))
        .await
        .assert_status(404);
    assert!(payments_of(&other.tenant, foreign.id).await?.is_empty());

    let cashier = User::factory().cashier(&shop.tenant).create().await?;
    app.post(format!("/admin/purchases/{}/payments", purchase.id))
        .acting_as(&cashier)
        .json(pay("100"))
        .await
        .assert_status(403);
    app.post(format!(
        "/admin/purchases/{}/payments/{}/cancel",
        purchase.id, payment.id
    ))
    .acting_as(&cashier)
    .json(json!({ "reason": "x" }))
    .await
    .assert_status(403);
    assert_eq!(payments_of(&shop.tenant, purchase.id).await?.len(), 1);
    assert_eq!(payments_of(&shop.tenant, purchase.id).await?[0].status, "active");

    Ok(())
}
