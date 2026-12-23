use app::actions::{StockChange, StockKind, post_stock_changes};
use app::models::{Member, Outlet, Product, Subscription, Tenant, Unit, User, UserOutlet, Warehouse, within_tenant};
use laravel::db;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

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

async fn product(shop: &Shop, sku: &str, name: &str, price: &str) -> laravel::Result<Product> {
    Product::factory()
        .for_(Product::tenant, &shop.tenant)
        .create()
        .unit_id(shop.unit.id)
        .sku(sku)
        .name(name)
        .sell_price(price.parse::<Decimal>().unwrap())
        .await
}

async fn within_tenant_of<T>(tenant: &Tenant, work: impl AsyncFnOnce() -> laravel::Result<T>) -> laravel::Result<T> {
    laravel::context::add("tenant_id", tenant.id);

    within_tenant(work).await
}

async fn seed(shop: &Shop, warehouse: &Warehouse, product: &Product, quantity: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        within_tenant_of(&shop.tenant, async || {
            post_stock_changes(
                Some(shop.admin.id),
                vec![StockChange {
                    warehouse_id: warehouse.id,
                    product_id: product.id,
                    quantity_change: quantity.parse().unwrap(),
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

fn find(shop: &Shop, text: &str) -> String {
    format!("/kasir/products?outlet_id={}&q={text}", shop.outlet.id)
}

#[laravel::test]
async fn products_are_found_by_name_sku_or_barcode_with_the_stock_of_the_outlets_warehouse(
    app: Application,
) -> laravel::Result<()> {
    let shop = shop().await?;
    let other = self::shop().await?;
    let second_warehouse = Warehouse::factory()
        .for_(Warehouse::tenant, &shop.tenant)
        .create()
        .code("GD2")
        .await?;
    let coffee = Product::factory()
        .for_(Product::tenant, &shop.tenant)
        .create()
        .unit_id(shop.unit.id)
        .sku("KOPI1")
        .barcode("8991234567890")
        .name("Kopi Susu")
        .await?;
    let tea = product(&shop, "TEH1", "Teh Botol", "5000").await?;
    let closed = Product::factory()
        .for_(Product::tenant, &shop.tenant)
        .inactive()
        .create()
        .unit_id(shop.unit.id)
        .sku("GULA1")
        .name("Gula Lama")
        .await?;
    let free = product(&shop, "GRATIS1", "Gula Gratis", "0").await?;
    product(&other, "KOPI1", "Kopi Tenant Lain", "9999").await?;
    seed(&shop, &shop.warehouse, &coffee, "7").await?;
    seed(&shop, &second_warehouse, &coffee, "99").await?;
    let _ = (closed, free);

    // The name, in any case; the stock is the outlet's warehouse only, and the price comes with it.
    let response = app.get(find(&shop, "KoPi")).acting_as(&shop.admin).await;
    response
        .assert_ok()
        .assert_json_count_at("products", 1)
        .assert_json_path("products.0.id", coffee.id)
        .assert_json_path("products.0.name", "Kopi Susu")
        .assert_json_path("products.0.unit", "pcs")
        .assert_json_path("products.0.price", "10000.00")
        .assert_json_path("products.0.stock", "7.000")
        .assert_json_path("exact", serde_json::Value::Null);

    // The SKU, part of a barcode, and a whole barcode (the last one is also the exact match for a scanner).
    app.get(find(&shop, "teh1"))
        .acting_as(&shop.admin)
        .await
        .assert_json_path("products.0.id", tea.id)
        .assert_json_path("products.0.stock", "0.000");
    app.get(find(&shop, "89912"))
        .acting_as(&shop.admin)
        .await
        .assert_json_path("products.0.id", coffee.id)
        .assert_json_path("exact", serde_json::Value::Null);
    app.get(find(&shop, "8991234567890"))
        .acting_as(&shop.admin)
        .await
        .assert_json_path("exact", coffee.id);

    // Inactive products, products with no selling price, other tenants' products, and a blank search show nothing.
    for text in ["gula", "gratis", "tenant", "zzzz", "%20", ""] {
        app.get(find(&shop, text))
            .acting_as(&shop.admin)
            .await
            .assert_ok()
            .assert_json_count_at("products", 0);
    }

    Ok(())
}

#[laravel::test]
async fn at_most_twenty_products_come_back_in_name_order(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    for n in (1..=25).rev() {
        product(&shop, &format!("K{n:02}"), &format!("Kopi {n:02}"), "1000").await?;
    }

    app.get(find(&shop, "kopi"))
        .acting_as(&shop.admin)
        .await
        .assert_json_count_at("products", 20)
        .assert_json_path("products.0.name", "Kopi 01")
        .assert_json_path("products.19.name", "Kopi 20");

    Ok(())
}

#[laravel::test]
async fn the_outlet_decides_who_may_look(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let other = self::shop().await?;
    let cashier = User::factory().cashier(&shop.tenant).create().await?;
    product(&shop, "A1", "Kopi", "1000").await?;
    let no_warehouse = Outlet::factory()
        .for_(Outlet::tenant, &shop.tenant)
        .create()
        .code("TANPA")
        .await?;

    // A cashier with no assignment is refused, and sees the outlet after the assignment.
    app.get(find(&shop, "kopi"))
        .acting_as(&cashier)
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
    app.get(find(&shop, "kopi"))
        .acting_as(&cashier)
        .await
        .assert_ok()
        .assert_json_count_at("products", 1);

    // No outlet in the request, another tenant's outlet, and an outlet without a warehouse are all refused.
    app.get("/kasir/products?q=kopi")
        .acting_as(&shop.admin)
        .await
        .assert_status(422);
    app.get(format!("/kasir/products?outlet_id={}&q=kopi", other.outlet.id))
        .acting_as(&shop.admin)
        .await
        .assert_status(422);
    app.get(format!("/kasir/products?outlet_id={}&q=kopi", no_warehouse.id))
        .acting_as(&shop.admin)
        .await
        .assert_status(422);
    app.get(find(&shop, "kopi")).await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn members_are_found_by_code_name_or_phone(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let other = self::shop().await?;
    let cashier = User::factory().cashier(&shop.tenant).create().await?;
    let member = |tenant: &Tenant, code: &str, name: &str, phone: &str, active: bool| {
        let tenant = tenant.clone();
        let (code, name, phone) = (code.to_string(), name.to_string(), phone.to_string());

        async move {
            Member::factory()
                .for_(Member::tenant, &tenant)
                .create()
                .code(code)
                .name(name)
                .phone(phone)
                .is_active(active)
                .await
        }
    };
    let budi = member(&shop.tenant, "M001", "Budi Santoso", "081234", true).await?;
    member(&shop.tenant, "M002", "Siti Aminah", "085678", true).await?;
    member(&shop.tenant, "M003", "Budi Lama", "089999", false).await?;
    member(&other.tenant, "M001", "Budi Tenant Lain", "081234", true).await?;

    for text in ["m001", "budi", "0812"] {
        app.get(format!("/kasir/members?q={text}"))
            .acting_as(&cashier)
            .await
            .assert_ok()
            .assert_json_count_at("members", 1)
            .assert_json_path("members.0.id", budi.id)
            .assert_json_path("members.0.name", "Budi Santoso");
    }
    for text in ["lama", "lain", "zzzz", ""] {
        app.get(format!("/kasir/members?q={text}"))
            .acting_as(&shop.admin)
            .await
            .assert_ok()
            .assert_json_count_at("members", 0);
    }
    app.get("/kasir/members?q=budi").await.assert_redirect_to("/login");

    Ok(())
}
