use app::models::{AuditLog, Category, Product, ProductPriceChange, Subscription, Tenant, Unit, User, within_tenant};
use laravel::db;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

struct Shop {
    tenant: Tenant,
    admin: User,
    unit: Unit,
}

/// A tenant on a running trial whose plan allows `max_products` active products (`None` is unlimited), with one
/// unit ready for its products.
async fn shop(max_products: Option<i32>) -> laravel::Result<Shop> {
    let tenant = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &tenant)
        .create()
        .max_products(max_products)
        .plan_name("Starter")
        .await?;

    Ok(Shop {
        admin: User::factory().tenant_admin(&tenant).create().await?,
        unit: unit_of(&tenant, "Pieces", "pcs").await?,
        tenant,
    })
}

async fn unit_of(tenant: &Tenant, name: &str, abbreviation: &str) -> laravel::Result<Unit> {
    Unit::factory()
        .for_(Unit::tenant, tenant)
        .create()
        .name(name)
        .abbreviation(abbreviation)
        .await
}

async fn category_of(tenant: &Tenant, name: &str) -> laravel::Result<Category> {
    Category::factory()
        .for_(Category::tenant, tenant)
        .create()
        .name(name)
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

/// The fields of the product form with prices of 8,000 and 10,000.
fn fields(sku: &str, name: &str, unit_id: u64) -> Vec<(&'static str, String)> {
    vec![
        ("sku", sku.to_string()),
        ("name", name.to_string()),
        ("unit_id", unit_id.to_string()),
        ("buy_price", "8000".to_string()),
        ("sell_price", "10000".to_string()),
        ("min_stock", "0".to_string()),
    ]
}

fn with(mut base: Vec<(&'static str, String)>, key: &'static str, value: &str) -> Vec<(&'static str, String)> {
    base.retain(|(existing, _)| *existing != key);
    base.push((key, value.to_string()));

    base
}

/// Runs `work` as `tenant`, the way a request of that tenant's user would.
async fn within_tenant_of<T>(tenant: &Tenant, work: impl AsyncFnOnce() -> laravel::Result<T>) -> laravel::Result<T> {
    laravel::context::add("tenant_id", tenant.id);

    within_tenant(work).await
}

async fn products_of(tenant: &Tenant) -> laravel::Result<Vec<Product>> {
    within_tenant_of(tenant, async || {
        Product::query().order_by(Product::id.asc()).get().await
    })
    .await
}

async fn trail_of(tenant: &Tenant, product: &Product) -> laravel::Result<Vec<ProductPriceChange>> {
    within_tenant_of(tenant, async || {
        ProductPriceChange::query()
            .filter(ProductPriceChange::product_id.eq(product.id))
            .order_by(ProductPriceChange::id.asc())
            .get()
            .await
    })
    .await
}

#[laravel::test]
async fn an_admin_sees_only_their_own_products_and_the_usage_of_the_plan(app: Application) -> laravel::Result<()> {
    let shop = shop(Some(5)).await?;
    let other = self::shop(None).await?;
    product_of(&shop, "B-KOPI").await?;
    product_of(&shop, "A-TEH").await?;
    product_of(&other, "MILIK-LAIN").await?;

    app.get("/admin/products")
        .acting_as(&shop.admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/products/Index")
        .equals("products.total", 2)
        .has_count("products.data", 2)
        .equals("products.data.0.sku", "A-TEH")
        .equals("usage.active", 2)
        .equals("usage.max", 5);

    Ok(())
}

#[laravel::test]
async fn the_list_searches_name_code_and_barcode_filters_status_and_pages_by_25(
    app: Application,
) -> laravel::Result<()> {
    let shop = shop(None).await?;
    for number in 0..26 {
        product_of(&shop, &format!("P-{number:02}")).await?;
    }
    Product::factory()
        .for_(Product::tenant, &shop.tenant)
        .inactive()
        .create()
        .unit_id(shop.unit.id)
        .sku("TUTUP")
        .name("Teh Botol")
        .barcode("8991234567890")
        .await?;

    app.get("/admin/products")
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .equals("products.total", 27)
        .has_count("products.data", 25);
    app.get("/admin/products?page=2")
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .has_count("products.data", 2);
    for query in ["teh", "tutup", "8991234"] {
        app.get(format!("/admin/products?q={query}"))
            .acting_as(&shop.admin)
            .await
            .assert_inertia()
            .equals("products.total", 1)
            .equals("products.data.0.sku", "TUTUP");
    }
    app.get("/admin/products?status=nonaktif")
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .equals("products.total", 1);

    Ok(())
}

#[laravel::test]
async fn an_admin_adds_a_product_and_the_first_line_of_the_price_trail_is_written(
    app: Application,
) -> laravel::Result<()> {
    let shop = shop(Some(3)).await?;
    let category = category_of(&shop.tenant, "Minuman").await?;

    let mut form = with(
        fields("kopi-01", "Kopi Susu", shop.unit.id),
        "category_id",
        &category.id.to_string(),
    );
    form.push(("barcode", "8991111000011".to_string()));
    form.push(("min_stock", "2.5".to_string()));
    form.push(("tenant_id", "999".to_string()));
    app.post("/admin/products")
        .acting_as(&shop.admin)
        .form(form)
        .await
        .assert_redirect();

    let products = products_of(&shop.tenant).await?;
    assert_eq!(products.len(), 1);
    let product = &products[0];
    assert_eq!(product.sku, "KOPI-01");
    assert_eq!(product.tenant_id, shop.tenant.id);
    assert_eq!(product.category_id, Some(category.id));
    assert_eq!(product.unit_id, shop.unit.id);
    assert_eq!(product.buy_price, Decimal::from(8000));
    assert_eq!(product.sell_price, Decimal::from(10000));
    assert_eq!(product.min_stock.to_string(), "2.500");
    assert!(product.is_active);

    let trail = trail_of(&shop.tenant, product).await?;
    assert_eq!(trail.len(), 1);
    assert_eq!(trail[0].old_buy_price, None);
    assert_eq!(trail[0].new_sell_price, Decimal::from(10000));
    assert_eq!(trail[0].changed_by_id, Some(shop.admin.id));

    Ok(())
}

#[laravel::test]
async fn a_code_is_unique_within_a_tenant_but_not_across_tenants(app: Application) -> laravel::Result<()> {
    let shop = shop(None).await?;
    let other = self::shop(None).await?;
    product_of(&shop, "KOPI-01").await?;

    app.post("/admin/products")
        .acting_as(&shop.admin)
        .header("x-inertia", "true")
        .form(fields("kopi-01", "Kembar", shop.unit.id))
        .await
        .assert_status(303)
        .assert_session_has("error", "Kode produk sudah dipakai produk lain.");
    app.post("/admin/products")
        .acting_as(&other.admin)
        .form(fields("KOPI-01", "Punya Tenant Lain", other.unit.id))
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn a_barcode_is_unique_when_given_and_optional_otherwise(app: Application) -> laravel::Result<()> {
    let shop = shop(None).await?;
    let other = self::shop(None).await?;

    for sku in ["A", "B"] {
        app.post("/admin/products")
            .acting_as(&shop.admin)
            .form(fields(sku, sku, shop.unit.id))
            .await
            .assert_redirect();
    }
    app.post("/admin/products")
        .acting_as(&shop.admin)
        .form(with(fields("C", "C", shop.unit.id), "barcode", "8990001"))
        .await
        .assert_redirect();

    app.post("/admin/products")
        .acting_as(&shop.admin)
        .header("x-inertia", "true")
        .form(with(fields("D", "D", shop.unit.id), "barcode", "8990001"))
        .await
        .assert_status(303)
        .assert_session_has("error", "Barcode sudah dipakai produk lain.");
    app.post("/admin/products")
        .acting_as(&other.admin)
        .form(with(fields("D", "D", other.unit.id), "barcode", "8990001"))
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn the_form_errors_are_in_indonesian_with_the_labels_of_the_form(app: Application) -> laravel::Result<()> {
    let shop = shop(None).await?;

    app.post("/admin/products")
        .acting_as(&shop.admin)
        .json(serde_json::json!({ "sku": "", "name": "" }))
        .await
        .assert_status(422)
        .assert_json_path("errors.sku.0", "Kode produk wajib diisi.")
        .assert_json_path("errors.name.0", "Nama produk wajib diisi.")
        .assert_json_path("errors.unit_id.0", "Satuan wajib diisi.")
        .assert_json_path("errors.buy_price.0", "Harga beli wajib diisi.")
        .assert_json_path("errors.sell_price.0", "Harga jual wajib diisi.")
        .assert_json_path("errors.min_stock.0", "Stok minimum wajib diisi.");

    app.post("/admin/products")
        .acting_as(&shop.admin)
        .json(serde_json::json!({
            "sku": "A", "name": "A", "unit_id": shop.unit.id,
            "buy_price": -1, "sell_price": 10.123, "min_stock": 1.2345
        }))
        .await
        .assert_status(422)
        .assert_json_path("errors.buy_price.0", "Harga beli minimal 0.")
        .assert_json_path("errors.sell_price.0", "Harga jual maksimal 2 angka di belakang koma.")
        .assert_json_path("errors.min_stock.0", "Stok minimum maksimal 3 angka di belakang koma.");

    Ok(())
}

#[laravel::test]
async fn a_product_takes_only_an_active_category_and_unit_of_its_own_tenant(app: Application) -> laravel::Result<()> {
    let shop = shop(None).await?;
    let other = self::shop(None).await?;
    let closed_category = Category::factory()
        .for_(Category::tenant, &shop.tenant)
        .inactive()
        .create()
        .name("Tutup")
        .await?;
    let closed_unit = Unit::factory()
        .for_(Unit::tenant, &shop.tenant)
        .inactive()
        .create()
        .name("Lama")
        .abbreviation("lm")
        .await?;
    let their_category = category_of(&other.tenant, "Asing").await?;

    for category in [closed_category.id, their_category.id, 999_999] {
        app.post("/admin/products")
            .acting_as(&shop.admin)
            .header("x-inertia", "true")
            .form(with(
                fields("A", "A", shop.unit.id),
                "category_id",
                &category.to_string(),
            ))
            .await
            .assert_status(303)
            .assert_session_has("error", "Kategori tidak ditemukan atau sudah tidak aktif.");
    }
    for unit in [closed_unit.id, other.unit.id, 999_999] {
        app.post("/admin/products")
            .acting_as(&shop.admin)
            .header("x-inertia", "true")
            .form(fields("A", "A", unit))
            .await
            .assert_status(303)
            .assert_session_has("error", "Satuan tidak ditemukan atau sudah tidak aktif.");
    }
    assert!(products_of(&shop.tenant).await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn a_product_keeps_a_category_and_unit_that_were_deactivated_but_cannot_switch_to_one(
    app: Application,
) -> laravel::Result<()> {
    let shop = shop(None).await?;
    let category = category_of(&shop.tenant, "Minuman").await?;
    let spare = category_of(&shop.tenant, "Cadangan").await?;
    let product = Product::factory()
        .for_(Product::tenant, &shop.tenant)
        .create()
        .unit_id(shop.unit.id)
        .category_id(category.id)
        .sku("KOPI")
        .await?;

    // Both the category and the unit are deactivated after the product took them.
    app.delete(format!("/admin/categories/{}/activation", category.id))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();
    app.delete(format!("/admin/units/{}/activation", shop.unit.id))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();

    // The edit page still offers them, and saving with them still works.
    app.get(format!("/admin/products/{}/edit", product.id))
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .has_count("categories", 2)
        .has_count("units", 1);
    app.put(format!("/admin/products/{}", product.id))
        .acting_as(&shop.admin)
        .form(with(
            with(
                fields("KOPI", "Kopi baru", shop.unit.id),
                "category_id",
                &category.id.to_string(),
            ),
            "min_stock",
            "1",
        ))
        .await
        .assert_redirect();

    // A new product, or a switch to the closed category, is refused.
    app.delete(format!("/admin/categories/{}/activation", spare.id))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();
    app.put(format!("/admin/products/{}", product.id))
        .acting_as(&shop.admin)
        .header("x-inertia", "true")
        .form(with(
            fields("KOPI", "Kopi baru", shop.unit.id),
            "category_id",
            &spare.id.to_string(),
        ))
        .await
        .assert_status(303)
        .assert_session_has("error", "Kategori tidak ditemukan atau sudah tidak aktif.");
    app.post("/admin/products")
        .acting_as(&shop.admin)
        .header("x-inertia", "true")
        .form(fields("BARU", "Baru", shop.unit.id))
        .await
        .assert_status(303)
        .assert_session_has("error", "Satuan tidak ditemukan atau sudah tidak aktif.");

    Ok(())
}

#[laravel::test]
async fn the_plan_limit_stops_a_new_product_and_names_the_limit_and_the_plan(app: Application) -> laravel::Result<()> {
    let shop = shop(Some(1)).await?;
    product_of(&shop, "A").await?;

    app.post("/admin/products")
        .acting_as(&shop.admin)
        .header("x-inertia", "true")
        .form(fields("B", "B", shop.unit.id))
        .await
        .assert_status(303)
        .assert_session_has(
            "error",
            "Batas produk paket Starter sudah tercapai (1). Nonaktifkan yang tidak dipakai, atau perpanjang atau pilih paket.",
        );
    assert_eq!(products_of(&shop.tenant).await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn deactivating_frees_room_reactivating_counts_and_an_over_limit_tenant_keeps_its_products(
    app: Application,
) -> laravel::Result<()> {
    let shop = shop(Some(1)).await?;
    let first = product_of(&shop, "A").await?;

    app.delete(format!("/admin/products/{}/activation", first.id))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();
    app.post("/admin/products")
        .acting_as(&shop.admin)
        .form(fields("B", "B", shop.unit.id))
        .await
        .assert_redirect();
    app.post(format!("/admin/products/{}/activation", first.id))
        .acting_as(&shop.admin)
        .header("x-inertia", "true")
        .await
        .assert_status(303)
        .assert_session_present("error");

    // Over the limit (two active under a plan of one): still editable and deactivatable, not extendable.
    let crowded = self::shop(Some(1)).await?;
    let kept = product_of(&crowded, "X").await?;
    product_of(&crowded, "Y").await?;
    app.post("/admin/products")
        .acting_as(&crowded.admin)
        .header("x-inertia", "true")
        .form(fields("Z", "Z", crowded.unit.id))
        .await
        .assert_status(303);
    app.put(format!("/admin/products/{}", kept.id))
        .acting_as(&crowded.admin)
        .form(fields("X", "Nama Baru", crowded.unit.id))
        .await
        .assert_redirect();
    app.delete(format!("/admin/products/{}/activation", kept.id))
        .acting_as(&crowded.admin)
        .await
        .assert_redirect();
    assert_eq!(products_of(&crowded.tenant).await?.len(), 2);

    Ok(())
}

#[laravel::test]
async fn a_price_change_adds_a_line_to_the_trail_and_an_audit_entry_but_other_edits_do_not(
    app: Application,
) -> laravel::Result<()> {
    let shop = shop(None).await?;
    app.post("/admin/products")
        .acting_as(&shop.admin)
        .form(fields("KOPI", "Kopi", shop.unit.id))
        .await
        .assert_redirect();
    let product = products_of(&shop.tenant).await?.remove(0);

    // A new name changes no price: no new line, no audit entry.
    app.put(format!("/admin/products/{}", product.id))
        .acting_as(&shop.admin)
        .form(fields("KOPI", "Kopi Susu", shop.unit.id))
        .await
        .assert_redirect();
    assert_eq!(trail_of(&shop.tenant, &product).await?.len(), 1);

    // Only the selling price changes.
    app.put(format!("/admin/products/{}", product.id))
        .acting_as(&shop.admin)
        .form(with(fields("KOPI", "Kopi Susu", shop.unit.id), "sell_price", "12500"))
        .await
        .assert_redirect();

    let trail = trail_of(&shop.tenant, &product).await?;
    assert_eq!(trail.len(), 2);
    assert_eq!(trail[1].old_buy_price, Some(Decimal::from(8000)));
    assert_eq!(trail[1].new_buy_price, Decimal::from(8000));
    assert_eq!(trail[1].old_sell_price, Some(Decimal::from(10000)));
    assert_eq!(trail[1].new_sell_price, Decimal::from(12500));
    assert_eq!(trail[1].changed_by_id, Some(shop.admin.id));

    let entries = within_tenant_of(&shop.tenant, async || {
        AuditLog::query()
            .filter(AuditLog::subject_type.eq("product"))
            .get()
            .await
    })
    .await?;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].action, "product.price_changed");
    assert_eq!(entries[0].details["new_sell_price"], "12500.00");
    assert_eq!(entries[0].details["old_sell_price"], "10000.00");

    // The edit page shows the trail, newest first, with the name of who changed it.
    app.get(format!("/admin/products/{}/edit", product.id))
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .has_count("price_changes", 2)
        .equals("price_changes.0.new_sell_price", "12500.00")
        .equals("price_changes.0.changed_by", shop.admin.name.as_str());

    Ok(())
}

#[laravel::test]
async fn another_tenants_product_is_a_404_and_stays_untouched(app: Application) -> laravel::Result<()> {
    let shop = shop(None).await?;
    let other = self::shop(None).await?;
    let theirs = product_of(&other, "KOPI").await?;

    app.get(format!("/admin/products/{}/edit", theirs.id))
        .acting_as(&shop.admin)
        .await
        .assert_not_found();
    app.put(format!("/admin/products/{}", theirs.id))
        .acting_as(&shop.admin)
        .form(with(fields("KOPI", "Dibajak", shop.unit.id), "sell_price", "1"))
        .await
        .assert_not_found();
    app.delete(format!("/admin/products/{}/activation", theirs.id))
        .acting_as(&shop.admin)
        .await
        .assert_not_found();
    app.post(format!("/admin/products/{}/activation", theirs.id))
        .acting_as(&shop.admin)
        .await
        .assert_not_found();

    let still = within_tenant_of(&other.tenant, async || Product::find(theirs.id).await)
        .await?
        .unwrap();
    assert_eq!(still.name, theirs.name);
    assert_eq!(still.sell_price, Decimal::from(10000));
    assert!(still.is_active);
    assert_eq!(trail_of(&other.tenant, &theirs).await?.len(), 0);

    Ok(())
}

#[laravel::test]
async fn deactivating_and_reactivating_a_product_is_audited_once(app: Application) -> laravel::Result<()> {
    let shop = shop(None).await?;
    let product = product_of(&shop, "KOPI").await?;

    app.delete(format!("/admin/products/{}/activation", product.id))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();
    app.delete(format!("/admin/products/{}/activation", product.id))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();
    app.post(format!("/admin/products/{}/activation", product.id))
        .acting_as(&shop.admin)
        .await
        .assert_redirect();

    let entries = within_tenant_of(&shop.tenant, async || {
        AuditLog::query()
            .filter(AuditLog::subject_type.eq("product"))
            .order_by(AuditLog::id.asc())
            .get()
            .await
    })
    .await?;
    let actions: Vec<&str> = entries.iter().map(|entry| entry.action.as_str()).collect();
    assert_eq!(actions, ["product.deactivated", "product.activated"]);
    assert_eq!(entries[0].actor_id, Some(shop.admin.id));

    Ok(())
}

#[laravel::test]
async fn only_the_tenant_admin_with_a_live_subscription_manages_products(app: Application) -> laravel::Result<()> {
    let shop = shop(None).await?;
    let cashier = User::factory().cashier(&shop.tenant).create().await?;
    app.get("/admin/products").acting_as(&cashier).await.assert_forbidden();
    app.post("/admin/products")
        .acting_as(&cashier)
        .form(fields("X", "X", shop.unit.id))
        .await
        .assert_forbidden();

    let lapsed = Tenant::factory().create().await?;
    Subscription::factory()
        .for_(Subscription::tenant, &lapsed)
        .ended_days_ago(30)
        .create()
        .await?;
    let admin = User::factory().tenant_admin(&lapsed).create().await?;
    app.get("/admin/products").acting_as(&admin).await.assert_status(402);

    Ok(())
}

// What the database itself guarantees.

#[laravel::test]
async fn the_tenant_role_sees_only_its_own_products_and_cannot_write_for_others(
    _app: Application,
) -> laravel::Result<()> {
    let one = self::shop(None).await?;
    let two = self::shop(None).await?;
    let mine = product_of(&one, "A").await?;
    product_of(&two, "B").await?;
    let (one_id, two_id, mine_id, unit_two) = (
        one.tenant.id as i64,
        two.tenant.id as i64,
        mine.id as i64,
        two.unit.id as i64,
    );

    let without_scope = db::transaction(async |_| {
        db::query!("SET LOCAL ROLE empatra_app").statement().await?;

        Ok(db::query!("SELECT COUNT(*) FROM products")
            .scalar::<i64>()
            .await?
            .unwrap_or(0))
    })
    .await?;
    assert_eq!(without_scope, 0);
    assert_eq!(
        within_tenant_of(&one.tenant, async || Product::query().count().await).await?,
        1
    );

    let for_other = within_tenant_of(&one.tenant, async || {
        db::query!("INSERT INTO products (tenant_id, sku, name, unit_id, buy_price, sell_price) VALUES ({two_id}, 'X', 'X', {unit_two}, 1, 1)")
            .insert()
            .await?;

        Ok(())
    })
    .await;
    assert!(for_other.is_err());

    // The trail is append-only for the tenant role: it may add lines, never change or remove them.
    let append = within_tenant_of(&one.tenant, async || {
        db::query!("INSERT INTO product_price_changes (tenant_id, product_id, new_buy_price, new_sell_price) VALUES ({one_id}, {mine_id}, 1, 1)")
            .insert()
            .await?;

        Ok(())
    })
    .await;
    assert!(append.is_ok());
    let update = within_tenant_of(&one.tenant, async || {
        db::query!("UPDATE product_price_changes SET new_sell_price = 2")
            .update()
            .await
    })
    .await;
    let delete = within_tenant_of(&one.tenant, async || {
        db::query!("DELETE FROM product_price_changes").update().await
    })
    .await;
    assert!(update.is_err() && delete.is_err());

    Ok(())
}

#[laravel::test]
async fn the_composite_keys_stop_a_product_from_pointing_at_another_tenants_rows(
    _app: Application,
) -> laravel::Result<()> {
    let one = self::shop(None).await?;
    let two = self::shop(None).await?;
    let mine = product_of(&one, "A").await?;
    let theirs = product_of(&two, "B").await?;
    let their_category = category_of(&two.tenant, "Asing").await?;
    let (mine_id, their_unit, their_category_id, their_product) = (
        mine.id as i64,
        two.unit.id as i64,
        their_category.id as i64,
        theirs.id as i64,
    );
    let one_id = one.tenant.id as i64;

    // Superuser skips row-level security, so only the foreign keys can refuse these.
    let unit = db::transaction(async |_| {
        db::query!("UPDATE products SET unit_id = {their_unit} WHERE id = {mine_id}")
            .update()
            .await
    })
    .await;
    let category = db::transaction(async |_| {
        db::query!("UPDATE products SET category_id = {their_category_id} WHERE id = {mine_id}")
            .update()
            .await
    })
    .await;
    let trail = db::transaction(async |_| {
        db::query!("INSERT INTO product_price_changes (tenant_id, product_id, new_buy_price, new_sell_price) VALUES ({one_id}, {their_product}, 1, 1)")
            .insert()
            .await
    })
    .await;
    assert!(unit.is_err() && category.is_err() && trail.is_err());

    Ok(())
}

#[laravel::test]
async fn the_database_refuses_negative_amounts_and_a_repeated_barcode(_app: Application) -> laravel::Result<()> {
    let shop = shop(None).await?;
    let (tenant_id, unit_id) = (shop.tenant.id as i64, shop.unit.id as i64);

    let negative = db::transaction(async |_| {
        db::query!("INSERT INTO products (tenant_id, sku, name, unit_id, buy_price, sell_price) VALUES ({tenant_id}, 'N', 'N', {unit_id}, -1, 1)")
            .insert()
            .await
    })
    .await;
    assert!(negative.is_err());

    db::query!("INSERT INTO products (tenant_id, sku, name, unit_id, buy_price, sell_price, barcode) VALUES ({tenant_id}, 'A', 'A', {unit_id}, 1, 1, '123')")
        .insert()
        .await?;
    let repeated = db::transaction(async |_| {
        db::query!("INSERT INTO products (tenant_id, sku, name, unit_id, buy_price, sell_price, barcode) VALUES ({tenant_id}, 'B', 'B', {unit_id}, 1, 1, '123')")
            .insert()
            .await
    })
    .await;
    assert!(repeated.is_err());

    Ok(())
}
