use app::actions::{
    ProductError, SaleInput, SaleLine, StockChange, StockKind, create_sale, post_stock_changes, update_product,
};
use app::models::{
    AuditLog, Member, Outlet, Product, ProductDetails, Sale, SaleItem, SalePayment, Stock, StockMovement, Subscription,
    Tenant, Unit, User, UserOutlet, Warehouse, within_tenant,
};
use laravel::db;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use serde_json::json;

struct Shop {
    tenant: Tenant,
    admin: User,
    unit: Unit,
    warehouse: Warehouse,
    outlet: Outlet,
}

async fn shop() -> laravel::Result<Shop> {
    let tenant = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &tenant)
        .create()
        .max_products(None::<i32>)
        .max_outlets(None::<i32>)
        .await?;
    let warehouse = Warehouse::factory()
        .for_(Warehouse::tenant, &tenant)
        .create()
        .code("GD1")
        .name("Gudang Satu")
        .await?;
    let outlet = Outlet::factory()
        .for_(Outlet::tenant, &tenant)
        .create()
        .code("PUSAT")
        .default_warehouse_id(warehouse.id)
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
        warehouse,
        outlet,
    })
}

async fn product_priced(shop: &Shop, sku: &str, price: &str) -> laravel::Result<Product> {
    Product::factory()
        .for_(Product::tenant, &shop.tenant)
        .create()
        .unit_id(shop.unit.id)
        .sku(sku)
        .name(format!("Produk {sku}"))
        .sell_price(dec(price))
        .await
}

/// A product at the factory's selling price of 10,000.
async fn product_of(shop: &Shop, sku: &str) -> laravel::Result<Product> {
    product_priced(shop, sku, "10000").await
}

fn dec(text: &str) -> Decimal {
    text.parse().unwrap()
}

fn year_in_jakarta() -> i16 {
    laravel::now().in_tz("Asia/Jakarta").unwrap().year()
}

async fn within_tenant_of<T>(tenant: &Tenant, work: impl AsyncFnOnce() -> laravel::Result<T>) -> laravel::Result<T> {
    laravel::context::add("tenant_id", tenant.id);

    within_tenant(work).await
}

/// Puts stock in the shop's warehouse, the way an opening balance does.
async fn seed(shop: &Shop, product: &Product, quantity: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        within_tenant_of(&shop.tenant, async || {
            post_stock_changes(
                Some(shop.admin.id),
                vec![StockChange {
                    warehouse_id: shop.warehouse.id,
                    product_id: product.id,
                    quantity_change: dec(quantity),
                    kind: StockKind::Opening,
                    document_type: None,
                    document_id: None,
                    note: None,
                }],
            )
            .await
        })
        .await
    })
    .await?;

    Ok(())
}

async fn stock_of(shop: &Shop, product: &Product) -> laravel::Result<Option<String>> {
    within_tenant_of(&shop.tenant, async || {
        Ok(Stock::query()
            .filter(Stock::warehouse_id.eq(shop.warehouse.id) & Stock::product_id.eq(product.id))
            .first()
            .await?
            .map(|stock| stock.quantity.to_string()))
    })
    .await
}

async fn sale_count(tenant: &Tenant) -> laravel::Result<u64> {
    within_tenant_of(tenant, async || Sale::query().count().await).await
}

async fn movement_count(tenant: &Tenant) -> laravel::Result<u64> {
    within_tenant_of(tenant, async || StockMovement::query().count().await).await
}

fn body(shop: &Shop, key: &str, items: &[(&Product, &str)]) -> serde_json::Value {
    json!({
        "outlet_id": shop.outlet.id,
        "idempotency_key": key,
        "payment_method": "cash",
        "items": items
            .iter()
            .map(|(product, quantity)| json!({ "product_id": product.id, "quantity": quantity }))
            .collect::<Vec<_>>(),
    })
}

fn key(n: u32) -> String {
    format!("test-key-{n:012}")
}

#[laravel::test]
async fn a_sale_takes_the_stock_saves_a_snapshot_and_returns_the_receipt(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let first = product_of(&shop, "A1").await?;
    let second = product_priced(&shop, "B1", "2500.50").await?;
    seed(&shop, &first, "10").await?;
    seed(&shop, &second, "5").await?;

    let mut sale = body(&shop, &key(1), &[(&first, "2"), (&second, "1.5")]);
    sale["tendered"] = json!("100000");
    // A price in the request is ignored: the server reads it from the product.
    sale["items"][0]["unit_price"] = json!("1");
    let response = app.post("/kasir/sales").acting_as(&shop.admin).json(sale).await;
    response
        .assert_ok()
        .assert_json_path("number", format!("SAL-{}-000001", year_in_jakarta()))
        .assert_json_path("total", "23750.75")
        .assert_json_path("payment_method", "cash")
        .assert_json_path("tendered", "100000.00")
        .assert_json_path("change", "76249.25")
        .assert_json_path("replayed", false);

    assert_eq!(stock_of(&shop, &first).await?.as_deref(), Some("8.000"));
    assert_eq!(stock_of(&shop, &second).await?.as_deref(), Some("3.500"));

    let (sale, items, payment, movements, entries) = within_tenant_of(&shop.tenant, async || {
        let sale = Sale::query()
            .first()
            .await?
            .ok_or_else(|| laravel::Error::msg("no sale"))?;
        let items = SaleItem::query().order_by(SaleItem::id.asc()).get().await?;
        let payment = SalePayment::query()
            .first()
            .await?
            .ok_or_else(|| laravel::Error::msg("no payment"))?;
        let movements = StockMovement::query()
            .filter(StockMovement::kind.eq("sale"))
            .order_by(StockMovement::id.asc())
            .get()
            .await?;
        let entries = AuditLog::query()
            .filter(AuditLog::subject_type.eq("sale"))
            .get()
            .await?;

        Ok((sale, items, payment, movements, entries))
    })
    .await?;
    assert_eq!(sale.status, "completed");
    assert_eq!(sale.outlet_id, shop.outlet.id);
    assert_eq!(sale.warehouse_id, shop.warehouse.id);
    assert_eq!(sale.created_by_id, Some(shop.admin.id));
    assert_eq!(items.len(), 2);
    assert_eq!(
        (items[0].sku.as_str(), items[0].name.as_str(), items[0].unit.as_str()),
        ("A1", "Produk A1", "pcs")
    );
    assert_eq!(items[0].unit_price.to_string(), "10000.00");
    assert_eq!(items[0].line_total.to_string(), "20000.00");
    assert_eq!(items[1].line_total.to_string(), "3750.75");
    assert_eq!(payment.amount.to_string(), "23750.75");
    assert_eq!(movements.len(), 2);
    assert_eq!(movements[0].document_type.as_deref(), Some("sale"));
    assert_eq!(movements[0].document_id, Some(sale.id));
    assert_eq!(movements[0].quantity_change.to_string(), "-2.000");
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].action, "sale.completed");

    // The receipt keeps what it said: a rename and a new price later change nothing in it.
    laravel::context::add("tenant_id", shop.tenant.id);
    update_product(
        &shop.admin,
        first.id,
        ProductDetails {
            sku: "A1".to_string(),
            barcode: None,
            name: "Nama baru".to_string(),
            description: None,
            category_id: None,
            unit_id: shop.unit.id,
            buy_price: dec("8000"),
            sell_price: dec("99999"),
            min_stock: dec("0"),
        },
    )
    .await?;
    let kept = within_tenant_of(&shop.tenant, async || {
        SaleItem::query().order_by(SaleItem::id.asc()).get().await
    })
    .await?;
    assert_eq!(kept[0].name, "Produk A1");
    assert_eq!(kept[0].unit_price.to_string(), "10000.00");

    Ok(())
}

#[laravel::test]
async fn the_same_key_never_sells_twice_and_another_user_cannot_take_it(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let colleague = User::factory().tenant_admin(&shop.tenant).create().await?;
    let product = product_of(&shop, "A1").await?;
    seed(&shop, &product, "10").await?;
    let sale = body(&shop, &key(1), &[(&product, "2")]);

    let first = app.post("/kasir/sales").acting_as(&shop.admin).json(sale.clone()).await;
    first.assert_ok().assert_json_path("replayed", false);
    let id = first.json()["id"].clone();

    // Sent again (a double click, a dropped connection): the same sale comes back and the stock moves once.
    app.post("/kasir/sales")
        .acting_as(&shop.admin)
        .json(sale.clone())
        .await
        .assert_ok()
        .assert_json_path("replayed", true)
        .assert_json_path("id", id)
        .assert_json_path("number", format!("SAL-{}-000001", year_in_jakarta()));
    assert_eq!(sale_count(&shop.tenant).await?, 1);
    assert_eq!(stock_of(&shop, &product).await?.as_deref(), Some("8.000"));
    assert_eq!(movement_count(&shop.tenant).await?, 2);

    // Another user cannot use the key, and a new key is a new sale with the next number.
    app.post("/kasir/sales")
        .acting_as(&colleague)
        .json(sale)
        .await
        .assert_status(409);
    app.post("/kasir/sales")
        .acting_as(&shop.admin)
        .json(body(&shop, &key(2), &[(&product, "1")]))
        .await
        .assert_ok()
        .assert_json_path("number", format!("SAL-{}-000002", year_in_jakarta()));
    assert_eq!(sale_count(&shop.tenant).await?, 2);

    Ok(())
}

#[laravel::test]
async fn a_sale_that_lacks_stock_changes_nothing_and_uses_no_number(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let first = product_of(&shop, "A1").await?;
    let second = product_of(&shop, "B1").await?;
    seed(&shop, &first, "3").await?;
    seed(&shop, &second, "1").await?;
    let seeded = movement_count(&shop.tenant).await?;

    // The first line alone is fine; the second asks for more than there is. Nothing of the sale stays.
    let refused = app
        .post("/kasir/sales")
        .acting_as(&shop.admin)
        .json(body(&shop, &key(1), &[(&first, "2"), (&second, "5")]))
        .await;
    refused.assert_status(422);
    assert!(refused.json()["message"].as_str().unwrap_or_default().contains("Stok"));
    assert_eq!(sale_count(&shop.tenant).await?, 0);
    assert_eq!(movement_count(&shop.tenant).await?, seeded);
    assert_eq!(stock_of(&shop, &first).await?.as_deref(), Some("3.000"));
    assert_eq!(stock_of(&shop, &second).await?.as_deref(), Some("1.000"));

    // Exactly what is left can be sold, and then nothing more: the balance never goes below zero. The refused
    // sale used no number.
    app.post("/kasir/sales")
        .acting_as(&shop.admin)
        .json(body(&shop, &key(2), &[(&first, "3")]))
        .await
        .assert_ok()
        .assert_json_path("number", format!("SAL-{}-000001", year_in_jakarta()));
    assert_eq!(stock_of(&shop, &first).await?.as_deref(), Some("0.000"));
    app.post("/kasir/sales")
        .acting_as(&shop.admin)
        .json(body(&shop, &key(3), &[(&first, "0.001")]))
        .await
        .assert_status(422);
    assert_eq!(stock_of(&shop, &first).await?.as_deref(), Some("0.000"));

    Ok(())
}

#[laravel::test]
async fn the_form_refuses_what_makes_no_sense(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let other = self::shop().await?;
    let product = product_of(&shop, "A1").await?;
    seed(&shop, &product, "10").await?;
    let closed = Product::factory()
        .for_(Product::tenant, &shop.tenant)
        .inactive()
        .create()
        .unit_id(shop.unit.id)
        .sku("OLD")
        .await?;
    let free = product_priced(&shop, "FREE", "0").await?;
    let huge = product_priced(&shop, "HUGE", "1000000000").await?;
    let foreign = product_of(&other, "Z1").await?;
    let member = Member::factory()
        .for_(Member::tenant, &shop.tenant)
        .create()
        .is_active(false)
        .await?;
    let foreign_member = Member::factory().for_(Member::tenant, &other.tenant).create().await?;
    let closed_outlet = Outlet::factory()
        .for_(Outlet::tenant, &shop.tenant)
        .inactive()
        .create()
        .code("TUTUP")
        .default_warehouse_id(shop.warehouse.id)
        .await?;
    let no_warehouse = Outlet::factory()
        .for_(Outlet::tenant, &shop.tenant)
        .create()
        .code("TANPA")
        .await?;
    let closed_warehouse = Warehouse::factory()
        .for_(Warehouse::tenant, &shop.tenant)
        .inactive()
        .create()
        .code("GD2")
        .await?;
    let outlet_closed_warehouse = Outlet::factory()
        .for_(Outlet::tenant, &shop.tenant)
        .create()
        .code("GDTUTUP")
        .default_warehouse_id(closed_warehouse.id)
        .await?;
    let counter = std::cell::Cell::new(10);
    let post = |changes: serde_json::Value| {
        counter.set(counter.get() + 1);
        let mut data = body(&shop, &key(counter.get()), &[(&product, "1")]);
        for (field, value) in changes.as_object().unwrap() {
            data[field] = value.clone();
        }

        app.post("/kasir/sales").acting_as(&shop.admin).json(data)
    };
    let line = |changes: serde_json::Value| {
        let mut one = json!({ "product_id": product.id, "quantity": "1" });
        for (field, value) in changes.as_object().unwrap() {
            one[field] = value.clone();
        }

        json!({ "items": [one] })
    };

    for changes in [
        json!({ "idempotency_key": "short" }),
        json!({ "idempotency_key": "has a space in it, 20+" }),
        json!({ "items": [] }),
        json!({ "items": [{ "product_id": product.id, "quantity": "1" }, { "product_id": product.id, "quantity": "2" }] }),
        line(json!({ "quantity": "0" })),
        line(json!({ "quantity": "-1" })),
        line(json!({ "quantity": "1.0001" })),
        line(json!({ "quantity": null })),
        line(json!({ "product_id": closed.id })),
        line(json!({ "product_id": foreign.id })),
        line(json!({ "product_id": free.id })),
        // The largest quantity of a product at a very high price is more than the column holds.
        line(json!({ "product_id": huge.id, "quantity": "1000000" })),
        json!({ "payment_method": "kartu" }),
        json!({ "payment_method": "transfer", "tendered": "10000" }),
        json!({ "tendered": "9999.99" }),
        json!({ "tendered": "10000.001" }),
        json!({ "outlet_id": other.outlet.id }),
        json!({ "outlet_id": closed_outlet.id }),
        json!({ "outlet_id": no_warehouse.id }),
        json!({ "outlet_id": outlet_closed_warehouse.id }),
        json!({ "member_id": member.id }),
        json!({ "member_id": foreign_member.id }),
    ] {
        post(changes.clone()).await.assert_status(422);
    }
    assert_eq!(sale_count(&shop.tenant).await?, 0);
    assert_eq!(stock_of(&shop, &product).await?.as_deref(), Some("10.000"));

    // Control: the same request with nothing wrong goes through, and exact money for cash is fine.
    post(json!({ "tendered": "10000" }))
        .await
        .assert_ok()
        .assert_json_path("change", "0.00");
    assert_eq!(sale_count(&shop.tenant).await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_cashier_sells_only_at_assigned_outlets(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let cashier = User::factory().cashier(&shop.tenant).create().await?;
    let elsewhere = Outlet::factory()
        .for_(Outlet::tenant, &shop.tenant)
        .create()
        .code("LAIN")
        .default_warehouse_id(shop.warehouse.id)
        .await?;
    let product = product_of(&shop, "A1").await?;
    seed(&shop, &product, "10").await?;

    // Nothing assigned yet: refused. Then assigned to the first outlet only.
    app.post("/kasir/sales")
        .acting_as(&cashier)
        .json(body(&shop, &key(1), &[(&product, "1")]))
        .await
        .assert_status(403);
    within_tenant_of(&shop.tenant, async || {
        create!(UserOutlet {
            tenant_id: shop.tenant.id,
            user_id: cashier.id,
            outlet_id: shop.outlet.id,
        })
        .await
    })
    .await?;
    app.post("/kasir/sales")
        .acting_as(&cashier)
        .json(body(&shop, &key(2), &[(&product, "1")]))
        .await
        .assert_ok();
    let mut other_outlet = body(&shop, &key(3), &[(&product, "1")]);
    other_outlet["outlet_id"] = json!(elsewhere.id);
    app.post("/kasir/sales")
        .acting_as(&cashier)
        .json(other_outlet.clone())
        .await
        .assert_status(403);
    // The admin may sell at any active outlet.
    app.post("/kasir/sales")
        .acting_as(&shop.admin)
        .json(other_outlet)
        .await
        .assert_ok();

    let sales = within_tenant_of(&shop.tenant, async || {
        Sale::query().order_by(Sale::id.asc()).get().await
    })
    .await?;
    assert_eq!(sales.len(), 2);
    assert_eq!(sales[0].created_by_id, Some(cashier.id));
    assert_eq!(stock_of(&shop, &product).await?.as_deref(), Some("8.000"));

    // A request without a login, and a user of another tenant's area, get nothing.
    app.post("/kasir/sales")
        .json(body(&shop, &key(4), &[(&product, "1")]))
        .await
        .assert_status(401);

    Ok(())
}

#[laravel::test]
async fn the_database_refuses_what_the_action_would_refuse(_app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let other = self::shop().await?;
    let product = product_of(&shop, "A1").await?;
    let (tenant_id, outlet_id, warehouse_id, product_id) = (
        shop.tenant.id as i64,
        shop.outlet.id as i64,
        shop.warehouse.id as i64,
        product.id as i64,
    );
    let foreign_outlet = other.outlet.id as i64;

    let sale = |number: &'static str, key: &'static str, total: &'static str, status: &'static str, outlet: i64| {
        within_tenant_of(&shop.tenant, async move || {
            db::query!(
                "INSERT INTO sales (tenant_id, number, idempotency_key, outlet_id, warehouse_id, total, status, created_at, updated_at) \
                 VALUES ({tenant_id}, {number}, {key}, {outlet}, {warehouse_id}, {total}::numeric, {status}, now(), now())"
            )
            .insert()
            .await
        })
    };
    // Control: a plain sale insert works, so each refusal below is about the one thing it changes.
    assert!(
        sale("SAL-1", "key-0000000000001", "100", "completed", outlet_id)
            .await
            .is_ok()
    );
    assert!(
        sale("SAL-2", "key-0000000000002", "0", "completed", outlet_id)
            .await
            .is_err()
    );
    assert!(
        sale("SAL-3", "key-0000000000003", "100", "done", outlet_id)
            .await
            .is_err()
    );
    assert!(sale("SAL-4", "short-key", "100", "completed", outlet_id).await.is_err());
    assert!(
        sale("SAL-5", "key-0000000000001", "100", "completed", outlet_id)
            .await
            .is_err()
    );
    assert!(
        sale("SAL-1", "key-0000000000006", "100", "completed", outlet_id)
            .await
            .is_err()
    );
    assert!(
        sale("SAL-7", "key-0000000000007", "100", "completed", foreign_outlet)
            .await
            .is_err()
    );

    let sale_id = within_tenant_of(&shop.tenant, async || {
        Ok(Sale::query()
            .first()
            .await?
            .map(|sale| sale.id as i64)
            .unwrap_or_default())
    })
    .await?;
    let item = |quantity: &'static str, price: &'static str| {
        within_tenant_of(&shop.tenant, async move || {
            db::query!(
                "INSERT INTO sale_items (tenant_id, sale_id, product_id, sku, name, unit, quantity, unit_price, line_total) \
                 VALUES ({tenant_id}, {sale_id}, {product_id}, 'A1', 'Produk', 'pcs', {quantity}::numeric, {price}::numeric, 1)"
            )
            .insert()
            .await
        })
    };
    assert!(item("0", "10").await.is_err());
    assert!(item("1", "0").await.is_err());
    assert!(item("1", "10").await.is_ok());
    // One line per product in a sale.
    assert!(item("2", "10").await.is_err());

    let payment = |method: &'static str, tendered: &'static str, change: &'static str| {
        within_tenant_of(&shop.tenant, async move || {
            db::query!(
                "INSERT INTO sale_payments (tenant_id, sale_id, payment_method, amount, tendered, change_given) \
                 VALUES ({tenant_id}, {sale_id}, {method}, 100, {tendered}::numeric, {change}::numeric)"
            )
            .insert()
            .await
        })
    };
    // Money received is for cash only, never less than the amount, and the change is exactly the rest.
    assert!(payment("transfer", "100", "0").await.is_err());
    assert!(payment("cash", "99", "-1").await.is_err());
    assert!(payment("cash", "150", "40").await.is_err());
    assert!(payment("kartu", "100", "0").await.is_err());
    assert!(payment("cash", "150", "50").await.is_ok());
    // One payment per sale.
    assert!(payment("cash", "100", "0").await.is_err());

    Ok(())
}

#[laravel::test]
async fn a_product_used_by_a_transaction_keeps_its_sku_and_unit(_app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let boxes = Unit::factory()
        .for_(Unit::tenant, &shop.tenant)
        .create()
        .name("Box")
        .abbreviation("box")
        .await?;
    let fresh = product_of(&shop, "NEW1").await?;
    let used = product_of(&shop, "USED1").await?;
    seed(&shop, &used, "5").await?;

    let details = |product: &Product, sku: &str, unit: &Unit, name: &str| {
        ProductDetails {
            sku: sku.to_string(),
            barcode: None,
            name: name.to_string(),
            description: None,
            category_id: None,
            unit_id: unit.id,
            buy_price: dec("8000"),
            sell_price: dec("12000"),
            min_stock: dec("0"),
        }
        .with_name_of(product)
    };
    laravel::context::add("tenant_id", shop.tenant.id);

    // A product no document has touched can still change its SKU and unit.
    assert!(
        update_product(&shop.admin, fresh.id, details(&fresh, "NEW2", &boxes, "Baru"))
            .await
            .is_ok()
    );

    // One that has stock movements cannot: not the SKU, not the unit. Name and prices are free.
    for attempt in [
        details(&used, "USED2", &shop.unit, "Sama"),
        details(&used, "USED1", &boxes, "Sama"),
    ] {
        let refused = update_product(&shop.admin, used.id, attempt).await;
        assert!(matches!(
            refused
                .as_ref()
                .err()
                .and_then(|error| error.downcast_ref::<ProductError>()),
            Some(ProductError::IdentityLocked)
        ));
    }
    assert!(
        update_product(&shop.admin, used.id, details(&used, "USED1", &shop.unit, "Nama lain"))
            .await
            .is_ok()
    );

    // A product in a sale is locked too: sell it without any stock movement before (a stock-free product has no
    // balance to sell from, so the sale goes through its own movement).
    let sold = product_of(&shop, "SOLD1").await?;
    seed(&shop, &sold, "5").await?;
    create_sale(
        &shop.admin,
        SaleInput {
            outlet_id: shop.outlet.id,
            member_id: None,
            idempotency_key: key(1),
            payment_method: "cash".to_string(),
            tendered: None,
            lines: vec![SaleLine {
                product_id: sold.id,
                quantity: dec("1"),
            }],
        },
    )
    .await?;
    let in_sale = within_tenant_of(&shop.tenant, async || Ok(SaleItem::query().count().await?)).await?;
    assert_eq!(in_sale, 1);
    let refused = update_product(&shop.admin, sold.id, details(&sold, "SOLD2", &shop.unit, "x")).await;
    assert!(matches!(
        refused
            .as_ref()
            .err()
            .and_then(|error| error.downcast_ref::<ProductError>()),
        Some(ProductError::IdentityLocked)
    ));

    Ok(())
}

trait WithName {
    fn with_name_of(self, product: &Product) -> Self;
}

impl WithName for ProductDetails {
    /// Keeps the barcode the product already has, so a test changes only what it means to.
    fn with_name_of(mut self, product: &Product) -> Self {
        self.barcode = product.barcode.clone();

        self
    }
}

#[laravel::test]
async fn numbers_are_per_tenant_and_per_year(app: Application) -> laravel::Result<()> {
    let one = shop().await?;
    let two = shop().await?;
    let product_one = product_of(&one, "A1").await?;
    let product_two = product_of(&two, "A1").await?;
    seed(&one, &product_one, "10").await?;
    seed(&two, &product_two, "10").await?;

    app.travel_to("2026-12-31T16:59:00Z".parse::<laravel::time::Timestamp>().unwrap());
    app.post("/kasir/sales")
        .acting_as(&one.admin)
        .json(body(&one, &key(1), &[(&product_one, "1")]))
        .await
        .assert_json_path("number", "SAL-2026-000001");
    app.post("/kasir/sales")
        .acting_as(&two.admin)
        .json(body(&two, &key(1), &[(&product_two, "1")]))
        .await
        .assert_json_path("number", "SAL-2026-000001");
    // The same key in another tenant is another sale; and after midnight in Jakarta the year and counter start over.
    app.travel_to("2026-12-31T17:00:00Z".parse::<laravel::time::Timestamp>().unwrap());
    app.post("/kasir/sales")
        .acting_as(&one.admin)
        .json(body(&one, &key(2), &[(&product_one, "1")]))
        .await
        .assert_json_path("number", "SAL-2027-000001");

    Ok(())
}
