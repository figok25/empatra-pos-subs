use app::actions::{StockChange, StockKind, post_stock_changes};
use app::models::{Product, Stock, StockMovement, Subscription, Tenant, Unit, User, Warehouse, within_tenant};
use laravel::db;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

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

/// Runs `work` as `tenant`, the way a request of that tenant's user would.
async fn within_tenant_of<T>(tenant: &Tenant, work: impl AsyncFnOnce() -> laravel::Result<T>) -> laravel::Result<T> {
    laravel::context::add("tenant_id", tenant.id);

    within_tenant(work).await
}

fn dec(text: &str) -> Decimal {
    text.parse().unwrap()
}

fn change(warehouse: &Warehouse, product: &Product, quantity: &str, kind: StockKind) -> StockChange {
    StockChange {
        warehouse_id: warehouse.id,
        product_id: product.id,
        quantity_change: dec(quantity),
        kind,
        document_type: None,
        document_id: None,
        note: None,
    }
}

/// Posts like a document would: one transaction, inside the tenant's scope.
async fn post(tenant: &Tenant, actor: Option<u64>, changes: Vec<StockChange>) -> laravel::Result<Vec<StockMovement>> {
    db::transaction(async |_| within_tenant_of(tenant, async || post_stock_changes(actor, changes).await).await).await
}

async fn quantity(shop: &Shop, warehouse: &Warehouse, product: &Product) -> laravel::Result<Option<Decimal>> {
    within_tenant_of(&shop.tenant, async || {
        Ok(Stock::query()
            .filter(Stock::warehouse_id.eq(warehouse.id) & Stock::product_id.eq(product.id))
            .first()
            .await?
            .map(|stock| stock.quantity))
    })
    .await
}

async fn movements(shop: &Shop) -> laravel::Result<Vec<StockMovement>> {
    within_tenant_of(&shop.tenant, async || {
        StockMovement::query().order_by(StockMovement::id.asc()).get().await
    })
    .await
}

#[laravel::test]
async fn a_balance_is_made_by_the_first_movement_and_every_change_leaves_a_line(
    _app: Application,
) -> laravel::Result<()> {
    let shop = shop().await?;
    let warehouse = warehouse_of(&shop, "UTAMA").await?;
    let product = product_of(&shop, "A").await?;

    assert_eq!(quantity(&shop, &warehouse, &product).await?, None);

    post(
        &shop.tenant,
        Some(shop.admin.id),
        vec![change(&warehouse, &product, "10", StockKind::Opening)],
    )
    .await?;
    post(
        &shop.tenant,
        Some(shop.admin.id),
        vec![change(&warehouse, &product, "-2.5", StockKind::Sale)],
    )
    .await?;

    assert_eq!(quantity(&shop, &warehouse, &product).await?, Some(dec("7.5")));

    let lines = movements(&shop).await?;
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].kind, "opening");
    assert_eq!(lines[0].quantity_after, dec("10"));
    assert_eq!(lines[1].kind, "sale");
    assert_eq!(lines[1].quantity_change, dec("-2.5"));
    assert_eq!(lines[1].quantity_after, dec("7.5"));
    assert_eq!(lines[1].created_by_id, Some(shop.admin.id));

    // The movements add up to the balance, and there is one balance row for the pair.
    let total = lines.iter().fold(dec("0"), |sum, line| &sum + &line.quantity_change);
    assert_eq!(Some(total), quantity(&shop, &warehouse, &product).await?);
    let rows = within_tenant_of(&shop.tenant, async || Stock::query().count().await).await?;
    assert_eq!(rows, 1);

    Ok(())
}

#[laravel::test]
async fn a_change_that_would_take_a_balance_below_zero_fails_the_whole_post(_app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let warehouse = warehouse_of(&shop, "UTAMA").await?;
    let first = product_of(&shop, "A").await?;
    let second = product_of(&shop, "B").await?;

    post(
        &shop.tenant,
        None,
        vec![
            change(&warehouse, &first, "5", StockKind::Opening),
            change(&warehouse, &second, "1", StockKind::Opening),
        ],
    )
    .await?;

    // The first item alone would be fine; the second asks for more than there is. Nothing of the post stays.
    let refused = post(
        &shop.tenant,
        None,
        vec![
            change(&warehouse, &first, "-5", StockKind::Sale),
            change(&warehouse, &second, "-1.001", StockKind::Sale),
        ],
    )
    .await;

    let message = refused.err().map(|error| error.to_string()).unwrap_or_default();
    assert!(message.contains("Stok Produk B tidak cukup"), "{message}");
    assert_eq!(quantity(&shop, &warehouse, &first).await?, Some(dec("5")));
    assert_eq!(quantity(&shop, &warehouse, &second).await?, Some(dec("1")));
    assert_eq!(movements(&shop).await?.len(), 2);

    // Taking out exactly what is there is allowed and leaves zero.
    post(
        &shop.tenant,
        None,
        vec![change(&warehouse, &second, "-1", StockKind::Sale)],
    )
    .await?;
    assert_eq!(quantity(&shop, &warehouse, &second).await?, Some(dec("0")));

    Ok(())
}

#[laravel::test]
async fn the_same_pair_twice_in_one_post_and_any_order_of_items_give_the_same_result(
    _app: Application,
) -> laravel::Result<()> {
    let shop = shop().await?;
    let warehouse = warehouse_of(&shop, "UTAMA").await?;
    let first = product_of(&shop, "A").await?;
    let second = product_of(&shop, "B").await?;

    post(
        &shop.tenant,
        None,
        vec![
            change(&warehouse, &second, "3", StockKind::Purchase),
            change(&warehouse, &first, "4", StockKind::Purchase),
            change(&warehouse, &second, "2", StockKind::Purchase),
        ],
    )
    .await?;

    assert_eq!(quantity(&shop, &warehouse, &first).await?, Some(dec("4")));
    assert_eq!(quantity(&shop, &warehouse, &second).await?, Some(dec("5")));

    // Lines are written in the lock order (by warehouse, then product), not in the order the caller listed them.
    let lines = movements(&shop).await?;
    let order: Vec<u64> = lines.iter().map(|line| line.product_id).collect();
    assert_eq!(order, vec![first.id, second.id, second.id]);

    Ok(())
}

#[laravel::test]
async fn a_zero_change_or_more_than_three_decimals_is_refused(_app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let warehouse = warehouse_of(&shop, "UTAMA").await?;
    let product = product_of(&shop, "A").await?;

    for amount in ["0", "0.000", "1.0001"] {
        let refused = post(
            &shop.tenant,
            None,
            vec![change(&warehouse, &product, amount, StockKind::Adjustment)],
        )
        .await;
        assert!(refused.is_err(), "{amount} was accepted");
    }
    assert!(movements(&shop).await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn stock_goes_only_to_active_warehouses_and_products_but_a_void_may_undo_into_inactive_ones(
    _app: Application,
) -> laravel::Result<()> {
    let shop = shop().await?;
    let warehouse = warehouse_of(&shop, "UTAMA").await?;
    let product = product_of(&shop, "A").await?;

    post(
        &shop.tenant,
        None,
        vec![change(&warehouse, &product, "5", StockKind::Opening)],
    )
    .await?;

    within_tenant_of(&shop.tenant, async || {
        db::query!("UPDATE warehouses SET is_active = false").update().await?;
        db::query!("UPDATE products SET is_active = false").update().await?;

        Ok(())
    })
    .await?;

    let received = post(
        &shop.tenant,
        None,
        vec![change(&warehouse, &product, "1", StockKind::Purchase)],
    )
    .await;
    assert!(received.is_err());

    post(
        &shop.tenant,
        None,
        vec![change(&warehouse, &product, "-2", StockKind::Void)],
    )
    .await?;
    assert_eq!(quantity(&shop, &warehouse, &product).await?, Some(dec("3")));

    Ok(())
}

#[laravel::test]
async fn another_tenants_warehouse_or_product_is_unavailable(_app: Application) -> laravel::Result<()> {
    let mine = shop().await?;
    let theirs = shop().await?;
    let my_warehouse = warehouse_of(&mine, "UTAMA").await?;
    let my_product = product_of(&mine, "A").await?;
    let their_warehouse = warehouse_of(&theirs, "UTAMA").await?;
    let their_product = product_of(&theirs, "A").await?;

    let foreign_warehouse = post(
        &mine.tenant,
        None,
        vec![change(&their_warehouse, &my_product, "1", StockKind::Opening)],
    )
    .await;
    let foreign_product = post(
        &mine.tenant,
        None,
        vec![change(&my_warehouse, &their_product, "1", StockKind::Opening)],
    )
    .await;

    assert!(foreign_warehouse.is_err() && foreign_product.is_err());
    assert!(movements(&mine).await?.is_empty() && movements(&theirs).await?.is_empty());
    assert_eq!(quantity(&theirs, &their_warehouse, &their_product).await?, None);

    Ok(())
}

#[laravel::test]
async fn the_tables_are_secured_and_the_database_keeps_its_own_rules(_app: Application) -> laravel::Result<()> {
    let one = shop().await?;
    let two = shop().await?;
    let warehouse = warehouse_of(&one, "UTAMA").await?;
    let product = product_of(&one, "A").await?;
    let their_warehouse = warehouse_of(&two, "UTAMA").await?;
    let their_product = product_of(&two, "A").await?;
    post(
        &one.tenant,
        None,
        vec![change(&warehouse, &product, "4", StockKind::Opening)],
    )
    .await?;
    post(
        &two.tenant,
        None,
        vec![change(&their_warehouse, &their_product, "9", StockKind::Opening)],
    )
    .await?;

    let (one_id, mine, mine_product, their_wh, their_pr) = (
        one.tenant.id as i64,
        warehouse.id as i64,
        product.id as i64,
        their_warehouse.id as i64,
        their_product.id as i64,
    );

    // Row-level security: a tenant sees only its own rows, and without a scope sees none.
    let (stocks_seen, movements_seen) = within_tenant_of(&one.tenant, async || {
        let stocks = db::query!("SELECT COUNT(*) FROM stocks")
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        let movements = db::query!("SELECT COUNT(*) FROM stock_movements")
            .scalar::<i64>()
            .await?
            .unwrap_or(0);

        Ok((stocks, movements))
    })
    .await?;
    assert_eq!((stocks_seen, movements_seen), (1, 1));
    let unscoped = db::query!("SELECT COUNT(*) FROM stocks")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    assert!(
        unscoped >= 2,
        "the test connection is a superuser and sees every tenant"
    );

    // The composite keys stop a row from joining a warehouse of one tenant to a product of another.
    let crossed = db::transaction(async |_| {
        db::query!(
            "INSERT INTO stocks (tenant_id, warehouse_id, product_id, quantity, created_at, updated_at) \
             VALUES ({one_id}, {their_wh}, {mine_product}, 1, now(), now())"
        )
        .insert()
        .await
    })
    .await;
    let crossed_product = db::transaction(async |_| {
        db::query!(
            "INSERT INTO stocks (tenant_id, warehouse_id, product_id, quantity, created_at, updated_at) \
             VALUES ({one_id}, {mine}, {their_pr}, 1, now(), now())"
        )
        .insert()
        .await
    })
    .await;
    assert!(crossed.is_err() && crossed_product.is_err());

    // A balance below zero is refused by the database itself.
    let negative = db::transaction(async |_| {
        db::query!("UPDATE stocks SET quantity = -1 WHERE warehouse_id = {mine} AND product_id = {mine_product}")
            .update()
            .await
    })
    .await;
    assert!(negative.is_err());

    // The ledger is append-only for the tenant role: it may add lines, never change or remove them.
    let update = within_tenant_of(&one.tenant, async || {
        db::query!("UPDATE stock_movements SET note = 'x'").update().await
    })
    .await;
    let delete = within_tenant_of(&one.tenant, async || {
        db::query!("DELETE FROM stock_movements").update().await
    })
    .await;
    assert!(update.is_err() && delete.is_err());

    // The kind and the sign are checked by the database too.
    let bad_kind = within_tenant_of(&one.tenant, async || {
        db::query!(
            "INSERT INTO stock_movements (tenant_id, warehouse_id, product_id, kind, quantity_change, quantity_after) \
             VALUES ({one_id}, {mine}, {mine_product}, 'gift', 1, 5)"
        )
        .insert()
        .await
    })
    .await;
    assert!(bad_kind.is_err());

    Ok(())
}

#[laravel::test]
async fn a_warehouse_that_holds_stock_cannot_be_deactivated_until_it_is_empty(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let warehouse = warehouse_of(&shop, "UTAMA").await?;
    let product = product_of(&shop, "A").await?;
    post(
        &shop.tenant,
        None,
        vec![change(&warehouse, &product, "2", StockKind::Opening)],
    )
    .await?;

    app.delete(format!("/admin/warehouses/{}/activation", warehouse.id))
        .acting_as(&shop.admin)
        .header("x-inertia", "true")
        .await
        .assert_status(303)
        .assert_session_has(
            "error",
            "Gudang ini masih menyimpan stok. Kosongkan stoknya lebih dulu, misalnya lewat penyesuaian stok.",
        );
    let still = within_tenant_of(&shop.tenant, async || Warehouse::find(warehouse.id).await)
        .await?
        .unwrap();
    assert!(still.is_active);

    // Emptied (a balance of zero is not stock), the warehouse can be deactivated.
    post(
        &shop.tenant,
        None,
        vec![change(&warehouse, &product, "-2", StockKind::Sale)],
    )
    .await?;
    app.delete(format!("/admin/warehouses/{}/activation", warehouse.id))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();
    let now = within_tenant_of(&shop.tenant, async || Warehouse::find(warehouse.id).await)
        .await?
        .unwrap();
    assert!(!now.is_active);

    Ok(())
}

#[laravel::test]
async fn the_stock_page_lists_own_balances_filters_them_and_is_for_admins_only(
    app: Application,
) -> laravel::Result<()> {
    let shop = shop().await?;
    let other = self::shop().await?;
    let main = warehouse_of(&shop, "UTAMA").await?;
    let branch = warehouse_of(&shop, "CABANG").await?;
    let beras = Product::factory()
        .for_(Product::tenant, &shop.tenant)
        .create()
        .unit_id(shop.unit.id)
        .sku("BRS")
        .name("Beras")
        .await?;
    let gula = product_of(&shop, "GLA").await?;
    post(
        &shop.tenant,
        None,
        vec![
            change(&main, &beras, "5", StockKind::Opening),
            change(&branch, &beras, "2", StockKind::Opening),
            change(&main, &gula, "7", StockKind::Opening),
        ],
    )
    .await?;
    let foreign_warehouse = warehouse_of(&other, "UTAMA").await?;
    let foreign_product = product_of(&other, "ZZZ").await?;
    post(
        &other.tenant,
        None,
        vec![change(&foreign_warehouse, &foreign_product, "1", StockKind::Opening)],
    )
    .await?;

    app.get("/admin/stocks")
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .component("admin/stocks/Index")
        .equals("stocks.total", 3);
    app.get("/admin/stocks?q=beras")
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .equals("stocks.total", 2);
    app.get(format!("/admin/stocks?warehouse={}", branch.id))
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .equals("stocks.total", 1);

    let cashier = User::factory().cashier(&shop.tenant).create().await?;
    app.get("/admin/stocks").acting_as(&cashier).await.assert_status(403);
    app.get("/admin/stocks").await.assert_redirect_to("/login");

    Ok(())
}
