use app::actions::{SaleInput, SaleLine, StockChange, StockKind, create_sale, post_stock_changes, update_product};
use app::models::{
    Member, Outlet, Product, ProductDetails, Subscription, Tenant, Unit, User, UserOutlet, Warehouse, within_tenant,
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
        .await?;
    let outlet = Outlet::factory()
        .for_(Outlet::tenant, &tenant)
        .create()
        .code("PUSAT")
        .name("Toko Pusat")
        .address("Jl. Merdeka 1")
        .phone("0341-123456")
        .receipt_footer("Terima kasih, sampai jumpa")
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

async fn within_tenant_of<T>(tenant: &Tenant, work: impl AsyncFnOnce() -> laravel::Result<T>) -> laravel::Result<T> {
    laravel::context::add("tenant_id", tenant.id);

    within_tenant(work).await
}

async fn product(shop: &Shop, sku: &str, name: &str, price: &str, stock: &str) -> laravel::Result<Product> {
    let product = Product::factory()
        .for_(Product::tenant, &shop.tenant)
        .create()
        .unit_id(shop.unit.id)
        .sku(sku)
        .name(name)
        .sell_price(price.parse::<Decimal>().unwrap())
        .await?;
    db::transaction(async |_| {
        within_tenant_of(&shop.tenant, async || {
            post_stock_changes(
                Some(shop.admin.id),
                vec![StockChange {
                    warehouse_id: shop.warehouse.id,
                    product_id: product.id,
                    quantity_change: stock.parse().unwrap(),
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

    Ok(product)
}

/// A cash sale made by `actor`, with the tenant in the request's context as the handler has it.
async fn sell(
    shop: &Shop,
    actor: &User,
    key: &str,
    member: Option<&Member>,
    lines: &[(&Product, &str)],
) -> laravel::Result<u64> {
    laravel::context::add("tenant_id", shop.tenant.id);
    let outcome = create_sale(
        actor,
        SaleInput {
            outlet_id: shop.outlet.id,
            member_id: member.map(|member| member.id),
            idempotency_key: key.to_string(),
            payment_method: "cash".to_string(),
            tendered: Some("100000".parse().unwrap()),
            lines: lines
                .iter()
                .map(|(product, quantity)| SaleLine {
                    product_id: product.id,
                    quantity: quantity.parse().unwrap(),
                })
                .collect(),
        },
    )
    .await?;

    Ok(outcome.sale.id)
}

async fn assign(shop: &Shop, user: &User) -> laravel::Result<()> {
    within_tenant_of(&shop.tenant, async || {
        create!(UserOutlet {
            tenant_id: shop.tenant.id,
            user_id: user.id,
            outlet_id: shop.outlet.id,
        })
        .await
    })
    .await?;

    Ok(())
}

#[laravel::test]
async fn a_receipt_shows_the_sale_as_it_was_sold(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let coffee = product(&shop, "KOPI1", "Kopi Susu", "10000", "10").await?;
    let tea = product(&shop, "TEH1", "Teh Botol", "2500.50", "10").await?;
    let member = Member::factory()
        .for_(Member::tenant, &shop.tenant)
        .create()
        .name("Budi Santoso")
        .await?;
    let sale = sell(
        &shop,
        &shop.admin,
        "receipt-key-0000001",
        Some(&member),
        &[(&coffee, "2"), (&tea, "1.5")],
    )
    .await?;
    let url = format!("/kasir/sales/{sale}/receipt");

    app.get(&url)
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .component("cashier/Receipt")
        .equals("tenant", shop.tenant.name.as_str())
        .equals("outlet.name", "Toko Pusat")
        .equals("outlet.address", "Jl. Merdeka 1")
        .equals("outlet.phone", "0341-123456")
        .equals("outlet.receipt_footer", "Terima kasih, sampai jumpa")
        .equals("sale.total", "23750.75")
        .equals("sale.status", "completed")
        .equals("items.0.name", "Kopi Susu")
        .equals("items.0.quantity", "2.000")
        .equals("items.0.unit", "pcs")
        .equals("items.0.line_total", "20000.00")
        .equals("items.1.line_total", "3750.75")
        .equals("payment.method", "cash")
        .equals("payment.tendered", "100000.00")
        .equals("payment.change", "76249.25")
        .equals("cashier", shop.admin.name.as_str())
        .equals("member", "Budi Santoso");

    // What was sold is kept as it was (the lines are copies), while the outlet's heading and footer are read at the
    // time of printing. A product renamed afterwards does not change the receipt.
    laravel::context::add("tenant_id", shop.tenant.id);
    update_product(
        &shop.admin,
        coffee.id,
        ProductDetails {
            sku: "KOPI1".to_string(),
            barcode: None,
            name: "Nama baru".to_string(),
            description: None,
            category_id: None,
            unit_id: shop.unit.id,
            buy_price: "8000".parse().unwrap(),
            sell_price: "99999".parse().unwrap(),
            min_stock: "0".parse().unwrap(),
        },
    )
    .await?;
    // The outlet's footer is read when the receipt is opened, so a change shows on reprints.
    let outlet_id = shop.outlet.id as i64;
    within_tenant_of(&shop.tenant, async || {
        db::query!("UPDATE outlets SET receipt_footer = 'Footer baru' WHERE id = {outlet_id}")
            .update()
            .await
    })
    .await?;
    app.get(&url)
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .equals("items.0.name", "Kopi Susu")
        .equals("items.0.unit_price", "10000.00")
        .equals("outlet.receipt_footer", "Footer baru");

    Ok(())
}

#[laravel::test]
async fn a_cashier_opens_only_their_own_receipts(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;
    let other = self::shop().await?;
    let first = User::factory().cashier(&shop.tenant).create().await?;
    let second = User::factory().cashier(&shop.tenant).create().await?;
    assign(&shop, &first).await?;
    assign(&shop, &second).await?;
    let coffee = product(&shop, "KOPI1", "Kopi", "10000", "10").await?;
    let foreign_product = product(&other, "KOPI1", "Kopi", "10000", "10").await?;
    let mine = sell(&shop, &first, "receipt-key-0000002", None, &[(&coffee, "1")]).await?;
    let admins = sell(&shop, &shop.admin, "receipt-key-0000003", None, &[(&coffee, "1")]).await?;
    let foreign = sell(
        &other,
        &other.admin,
        "receipt-key-0000004",
        None,
        &[(&foreign_product, "1")],
    )
    .await?;

    app.get(format!("/kasir/sales/{mine}/receipt"))
        .acting_as(&first)
        .await
        .assert_inertia()
        .component("cashier/Receipt");
    // Another cashier's receipt, and the admin's, are refused to a cashier; the admin may open any in the tenant.
    app.get(format!("/kasir/sales/{mine}/receipt"))
        .acting_as(&second)
        .await
        .assert_status(403);
    app.get(format!("/kasir/sales/{admins}/receipt"))
        .acting_as(&first)
        .await
        .assert_status(403);
    app.get(format!("/kasir/sales/{mine}/receipt"))
        .acting_as(&shop.admin)
        .await
        .assert_inertia()
        .component("cashier/Receipt");

    // Another tenant's sale and an id that does not exist are both 404, and a visitor without a login goes to login.
    app.get(format!("/kasir/sales/{foreign}/receipt"))
        .acting_as(&shop.admin)
        .await
        .assert_status(404);
    app.get("/kasir/sales/999999/receipt")
        .acting_as(&shop.admin)
        .await
        .assert_status(404);
    app.get(format!("/kasir/sales/{mine}/receipt"))
        .await
        .assert_redirect_to("/login");

    // A voided sale says so (the void itself is patch 4.7).
    let id = mine as i64;
    within_tenant_of(&shop.tenant, async || {
        db::query!("UPDATE sales SET status = 'voided' WHERE id = {id}")
            .update()
            .await
    })
    .await?;
    app.get(format!("/kasir/sales/{mine}/receipt"))
        .acting_as(&first)
        .await
        .assert_inertia()
        .equals("sale.status", "voided");

    Ok(())
}

#[laravel::test]
async fn the_outlet_form_keeps_the_receipt_footer(app: Application) -> laravel::Result<()> {
    let shop = shop().await?;

    app.post("/admin/outlets")
        .acting_as(&shop.admin)
        .json(json!({ "code": "CAB1", "name": "Cabang Satu", "receipt_footer": "Barang tidak dapat ditukar" }))
        .await
        .assert_redirect();
    let created = within_tenant_of(&shop.tenant, async || {
        Outlet::query().filter(Outlet::code.eq("CAB1")).first().await
    })
    .await?
    .ok_or_else(|| laravel::Error::msg("the outlet was not saved"))?;
    assert_eq!(created.receipt_footer.as_deref(), Some("Barang tidak dapat ditukar"));

    // Changed, then too long (refused, and what was saved stays), then emptied.
    app.put(format!("/admin/outlets/{}", created.id))
        .acting_as(&shop.admin)
        .json(json!({ "code": "CAB1", "name": "Cabang Satu", "receipt_footer": "Follow kami di @toko" }))
        .await
        .assert_redirect();
    app.put(format!("/admin/outlets/{}", created.id))
        .acting_as(&shop.admin)
        .json(json!({ "code": "CAB1", "name": "Cabang Satu", "receipt_footer": "x".repeat(256) }))
        .await
        .assert_status(422);
    let kept = within_tenant_of(&shop.tenant, async || Outlet::find(created.id).await).await?;
    assert_eq!(
        kept.and_then(|outlet| outlet.receipt_footer).as_deref(),
        Some("Follow kami di @toko")
    );
    app.put(format!("/admin/outlets/{}", created.id))
        .acting_as(&shop.admin)
        .json(json!({ "code": "CAB1", "name": "Cabang Satu", "receipt_footer": "" }))
        .await
        .assert_redirect();
    let emptied = within_tenant_of(&shop.tenant, async || Outlet::find(created.id).await).await?;
    assert_eq!(emptied.and_then(|outlet| outlet.receipt_footer), None);

    Ok(())
}
