use laravel::db;
use laravel::errors::Status;
use laravel::model::create;
use laravel::numeric::Decimal;
use serde_json::json;

use super::numbered_code::{Document, next_document_number};
use super::payment_methods::PAYMENT_METHODS;
use super::purchases::{MAX_AMOUNT, round_money};
use super::stock_ledger::{StockChange, StockKind, post_stock_changes};
use crate::models::{
    AuditLog, Member, Outlet, Product, Role, Sale, SaleItem, SalePayment, Unit, User, UserOutlet, Warehouse,
    current_tenant_id, within_tenant,
};

#[derive(Debug, thiserror::Error, Status)]
pub enum SaleError {
    #[error("Kunci transaksi tidak valid.")]
    #[status(422)]
    InvalidKey,
    #[error("Kunci transaksi ini sudah dipakai oleh transaksi lain.")]
    #[status(409)]
    KeyInUse,
    #[error("Penjualan harus berisi minimal satu produk.")]
    #[status(422)]
    NoLines,
    #[error("Produk yang sama tidak boleh muncul dua kali dalam satu penjualan.")]
    #[status(422)]
    DuplicateProduct,
    #[error("Jumlah harus lebih dari nol.")]
    #[status(422)]
    QuantityNotPositive,
    #[error("Jumlah maksimal tiga angka di belakang koma.")]
    #[status(422)]
    QuantityTooPrecise,
    #[error("Cara bayar tidak dikenal.")]
    #[status(422)]
    UnknownMethod,
    #[error("Uang diterima hanya dicatat untuk pembayaran tunai.")]
    #[status(422)]
    TenderedNotCash,
    #[error("Uang diterima kurang dari total.")]
    #[status(422)]
    TenderedShort,
    #[error("Uang diterima maksimal dua angka di belakang koma.")]
    #[status(422)]
    TenderedTooPrecise,
    #[error("Outlet tidak ditemukan atau sudah tidak aktif.")]
    #[status(422)]
    OutletUnavailable,
    #[error("Anda tidak ditugaskan di outlet ini.")]
    #[status(403)]
    OutletNotAssigned,
    #[error("Outlet ini belum punya gudang default yang aktif.")]
    #[status(422)]
    NoWarehouse,
    #[error("Member tidak ditemukan atau sudah tidak aktif.")]
    #[status(422)]
    MemberUnavailable,
    #[error("Ada produk yang tidak ditemukan atau sudah tidak aktif.")]
    #[status(422)]
    ProductUnavailable,
    #[error("Harga jual {product} belum diisi.")]
    #[status(422)]
    NoPrice { product: String },
    #[error("Total penjualan harus lebih dari nol.")]
    #[status(422)]
    TotalNotPositive,
    #[error("Total penjualan terlalu besar.")]
    #[status(422)]
    TooLarge,
}

pub struct SaleLine {
    pub product_id: u64,
    pub quantity: Decimal,
}

pub struct SaleInput {
    pub outlet_id: u64,
    pub member_id: Option<u64>,
    /// Chosen by the client for each attempt to sell; the same key never sells twice.
    pub idempotency_key: String,
    pub payment_method: String,
    /// The money received, for cash only.
    pub tendered: Option<Decimal>,
    pub lines: Vec<SaleLine>,
}

pub struct SaleOutcome {
    pub sale: Sale,
    pub payment: SalePayment,
    /// True when the key had been used by this same user already, and the sale returned is the earlier one.
    pub replayed: bool,
}

fn valid_key(key: &str) -> bool {
    (16..=64).contains(&key.len()) && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// The outlet a user may sell at, with its default warehouse: active, assigned to the user (an admin needs no
/// assignment), and with an active default warehouse. The cashier screen uses the same check to show stock, so what
/// it shows is what a sale would draw from. Run inside `within_tenant`.
pub async fn sellable_outlet(actor: &User, outlet_id: u64) -> laravel::Result<(Outlet, u64)> {
    let outlet = Outlet::find(outlet_id)
        .await?
        .filter(|outlet| outlet.is_active)
        .ok_or(SaleError::OutletUnavailable)?;
    if actor.role != Role::TenantAdmin {
        let assigned = UserOutlet::query()
            .filter(UserOutlet::user_id.eq(actor.id))
            .filter(UserOutlet::outlet_id.eq(outlet.id))
            .exists()
            .await?;
        if !assigned {
            return Err(SaleError::OutletNotAssigned.into());
        }
    }
    let warehouse_id = outlet.default_warehouse_id.ok_or(SaleError::NoWarehouse)?;
    Warehouse::find(warehouse_id)
        .await?
        .filter(|warehouse| warehouse.is_active)
        .ok_or(SaleError::NoWarehouse)?;

    Ok((outlet, warehouse_id))
}

/// Completes a sale: takes the stock out of the outlet's default warehouse, saves the document with the prices and
/// product details as they are now, records the payment (paid in full), and writes the audit entry, all in one
/// transaction. If any line lacks stock the whole sale is refused and nothing changes (D90).
///
/// Prices come from the products here, never from the caller. Locks are taken in the order: the key, the warehouse
/// and stock rows (in `post_stock_changes`), then the document number last. The sale's id is reserved before the
/// stock moves, so each movement can point at its document, while the number, which locks a counter, is taken only
/// after the stock locks (taking it earlier could deadlock two sales).
pub async fn create_sale(actor: &User, input: SaleInput) -> laravel::Result<SaleOutcome> {
    if !valid_key(&input.idempotency_key) {
        return Err(SaleError::InvalidKey.into());
    }
    if input.lines.is_empty() {
        return Err(SaleError::NoLines.into());
    }
    let mut product_ids: Vec<u64> = input.lines.iter().map(|line| line.product_id).collect();
    product_ids.sort_unstable();
    product_ids.dedup();
    if product_ids.len() != input.lines.len() {
        return Err(SaleError::DuplicateProduct.into());
    }
    let zero = Decimal::from(0);
    for line in &input.lines {
        if line.quantity <= zero {
            return Err(SaleError::QuantityNotPositive.into());
        }
        if line.quantity.with_scale(3) != line.quantity {
            return Err(SaleError::QuantityTooPrecise.into());
        }
    }
    if !PAYMENT_METHODS.contains(&input.payment_method.as_str()) {
        return Err(SaleError::UnknownMethod.into());
    }
    if let Some(tendered) = &input.tendered {
        if input.payment_method != "cash" {
            return Err(SaleError::TenderedNotCash.into());
        }
        if tendered.with_scale(2) != *tendered {
            return Err(SaleError::TenderedTooPrecise.into());
        }
    }
    let tenant_id = current_tenant_id().ok_or_else(|| laravel::Error::msg("there is no active tenant"))?;

    within_tenant(async || {
        // Two requests with one key take turns here, so the second finds the sale the first made.
        let lock_name = format!("sale:{tenant_id}:{}", input.idempotency_key);
        db::query!("SELECT pg_advisory_xact_lock(hashtext({lock_name}))")
            .statement()
            .await?;

        let earlier = Sale::query()
            .filter(Sale::idempotency_key.eq(input.idempotency_key.as_str()))
            .first()
            .await?;
        if let Some(sale) = earlier {
            if sale.created_by_id != Some(actor.id) {
                return Err(SaleError::KeyInUse.into());
            }
            let payment = SalePayment::query()
                .filter(SalePayment::sale_id.eq(sale.id))
                .first()
                .await?
                .ok_or_else(|| laravel::Error::msg("a sale has no payment"))?;

            return Ok(SaleOutcome {
                sale,
                payment,
                replayed: true,
            });
        }

        let (outlet, warehouse_id) = sellable_outlet(actor, input.outlet_id).await?;
        if let Some(member_id) = input.member_id {
            Member::find(member_id)
                .await?
                .filter(|member| member.is_active)
                .ok_or(SaleError::MemberUnavailable)?;
        }

        let products = Product::query()
            .filter(Product::id.is_in(product_ids.clone()))
            .filter(Product::is_active.eq(true))
            .get()
            .await?;
        if products.len() != input.lines.len() {
            return Err(SaleError::ProductUnavailable.into());
        }
        let unit_ids: Vec<u64> = products.iter().map(|product| product.unit_id).collect();
        let units = Unit::query().filter(Unit::id.is_in(unit_ids)).get().await?;

        // Price every line from the product, in the order the caller sent them.
        let largest: Decimal = MAX_AMOUNT.parse().expect("a valid decimal");
        let mut total = Decimal::from(0);
        let mut priced = Vec::with_capacity(input.lines.len());
        for line in &input.lines {
            let product = products
                .iter()
                .find(|product| product.id == line.product_id)
                .ok_or(SaleError::ProductUnavailable)?;
            if product.sell_price <= zero {
                return Err(SaleError::NoPrice {
                    product: product.name.clone(),
                }
                .into());
            }
            let line_total = round_money(&(&line.quantity * &product.sell_price));
            total += &line_total;
            if line_total > largest || total > largest {
                return Err(SaleError::TooLarge.into());
            }
            let unit = units
                .iter()
                .find(|unit| unit.id == product.unit_id)
                .map(|unit| unit.abbreviation.clone())
                .unwrap_or_default();
            priced.push((product, unit, line, line_total));
        }
        if total <= zero {
            return Err(SaleError::TotalNotPositive.into());
        }
        let change = match &input.tendered {
            Some(tendered) if *tendered < total => return Err(SaleError::TenderedShort.into()),
            Some(tendered) => Some((tendered - &total).with_scale(2)),
            None => None,
        };

        let sale_id = db::query!("SELECT nextval(pg_get_serial_sequence('sales', 'id'))")
            .scalar::<i64>()
            .await?
            .ok_or_else(|| laravel::Error::msg("the sales id sequence gave nothing"))? as u64;

        let changes = priced
            .iter()
            .map(|(_, _, line, _)| StockChange {
                warehouse_id,
                product_id: line.product_id,
                quantity_change: -line.quantity.clone(),
                kind: StockKind::Sale,
                document_type: Some("sale".to_string()),
                document_id: Some(sale_id),
                note: None,
            })
            .collect();
        post_stock_changes(Some(actor.id), changes).await?;

        let number = next_document_number(Document::Sale, tenant_id).await?;
        let sale = create!(Sale {
            id: sale_id,
            tenant_id,
            number,
            idempotency_key: input.idempotency_key.clone(),
            outlet_id: outlet.id,
            warehouse_id,
            member_id: input.member_id,
            total: total.clone(),
            created_by_id: Some(actor.id),
        })
        .await?;
        for (product, unit, line, line_total) in &priced {
            create!(SaleItem {
                tenant_id,
                sale_id: sale.id,
                product_id: product.id,
                sku: product.sku.clone(),
                name: product.name.clone(),
                unit: unit.clone(),
                quantity: line.quantity.clone(),
                unit_price: product.sell_price.with_scale(2),
                line_total: line_total.clone(),
            })
            .await?;
        }
        let payment = create!(SalePayment {
            tenant_id,
            sale_id: sale.id,
            payment_method: input.payment_method.clone(),
            amount: total.clone(),
            tendered: input.tendered.clone(),
            change_given: change,
        })
        .await?;

        AuditLog::record(
            actor,
            "sale.completed",
            "sale",
            sale.id,
            json!({
                "number": &sale.number,
                "outlet_id": sale.outlet_id,
                "total": sale.total.to_string(),
                "payment_method": &payment.payment_method,
                "items": priced.len(),
            }),
        )
        .await?;

        Ok(SaleOutcome {
            sale,
            payment,
            replayed: false,
        })
    })
    .await
}
