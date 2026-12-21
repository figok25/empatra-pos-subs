use app::actions::{PurchaseInput, PurchaseLine, create_purchase_draft, receive_purchase};
use app::models::{
    AuditLog, Product, Purchase, PurchaseItem, Stock, StockMovement, Subscription, Supplier, Tenant, Unit, User,
    Warehouse, within_tenant,
};
use laravel::db;
use laravel::numeric::Decimal;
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

fn dec(text: &str) -> Decimal {
    text.parse().unwrap()
}

fn year_in_jakarta() -> i16 {
    laravel::now().in_tz("Asia/Jakarta").unwrap().year()
}

fn input(shop: &Shop, lines: &[(&Product, &str, &str)]) -> PurchaseInput {
    PurchaseInput {
        supplier_id: shop.supplier.id,
        warehouse_id: shop.warehouse.id,
        purchased_on: "2026-12-20".parse().unwrap(),
        due_on: None,
        note: None,
        lines: lines
            .iter()
            .map(|(product, quantity, price)| PurchaseLine {
                product_id: product.id,
                quantity: dec(quantity),
                unit_price: dec(price),
            })
            .collect(),
    }
}

/// Saves a draft the way the handler does: the tenant is in the request's context.
async fn draft(shop: &Shop, lines: &[(&Product, &str, &str)]) -> laravel::Result<Purchase> {
    laravel::context::add("tenant_id", shop.tenant.id);

    create_purchase_draft(&shop.admin, input(shop, lines)).await
}

fn body(shop: &Shop, lines: &[(&Product, &str, &str)]) -> serde_json::Value {
    json!({
        "supplier_id": shop.supplier.id,
        "warehouse_id": shop.warehouse.id,
        "purchased_on": "2026-12-20",
        "items": lines
            .iter()
            .map(|(product, quantity, price)| json!({
                "product_id": product.id,
                "quantity": quantity,
                "unit_price": price,
            }))
            .collect::<Vec<_>>(),
    })
}

async fn purchase_count(tenant: &Tenant) -> laravel::Result<u64> {
    within_tenant_of(tenant, async || Purchase::query().count().await).await
}

async fn item_count(tenant: &Tenant) -> laravel::Result<u64> {
    within_tenant_of(tenant, async || PurchaseItem::query().count().await).await
}

async fn purchase_now(tenant: &Tenant, id: u64) -> laravel::Result<Purchase> {
    within_tenant_of(tenant, async || {
        Purchase::find(id).await?.ok_or_else(|| laravel::Error::msg("gone"))
    })
    .await
}

async fn stock_of(shop: &Shop, product: &Product) -> laravel::Result<Option<Decimal>> {
    within_tenant_of(&shop.tenant, async || {
        Ok(Stock::query()
            .filter(Stock::warehouse_id.eq(shop.warehouse.id) & Stock::product_id.eq(product.id))
            .first()
            .await?
            .map(|stock| stock.quantity))
    })
    .await
}

async fn actions_logged(tenant: &Tenant) -> laravel::Result<Vec<String>> {
    within_tenant_of(tenant, async || {
        let entries = AuditLog::query()
            .filter(AuditLog::subject_type.eq("purchase"))
            .order_by(AuditLog::id.asc())
            .get()
            .await?;

        Ok(entries.into_iter().map(|entry| entry.action).collect())
    })
    .await
}

#[laravel::test]
async fn a_draft_is_saved_edited_and_deleted_without_stock_or_number(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let first = product_of(&shop, "A1").await?;
    let second = product_of(&shop, "B1").await?;

    app.post("/admin/purchases")
        .acting_as(&shop.admin)
        .json(body(&shop, &[(&first, "2.5", "12000.50"), (&second, "3", "1000")]))
        .await
        .assert_redirect();
    let saved = within_tenant_of(&shop.tenant, async || Purchase::query().get().await).await?;
    assert_eq!(saved.len(), 1);
    let id = saved[0].id;
    assert_eq!(saved[0].status, "draft");
    assert_eq!(saved[0].number, None);
    assert_eq!(saved[0].total.to_string(), "33001.25");
    assert_eq!(saved[0].created_by_id, Some(shop.admin.id));
    assert_eq!(item_count(&shop.tenant).await?, 2);
    assert_eq!(stock_of(&shop, &first).await?, None);

    // An edit replaces the lines and the total.
    let mut edited = body(&shop, &[(&second, "4", "2500")]);
    edited["note"] = json!("  Pesan ulang  ");
    edited["due_on"] = json!("2026-12-30");
    app.put(format!("/admin/purchases/{id}"))
        .acting_as(&shop.admin)
        .json(edited)
        .await
        .assert_redirect();
    let now = purchase_now(&shop.tenant, id).await?;
    assert_eq!(now.total.to_string(), "10000.00");
    assert_eq!(now.note.as_deref(), Some("Pesan ulang"));
    assert_eq!(now.due_on.map(|date| date.to_string()).as_deref(), Some("2026-12-30"));
    assert_eq!(item_count(&shop.tenant).await?, 1);

    // The pages show it.
    app.get(format!("/admin/purchases/{id}"))
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .component("admin/purchases/Show")
        .equals("supplier", "Supplier Satu")
        .equals("lines.0.sku", "B1");
    app.get(format!("/admin/purchases/{id}/edit"))
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .component("admin/purchases/Edit");

    app.delete(format!("/admin/purchases/{id}"))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();
    assert_eq!(purchase_count(&shop.tenant).await?, 0);
    assert_eq!(item_count(&shop.tenant).await?, 0);
    assert_eq!(
        actions_logged(&shop.tenant).await?,
        ["purchase.drafted", "purchase.draft_updated", "purchase.draft_deleted"]
    );

    Ok(())
}

#[laravel::test]
async fn lines_are_rounded_half_up_to_the_cent(_app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let product = product_of(&shop, "A1").await?;
    let other = product_of(&shop, "B1").await?;
    let third = product_of(&shop, "C1").await?;

    // 0.5 x 0.01 = 0.005 -> 0.01 (half-even would give 0.00); 1.5 x 0.01 = 0.015 -> 0.02; 0.4 x 0.01 = 0.004 -> 0.00.
    let purchase = draft(
        &shop,
        &[
            (&product, "0.5", "0.01"),
            (&other, "1.5", "0.01"),
            (&third, "0.4", "0.01"),
        ],
    )
    .await?;
    let lines = within_tenant_of(&shop.tenant, async || {
        PurchaseItem::query().order_by(PurchaseItem::id.asc()).get().await
    })
    .await?;
    let totals: Vec<String> = lines.iter().map(|line| line.line_total.to_string()).collect();
    assert_eq!(totals, ["0.01", "0.02", "0.00"]);
    assert_eq!(purchase.total.to_string(), "0.03");

    Ok(())
}

#[laravel::test]
async fn receiving_adds_stock_numbers_the_purchase_and_leaves_the_buying_price(
    app: Application,
) -> laravel::Result<()> {
    let shop = shop().await?;
    let product = product_of(&shop, "A1").await?;
    let before = product.buy_price.to_string();

    // A deleted draft never used a number.
    let discarded = draft(&shop, &[(&product, "1", "100")]).await?;
    app.delete(format!("/admin/purchases/{}", discarded.id))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();
    let purchase = draft(&shop, &[(&product, "5", "15000")]).await?;

    app.post(format!("/admin/purchases/{}/receive", purchase.id))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();

    let received = purchase_now(&shop.tenant, purchase.id).await?;
    assert_eq!(received.status, "received");
    assert_eq!(received.number, Some(format!("PUR-{}-000001", year_in_jakarta())));
    assert_eq!(received.received_by_id, Some(shop.admin.id));
    assert!(received.received_at.is_some());
    assert_eq!(
        stock_of(&shop, &product).await?.map(|quantity| quantity.to_string()),
        Some("5.000".to_string())
    );

    let movements = within_tenant_of(&shop.tenant, async || StockMovement::query().get().await).await?;
    assert_eq!(movements.len(), 1);
    assert_eq!(movements[0].kind, "purchase");
    assert_eq!(movements[0].document_type.as_deref(), Some("purchase"));
    assert_eq!(movements[0].document_id, Some(purchase.id));
    assert_eq!(movements[0].quantity_change.to_string(), "5.000");

    // The product's buying price is not changed by a purchase.
    let after = within_tenant_of(&shop.tenant, async || {
        Product::find(product.id)
            .await?
            .ok_or_else(|| laravel::Error::msg("gone"))
    })
    .await?;
    assert_eq!(after.buy_price.to_string(), before);
    assert_eq!(
        actions_logged(&shop.tenant).await?,
        [
            "purchase.drafted",
            "purchase.draft_deleted",
            "purchase.drafted",
            "purchase.received"
        ]
    );

    Ok(())
}

#[laravel::test]
async fn a_received_purchase_is_final(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let product = product_of(&shop, "A1").await?;
    let purchase = draft(&shop, &[(&product, "5", "15000")]).await?;
    let id = purchase.id;
    app.post(format!("/admin/purchases/{id}/receive"))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();

    // Receiving twice adds nothing; editing and deleting are refused; the edit page is refused too.
    app.post(format!("/admin/purchases/{id}/receive"))
        .acting_as(&shop.admin)
        .await
        .assert_status(422);
    app.put(format!("/admin/purchases/{id}"))
        .acting_as(&shop.admin)
        .json(body(&shop, &[(&product, "1", "1")]))
        .await
        .assert_status(422);
    app.delete(format!("/admin/purchases/{id}"))
        .acting_as(&shop.admin)
        .await
        .assert_status(422);
    app.get(format!("/admin/purchases/{id}/edit"))
        .acting_as(&shop.admin)
        .await
        .assert_status(422);

    assert_eq!(
        stock_of(&shop, &product).await?.map(|quantity| quantity.to_string()),
        Some("5.000".to_string())
    );
    let now = purchase_now(&shop.tenant, id).await?;
    assert_eq!(now.total.to_string(), "75000.00");
    assert_eq!(item_count(&shop.tenant).await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_refused_receipt_leaves_the_draft_and_uses_no_number(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let product = product_of(&shop, "A1").await?;
    let other = product_of(&shop, "B1").await?;
    let blocked = draft(&shop, &[(&product, "5", "15000"), (&other, "2", "500")]).await?;
    let later = draft(&shop, &[(&product, "1", "15000")]).await?;

    // The product is deactivated after the draft was saved.
    let other_id = other.id as i64;
    within_tenant_of(&shop.tenant, async || {
        db::query!("UPDATE products SET is_active = false WHERE id = {other_id}")
            .update()
            .await
    })
    .await?;
    app.post(format!("/admin/purchases/{}/receive", blocked.id))
        .acting_as(&shop.admin)
        .await
        .assert_status(422);
    let still = purchase_now(&shop.tenant, blocked.id).await?;
    assert_eq!(still.status, "draft");
    assert_eq!(still.number, None);
    // Nothing was added, not even for the product that could have been received (one transaction).
    assert_eq!(stock_of(&shop, &product).await?, None);

    // The warehouse is deactivated: the other draft is refused as well.
    let warehouse_id = shop.warehouse.id as i64;
    within_tenant_of(&shop.tenant, async || {
        db::query!("UPDATE warehouses SET is_active = false WHERE id = {warehouse_id}")
            .update()
            .await
    })
    .await?;
    app.post(format!("/admin/purchases/{}/receive", later.id))
        .acting_as(&shop.admin)
        .await
        .assert_status(422);
    assert_eq!(purchase_now(&shop.tenant, later.id).await?.status, "draft");

    // Put right, the next receipt takes the first number: the refused ones used none.
    within_tenant_of(&shop.tenant, async || {
        db::query!("UPDATE warehouses SET is_active = true WHERE id = {warehouse_id}")
            .update()
            .await
    })
    .await?;
    app.post(format!("/admin/purchases/{}/receive", later.id))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();
    assert_eq!(
        purchase_now(&shop.tenant, later.id).await?.number,
        Some(format!("PUR-{}-000001", year_in_jakarta()))
    );

    Ok(())
}

#[laravel::test]
async fn the_form_refuses_what_makes_no_sense(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let other = self::shop().await?;
    let product = product_of(&shop, "A1").await?;
    let closed = Product::factory()
        .for_(Product::tenant, &shop.tenant)
        .inactive()
        .create()
        .unit_id(shop.unit.id)
        .sku("OLD")
        .await?;
    let foreign_product = product_of(&other, "Z1").await?;
    let closed_supplier = Supplier::factory()
        .for_(Supplier::tenant, &shop.tenant)
        .inactive()
        .create()
        .code("SUP2")
        .await?;
    let closed_warehouse = Warehouse::factory()
        .for_(Warehouse::tenant, &shop.tenant)
        .inactive()
        .create()
        .code("GD2")
        .await?;
    let ok = || body(&shop, &[(&product, "2", "1000")]);
    let post = |changes: serde_json::Value| {
        let mut data = ok();
        for (key, value) in changes.as_object().unwrap() {
            data[key] = value.clone();
        }

        app.post("/admin/purchases").acting_as(&shop.admin).json(data)
    };
    let line = |changes: serde_json::Value| {
        let mut one = ok()["items"][0].clone();
        for (key, value) in changes.as_object().unwrap() {
            one[key] = value.clone();
        }

        json!({ "items": [one] })
    };

    for changes in [
        json!({ "items": [] }),
        json!({ "items": null }),
        line(json!({ "quantity": "0" })),
        line(json!({ "quantity": "-1" })),
        line(json!({ "quantity": "1.0001" })),
        line(json!({ "quantity": null })),
        line(json!({ "unit_price": "0" })),
        line(json!({ "unit_price": "10.001" })),
        line(json!({ "unit_price": null })),
        // The largest quantity at the largest price is more than the column holds.
        line(json!({ "quantity": "1000000", "unit_price": "1000000000" })),
        line(json!({ "product_id": closed.id })),
        line(json!({ "product_id": foreign_product.id })),
        json!({ "items": [ok()["items"][0].clone(), ok()["items"][0].clone()] }),
        json!({ "purchased_on": "2999-01-01" }),
        json!({ "purchased_on": null }),
        json!({ "due_on": "2026-12-19" }),
        json!({ "supplier_id": closed_supplier.id }),
        json!({ "supplier_id": other.supplier.id }),
        json!({ "warehouse_id": closed_warehouse.id }),
        json!({ "warehouse_id": other.warehouse.id }),
        json!({ "note": "x".repeat(501) }),
    ] {
        post(changes.clone()).await.assert_status(422);
    }
    assert_eq!(purchase_count(&shop.tenant).await?, 0);
    assert_eq!(purchase_count(&other.tenant).await?, 0);

    // Control: the same form with nothing wrong goes through.
    post(json!({})).await.assert_redirect();
    assert_eq!(purchase_count(&shop.tenant).await?, 1);

    Ok(())
}

#[laravel::test]
async fn the_database_refuses_what_the_action_would_refuse(_app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let other = self::shop().await?;
    let product = product_of(&shop, "A1").await?;
    let purchase = draft(&shop, &[(&product, "1", "1000")]).await?;
    let (tenant_id, supplier_id, warehouse_id) =
        (shop.tenant.id as i64, shop.supplier.id as i64, shop.warehouse.id as i64);
    let (purchase_id, product_id) = (purchase.id as i64, product.id as i64);
    let (foreign_warehouse, foreign_supplier) = (other.warehouse.id as i64, other.supplier.id as i64);

    // Control: a plain draft insert works, so each refusal below is about the one thing it changes.
    let control = within_tenant_of(&shop.tenant, async || {
        db::query!(
            "INSERT INTO purchases (tenant_id, supplier_id, warehouse_id, purchased_on) \
             VALUES ({tenant_id}, {supplier_id}, {warehouse_id}, '2026-12-20')"
        )
        .insert()
        .await
    })
    .await;
    assert!(control.is_ok());

    let numbered_draft = within_tenant_of(&shop.tenant, async || {
        db::query!(
            "INSERT INTO purchases (tenant_id, number, supplier_id, warehouse_id, purchased_on) \
             VALUES ({tenant_id}, 'PUR-X', {supplier_id}, {warehouse_id}, '2026-12-20')"
        )
        .insert()
        .await
    })
    .await;
    let received_without_number = within_tenant_of(&shop.tenant, async || {
        db::query!("UPDATE purchases SET status = 'received' WHERE id = {purchase_id}")
            .update()
            .await
    })
    .await;
    let due_before = within_tenant_of(&shop.tenant, async || {
        db::query!(
            "INSERT INTO purchases (tenant_id, supplier_id, warehouse_id, purchased_on, due_on) \
             VALUES ({tenant_id}, {supplier_id}, {warehouse_id}, '2026-12-20', '2026-12-19')"
        )
        .insert()
        .await
    })
    .await;
    let foreign_w = within_tenant_of(&shop.tenant, async || {
        db::query!(
            "INSERT INTO purchases (tenant_id, supplier_id, warehouse_id, purchased_on) \
             VALUES ({tenant_id}, {supplier_id}, {foreign_warehouse}, '2026-12-20')"
        )
        .insert()
        .await
    })
    .await;
    let foreign_s = within_tenant_of(&shop.tenant, async || {
        db::query!(
            "INSERT INTO purchases (tenant_id, supplier_id, warehouse_id, purchased_on) \
             VALUES ({tenant_id}, {foreign_supplier}, {warehouse_id}, '2026-12-20')"
        )
        .insert()
        .await
    })
    .await;
    assert!(
        numbered_draft.is_err()
            && received_without_number.is_err()
            && due_before.is_err()
            && foreign_w.is_err()
            && foreign_s.is_err()
    );

    // Lines: a second line for the same product, and a quantity of zero, are refused.
    let twice = within_tenant_of(&shop.tenant, async || {
        db::query!(
            "INSERT INTO purchase_items (tenant_id, purchase_id, product_id, quantity, unit_price, line_total) \
             VALUES ({tenant_id}, {purchase_id}, {product_id}, 1, 10, 10)"
        )
        .insert()
        .await
    })
    .await;
    let second = product_of(&shop, "B1").await?;
    let second_id = second.id as i64;
    let zero = within_tenant_of(&shop.tenant, async || {
        db::query!(
            "INSERT INTO purchase_items (tenant_id, purchase_id, product_id, quantity, unit_price, line_total) \
             VALUES ({tenant_id}, {purchase_id}, {second_id}, 0, 10, 0)"
        )
        .insert()
        .await
    })
    .await;
    assert!(twice.is_err() && zero.is_err());

    // Two received purchases of one tenant cannot share a number.
    let number = |text: &'static str| {
        let (shop_tenant, supplier, warehouse) = (shop.tenant.id as i64, supplier_id, warehouse_id);

        within_tenant_of(&shop.tenant, async move || {
            db::query!(
                "INSERT INTO purchases (tenant_id, number, supplier_id, warehouse_id, purchased_on, status) \
                 VALUES ({shop_tenant}, {text}, {supplier}, {warehouse}, '2026-12-20', 'received')"
            )
            .insert()
            .await
        })
    };
    assert!(number("PUR-U").await.is_ok());
    assert!(number("PUR-U").await.is_err());

    Ok(())
}

#[laravel::test]
async fn the_pages_are_for_the_tenant_admin_alone_and_show_only_own_purchases(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let other = self::shop().await?;
    let product = product_of(&shop, "ABC-1").await?;
    product_of(&shop, "ZZZ-9").await?;
    let foreign_product = product_of(&other, "ABC-2").await?;
    Supplier::factory()
        .for_(Supplier::tenant, &shop.tenant)
        .inactive()
        .create()
        .code("SUP2")
        .name("Supplier Tutup")
        .await?;
    draft(&shop, &[(&product, "1", "1000")]).await?;
    let foreign = draft(&other, &[(&foreign_product, "1", "1000")]).await?;

    app.get("/admin/purchases")
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .component("admin/purchases/Index")
        .equals("purchases.total", 1);
    // The form offers the active suppliers and warehouses of this tenant, and finds products by SKU.
    app.get("/admin/purchases/create?q=ABC")
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .component("admin/purchases/Create")
        .equals("suppliers.0.name", "Supplier Satu")
        .missing("suppliers.1")
        .equals("matches.0.sku", "ABC-1")
        .missing("matches.1");

    // Another tenant's purchase is a 404 for every action, and stays as it was.
    app.get(format!("/admin/purchases/{}", foreign.id))
        .acting_as(&shop.admin)
        .await
        .assert_status(404);
    app.get(format!("/admin/purchases/{}/edit", foreign.id))
        .acting_as(&shop.admin)
        .await
        .assert_status(404);
    app.post(format!("/admin/purchases/{}/receive", foreign.id))
        .acting_as(&shop.admin)
        .await
        .assert_status(404);
    app.delete(format!("/admin/purchases/{}", foreign.id))
        .acting_as(&shop.admin)
        .await
        .assert_status(404);
    assert_eq!(purchase_now(&other.tenant, foreign.id).await?.status, "draft");

    let cashier = User::factory().cashier(&shop.tenant).create().await?;
    app.get("/admin/purchases").acting_as(&cashier).await.assert_status(403);
    app.get("/admin/purchases/create")
        .acting_as(&cashier)
        .await
        .assert_status(403);
    app.post("/admin/purchases")
        .acting_as(&cashier)
        .json(json!({}))
        .await
        .assert_status(403);
    app.get("/admin/purchases").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn numbers_are_per_tenant_and_per_year(app: Application) -> laravel::Result<()> {
    let one = shop().await?;
    let two = shop().await?;
    let product_one = product_of(&one, "A1").await?;
    let product_two = product_of(&two, "A1").await?;

    app.travel_to("2026-12-31T16:59:00Z".parse::<laravel::time::Timestamp>().unwrap());
    let last_of_year = draft(&one, &[(&product_one, "1", "100")]).await?;
    let other_tenant = draft(&two, &[(&product_two, "1", "100")]).await?;
    laravel::context::add("tenant_id", one.tenant.id);
    let received = receive_purchase(&one.admin, last_of_year.id).await?;
    laravel::context::add("tenant_id", two.tenant.id);
    let received_two = receive_purchase(&two.admin, other_tenant.id).await?;
    app.travel_to("2026-12-31T17:00:00Z".parse::<laravel::time::Timestamp>().unwrap());
    let next = draft(&one, &[(&product_one, "1", "100")]).await?;
    laravel::context::add("tenant_id", one.tenant.id);
    let received_next = receive_purchase(&one.admin, next.id).await?;

    assert_eq!(received.number.as_deref(), Some("PUR-2026-000001"));
    assert_eq!(received_two.number.as_deref(), Some("PUR-2026-000001"));
    assert_eq!(received_next.number.as_deref(), Some("PUR-2027-000001"));

    Ok(())
}
