use app::actions::{AdjustmentInput, create_stock_adjustment};
use app::models::{
    AuditLog, Product, Stock, StockAdjustment, StockAdjustmentItem, StockMovement, Subscription, Tenant, Unit, User,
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
        tenant,
    })
}

async fn warehouse_of(shop: &Shop, code: &str) -> laravel::Result<Warehouse> {
    Warehouse::factory()
        .for_(Warehouse::tenant, &shop.tenant)
        .create()
        .code(code)
        .name(format!("Gudang {code}"))
        .await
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

/// Saves an adjustment the way the handler does: the tenant is in the request's context.
async fn adjust(
    shop: &Shop,
    warehouse: &Warehouse,
    reason: &str,
    items: &[(&Product, &str)],
) -> laravel::Result<StockAdjustment> {
    laravel::context::add("tenant_id", shop.tenant.id);

    create_stock_adjustment(
        &shop.admin,
        AdjustmentInput {
            warehouse_id: warehouse.id,
            reason: reason.to_string(),
            note: None,
            items: items
                .iter()
                .map(|(product, change)| (product.id, dec(change)))
                .collect(),
        },
    )
    .await
}

async fn balance(shop: &Shop, warehouse: &Warehouse, product: &Product) -> laravel::Result<Option<Decimal>> {
    within_tenant_of(&shop.tenant, async || {
        Ok(Stock::query()
            .filter(Stock::warehouse_id.eq(warehouse.id) & Stock::product_id.eq(product.id))
            .first()
            .await?
            .map(|stock| stock.quantity))
    })
    .await
}

fn year_in_jakarta() -> i16 {
    laravel::now().in_tz("Asia/Jakarta").unwrap().year()
}

#[laravel::test]
async fn an_adjustment_saves_the_document_its_lines_the_movements_and_an_audit_entry(
    _app: Application,
) -> laravel::Result<()> {
    let shop = shop().await?;
    let warehouse = warehouse_of(&shop, "UTAMA").await?;
    let first = product_of(&shop, "A").await?;
    let second = product_of(&shop, "B").await?;

    let opening = adjust(&shop, &warehouse, "opening", &[(&first, "10"), (&second, "4.5")]).await?;
    let loss = adjust(&shop, &warehouse, "lost", &[(&first, "-1")]).await?;

    let year = year_in_jakarta();
    assert_eq!(opening.number, format!("ADJ-{year}-000001"));
    assert_eq!(loss.number, format!("ADJ-{year}-000002"));
    assert_eq!(balance(&shop, &warehouse, &first).await?, Some(dec("9")));
    assert_eq!(balance(&shop, &warehouse, &second).await?, Some(dec("4.5")));

    let (items, movements, entries) = within_tenant_of(&shop.tenant, async || {
        Ok((
            StockAdjustmentItem::query()
                .order_by(StockAdjustmentItem::id.asc())
                .get()
                .await?,
            StockMovement::query().order_by(StockMovement::id.asc()).get().await?,
            AuditLog::query()
                .filter(AuditLog::subject_type.eq("stock_adjustment"))
                .order_by(AuditLog::id.asc())
                .get()
                .await?,
        ))
    })
    .await?;

    assert_eq!(items.len(), 3);
    assert_eq!(movements.len(), 3);
    // Every movement points at its document, and an opening adjustment writes `opening` movements.
    assert_eq!(movements[0].kind, "opening");
    assert_eq!(movements[2].kind, "adjustment");
    assert_eq!(movements[0].document_type.as_deref(), Some("stock_adjustment"));
    assert_eq!(movements[0].document_id, Some(opening.id));
    assert_eq!(movements[2].document_id, Some(loss.id));
    assert_eq!(movements[2].quantity_after, dec("9"));
    assert_eq!(movements[2].created_by_id, Some(shop.admin.id));
    assert_eq!(loss.created_by_id, Some(shop.admin.id));

    let actions: Vec<&str> = entries.iter().map(|entry| entry.action.as_str()).collect();
    assert_eq!(actions, ["stock.adjusted", "stock.adjusted"]);
    assert_eq!(entries[0].actor_id, Some(shop.admin.id));

    Ok(())
}

#[laravel::test]
async fn a_refused_adjustment_leaves_nothing_behind_and_does_not_use_up_a_number(
    _app: Application,
) -> laravel::Result<()> {
    let shop = shop().await?;
    let warehouse = warehouse_of(&shop, "UTAMA").await?;
    let product = product_of(&shop, "A").await?;
    let other = product_of(&shop, "B").await?;

    adjust(&shop, &warehouse, "opening", &[(&product, "2")]).await?;

    // The first line is fine, the second takes more than there is: the whole adjustment is refused.
    let refused = adjust(&shop, &warehouse, "lost", &[(&product, "-1"), (&other, "-1")]).await;
    let message = refused.err().map(|error| error.to_string()).unwrap_or_default();
    assert!(message.contains("Stok Produk B tidak cukup"), "{message}");

    assert_eq!(balance(&shop, &warehouse, &product).await?, Some(dec("2")));
    let counts = within_tenant_of(&shop.tenant, async || {
        Ok((
            StockAdjustment::query().count().await?,
            StockMovement::query().count().await?,
        ))
    })
    .await?;
    assert_eq!(counts, (1, 1));

    // The number the refused adjustment would have taken is given out to the next one: no gap.
    let next = adjust(&shop, &warehouse, "found", &[(&product, "1")]).await;
    assert!(next.is_err(), "an unknown reason is refused");
    let next = adjust(&shop, &warehouse, "count", &[(&product, "1")]).await?;
    assert_eq!(next.number, format!("ADJ-{}-000002", year_in_jakarta()));

    Ok(())
}

#[laravel::test]
async fn each_tenant_counts_its_own_numbers_and_a_new_year_in_jakarta_starts_again(
    app: Application,
) -> laravel::Result<()> {
    let one = shop().await?;
    let two = shop().await?;
    let warehouse_one = warehouse_of(&one, "UTAMA").await?;
    let warehouse_two = warehouse_of(&two, "UTAMA").await?;
    let product_one = product_of(&one, "A").await?;
    let product_two = product_of(&two, "A").await?;

    // 16:59 UTC on 31 December is still 2026 in Jakarta; at 17:00 UTC it is midnight, so 2027.
    app.travel_to("2026-12-31T16:59:00Z".parse::<laravel::time::Timestamp>().unwrap());
    let last_of_year = adjust(&one, &warehouse_one, "opening", &[(&product_one, "1")]).await?;
    let other_tenant = adjust(&two, &warehouse_two, "opening", &[(&product_two, "1")]).await?;
    app.travel_to("2026-12-31T17:00:00Z".parse::<laravel::time::Timestamp>().unwrap());
    let first_of_year = adjust(&one, &warehouse_one, "count", &[(&product_one, "1")]).await?;
    let second_of_year = adjust(&one, &warehouse_one, "count", &[(&product_one, "1")]).await?;

    assert_eq!(last_of_year.number, "ADJ-2026-000001");
    assert_eq!(other_tenant.number, "ADJ-2026-000001");
    assert_eq!(first_of_year.number, "ADJ-2027-000001");
    assert_eq!(second_of_year.number, "ADJ-2027-000002");

    Ok(())
}

#[laravel::test]
async fn the_database_keeps_adjustments_final_and_numbers_unique(_app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let warehouse = warehouse_of(&shop, "UTAMA").await?;
    let product = product_of(&shop, "A").await?;
    let adjustment = adjust(&shop, &warehouse, "opening", &[(&product, "3")]).await?;
    let (tenant_id, warehouse_id, number) = (shop.tenant.id as i64, warehouse.id as i64, adjustment.number.clone());

    // The tenant role may add documents, never change or remove them. Each statement is its own scope, since a
    // refused statement spoils the transaction it ran in.
    let update_document = within_tenant_of(&shop.tenant, async || {
        db::query!("UPDATE stock_adjustments SET note = 'x'").update().await
    })
    .await;
    let delete_document = within_tenant_of(&shop.tenant, async || {
        db::query!("DELETE FROM stock_adjustments").update().await
    })
    .await;
    let update_line = within_tenant_of(&shop.tenant, async || {
        db::query!("UPDATE stock_adjustment_items SET quantity_change = 1")
            .update()
            .await
    })
    .await;
    let delete_line = within_tenant_of(&shop.tenant, async || {
        db::query!("DELETE FROM stock_adjustment_items").update().await
    })
    .await;
    assert!(update_document.is_err() && delete_document.is_err() && update_line.is_err() && delete_line.is_err());

    // Control: the same statement with a fresh number and a valid reason goes through, so the refusals below are
    // about the number and the reason.
    let fresh = within_tenant_of(&shop.tenant, async || {
        db::query!(
            "INSERT INTO stock_adjustments (tenant_id, number, warehouse_id, reason) \
             VALUES ({tenant_id}, 'ADJ-CONTROL', {warehouse_id}, 'count')"
        )
        .insert()
        .await
    })
    .await;
    assert!(fresh.is_ok());

    let duplicate = within_tenant_of(&shop.tenant, async || {
        db::query!(
            "INSERT INTO stock_adjustments (tenant_id, number, warehouse_id, reason) \
             VALUES ({tenant_id}, {number}, {warehouse_id}, 'count')"
        )
        .insert()
        .await
    })
    .await;
    assert!(duplicate.is_err());

    let bad_reason = within_tenant_of(&shop.tenant, async || {
        db::query!(
            "INSERT INTO stock_adjustments (tenant_id, number, warehouse_id, reason) \
             VALUES ({tenant_id}, 'ADJ-X', {warehouse_id}, 'gift')"
        )
        .insert()
        .await
    })
    .await;
    assert!(bad_reason.is_err());

    Ok(())
}

#[laravel::test]
async fn the_form_saves_an_adjustment_and_shows_it(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let warehouse = warehouse_of(&shop, "UTAMA").await?;
    let product = product_of(&shop, "A").await?;

    app.post("/admin/stock-adjustments")
        .acting_as(&shop.admin)
        .json(json!({
            "warehouse_id": warehouse.id,
            "reason": "opening",
            "note": "  Hitungan pertama  ",
            "items": [{ "product_id": product.id, "quantity_change": 12.5 }],
            "tenant_id": 999,
        }))
        .await
        .assert_redirect();

    let saved = within_tenant_of(&shop.tenant, async || StockAdjustment::query().first().await)
        .await?
        .expect("the adjustment was saved");
    assert_eq!(saved.tenant_id, shop.tenant.id);
    assert_eq!(saved.note.as_deref(), Some("Hitungan pertama"));
    assert_eq!(balance(&shop, &warehouse, &product).await?, Some(dec("12.5")));

    app.get(format!("/admin/stock-adjustments/{}", saved.id))
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .component("admin/stock-adjustments/Show")
        .equals("adjustment.number", saved.number.as_str())
        .equals("items.0.sku", "A")
        .equals("items.0.quantity_change", "12.500");
    app.get("/admin/stock-adjustments")
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .component("admin/stock-adjustments/Index")
        .equals("adjustments.total", 1);

    Ok(())
}

#[laravel::test]
async fn the_form_refuses_what_makes_no_sense_and_says_where(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let warehouse = warehouse_of(&shop, "UTAMA").await?;
    let product = product_of(&shop, "A").await?;
    let post = |body: serde_json::Value| app.post("/admin/stock-adjustments").acting_as(&shop.admin).json(body);
    let line = |change: serde_json::Value| json!({ "product_id": product.id, "quantity_change": change });

    // No lines, no reason, a quantity of zero or with four decimals, a note missing for "other".
    post(json!({ "warehouse_id": warehouse.id, "reason": "count", "items": [] }))
        .await
        .assert_status(422);
    post(json!({ "warehouse_id": warehouse.id, "items": [line(json!(1))] }))
        .await
        .assert_status(422);
    post(json!({ "warehouse_id": warehouse.id, "reason": "gift", "items": [line(json!(1))] }))
        .await
        .assert_status(422);
    post(json!({ "warehouse_id": warehouse.id, "reason": "count", "items": [line(json!(0))] }))
        .await
        .assert_status(422);
    post(json!({ "warehouse_id": warehouse.id, "reason": "count", "items": [line(json!(1.0001))] }))
        .await
        .assert_status(422);
    post(json!({ "warehouse_id": warehouse.id, "reason": "other", "items": [line(json!(1))] }))
        .await
        .assert_status(422);
    // The same product twice.
    post(json!({ "warehouse_id": warehouse.id, "reason": "count", "items": [line(json!(1)), line(json!(2))] }))
        .await
        .assert_status(422);

    let saved = within_tenant_of(&shop.tenant, async || StockAdjustment::query().count().await).await?;
    assert_eq!(saved, 0);
    assert_eq!(balance(&shop, &warehouse, &product).await?, None);

    Ok(())
}

#[laravel::test]
async fn a_refusal_from_the_stock_comes_back_as_a_message_and_foreign_ids_are_unavailable(
    app: Application,
) -> laravel::Result<()> {
    let shop = shop().await?;
    let other = self::shop().await?;
    let warehouse = warehouse_of(&shop, "UTAMA").await?;
    let product = product_of(&shop, "A").await?;
    let foreign_warehouse = warehouse_of(&other, "UTAMA").await?;
    let foreign_product = product_of(&other, "A").await?;

    app.post("/admin/stock-adjustments")
        .acting_as(&shop.admin)
        .header("x-inertia", "true")
        .json(json!({ "warehouse_id": warehouse.id, "reason": "lost", "items": [{ "product_id": product.id, "quantity_change": -1 }] }))
        .await
        .assert_status(303)
        .assert_session_has("error", format!("Stok {} tidak cukup. Tersedia 0.000.", product.name));

    for body in [
        json!({ "warehouse_id": foreign_warehouse.id, "reason": "opening", "items": [{ "product_id": product.id, "quantity_change": 1 }] }),
        json!({ "warehouse_id": warehouse.id, "reason": "opening", "items": [{ "product_id": foreign_product.id, "quantity_change": 1 }] }),
    ] {
        app.post("/admin/stock-adjustments")
            .acting_as(&shop.admin)
            .header("x-inertia", "true")
            .json(body)
            .await
            .assert_status(303);
    }
    let saved = within_tenant_of(&shop.tenant, async || StockAdjustment::query().count().await).await?;
    assert_eq!(saved, 0);

    Ok(())
}

#[laravel::test]
async fn the_pages_are_for_the_tenant_admin_alone_and_show_only_own_documents(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let other = self::shop().await?;
    let warehouse = warehouse_of(&shop, "UTAMA").await?;
    let product = product_of(&shop, "A").await?;
    let foreign_warehouse = warehouse_of(&other, "UTAMA").await?;
    let foreign_product = product_of(&other, "A").await?;
    adjust(&shop, &warehouse, "opening", &[(&product, "1")]).await?;
    let foreign = adjust(&other, &foreign_warehouse, "opening", &[(&foreign_product, "1")]).await?;

    app.get(format!("/admin/stock-adjustments/{}", foreign.id))
        .acting_as(&shop.admin)
        .await
        .assert_status(404);
    app.get("/admin/stock-adjustments")
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .equals("adjustments.total", 1);

    // Matches are found by name, SKU or barcode among the tenant's active products.
    app.get("/admin/stock-adjustments/create?q=produk")
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .component("admin/stock-adjustments/Create")
        .equals("matches.0.sku", "A")
        .equals("matches.0.unit", "pcs");

    let cashier = User::factory().cashier(&shop.tenant).create().await?;
    app.get("/admin/stock-adjustments")
        .acting_as(&cashier)
        .await
        .assert_status(403);
    app.get("/admin/stock-adjustments/create")
        .acting_as(&cashier)
        .await
        .assert_status(403);
    app.post("/admin/stock-adjustments")
        .acting_as(&cashier)
        .json(json!({}))
        .await
        .assert_status(403);
    app.get("/admin/stock-adjustments").await.assert_redirect_to("/login");

    Ok(())
}
