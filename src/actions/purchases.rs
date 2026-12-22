use laravel::db::{self, col};
use laravel::errors::Status;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde_json::json;

use super::numbered_code::{Document, next_document_number};
use super::stock_ledger::{StockChange, StockKind, post_stock_changes};
use crate::models::{
    AuditLog, Product, Purchase, PurchaseItem, Supplier, User, Warehouse, current_tenant_id, within_tenant,
};

/// The largest amount a `numeric(14,2)` column holds.
pub(super) const MAX_AMOUNT: &str = "999999999999.99";

#[derive(Debug, thiserror::Error, Status)]
pub enum PurchaseError {
    #[error("Pembelian harus berisi minimal satu produk.")]
    #[status(422)]
    NoItems,
    #[error("Produk yang sama tidak boleh muncul dua kali dalam satu pembelian.")]
    #[status(422)]
    DuplicateProduct,
    #[error("Jumlah dan harga beli harus lebih dari nol.")]
    #[status(422)]
    NotPositive,
    #[error("Tanggal pembelian tidak boleh di masa depan.")]
    #[status(422)]
    FutureDate,
    #[error("Jatuh tempo tidak boleh sebelum tanggal pembelian.")]
    #[status(422)]
    DueBeforePurchase,
    #[error("Supplier tidak ditemukan.")]
    #[status(422)]
    UnknownSupplier,
    #[error("Supplier ini sudah tidak aktif.")]
    #[status(422)]
    InactiveSupplier,
    #[error("Gudang tidak ditemukan atau sudah tidak aktif.")]
    #[status(422)]
    WarehouseUnavailable,
    #[error("Ada produk yang tidak ditemukan atau sudah tidak aktif.")]
    #[status(422)]
    ProductUnavailable,
    #[error("Total pembelian terlalu besar.")]
    #[status(422)]
    TooLarge,
    #[error("Pembelian ini sudah diterima dan tidak bisa diubah atau dihapus.")]
    #[status(422)]
    NotDraft,
}

pub struct PurchaseLine {
    pub product_id: u64,
    pub quantity: Decimal,
    pub unit_price: Decimal,
}

pub struct PurchaseInput {
    pub supplier_id: u64,
    pub warehouse_id: u64,
    pub purchased_on: Date,
    pub due_on: Option<Date>,
    pub note: Option<String>,
    pub lines: Vec<PurchaseLine>,
}

/// A line with its rounded total, ready to be saved.
struct PricedLine {
    product_id: u64,
    quantity: Decimal,
    unit_price: Decimal,
    line_total: Decimal,
}

/// Rounds an amount to two decimals, half up. `Decimal::round` is half-even and `with_scale` cuts, so the half-up
/// rule is written out: cut, then add a cent when what was cut off is half a cent or more.
pub(super) fn round_money(amount: &Decimal) -> Decimal {
    let cut = amount.with_scale(2);
    let rest = amount - &cut;
    let half_cent: Decimal = "0.005".parse().expect("a valid decimal");

    if rest >= half_cent {
        cut + "0.01".parse::<Decimal>().expect("a valid decimal")
    } else {
        cut
    }
}

/// Checks what can be checked without the database and prices the lines. Returns the note (trimmed, empty means
/// none), the priced lines, and the total.
fn prepare(input: &PurchaseInput) -> laravel::Result<(Option<String>, Vec<PricedLine>, Decimal)> {
    if input.lines.is_empty() {
        return Err(PurchaseError::NoItems.into());
    }
    let mut products: Vec<u64> = input.lines.iter().map(|line| line.product_id).collect();
    products.sort_unstable();
    products.dedup();
    if products.len() != input.lines.len() {
        return Err(PurchaseError::DuplicateProduct.into());
    }
    let zero = Decimal::from(0);
    if input
        .lines
        .iter()
        .any(|line| line.quantity <= zero || line.unit_price <= zero)
    {
        return Err(PurchaseError::NotPositive.into());
    }
    if input.purchased_on > laravel::now().in_tz("Asia/Jakarta")?.date() {
        return Err(PurchaseError::FutureDate.into());
    }
    if input.due_on.is_some_and(|due| due < input.purchased_on) {
        return Err(PurchaseError::DueBeforePurchase.into());
    }

    let largest: Decimal = MAX_AMOUNT.parse().expect("a valid decimal");
    let mut total = Decimal::from(0);
    let mut priced = Vec::with_capacity(input.lines.len());
    for line in &input.lines {
        let line_total = round_money(&(&line.quantity * &line.unit_price));
        total += &line_total;
        if line_total > largest || total > largest {
            return Err(PurchaseError::TooLarge.into());
        }
        priced.push(PricedLine {
            product_id: line.product_id,
            quantity: line.quantity.clone(),
            unit_price: line.unit_price.clone(),
            line_total,
        });
    }
    let note = input
        .note
        .as_ref()
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty());

    Ok((note, priced, total))
}

/// Checks that the supplier, the warehouse and every product exist and are active. Run inside `within_tenant`.
async fn ensure_usable(input: &PurchaseInput) -> laravel::Result<()> {
    let supplier = Supplier::find(input.supplier_id)
        .await?
        .ok_or(PurchaseError::UnknownSupplier)?;
    if !supplier.is_active {
        return Err(PurchaseError::InactiveSupplier.into());
    }
    let warehouse = Warehouse::find(input.warehouse_id).await?;
    if !warehouse.is_some_and(|warehouse| warehouse.is_active) {
        return Err(PurchaseError::WarehouseUnavailable.into());
    }
    let ids: Vec<u64> = input.lines.iter().map(|line| line.product_id).collect();
    let usable = Product::query()
        .filter(Product::id.is_in(ids.clone()))
        .filter(Product::is_active.eq(true))
        .count()
        .await?;
    if usable != ids.len() as u64 {
        return Err(PurchaseError::ProductUnavailable.into());
    }

    Ok(())
}

fn active_tenant() -> laravel::Result<u64> {
    current_tenant_id().ok_or_else(|| laravel::Error::msg("there is no active tenant"))
}

/// Locks a purchase row until the transaction ends, so two requests on one purchase (receive twice, edit while
/// receiving, delete while receiving) take turns and the second sees the status the first left. Take this lock
/// before any stock lock; the order is purchase, warehouse and stock, then document number.
pub(super) async fn lock_purchase(id: u64) -> laravel::Result<Purchase> {
    db::table("purchases")
        .filter(col("id").eq(id as i64))
        .lock_for_update()
        .value::<i64>("id")
        .await?
        .or_abort(404)?;

    Purchase::find(id).await?.or_abort(404)
}

async fn save_lines(tenant_id: u64, purchase_id: u64, lines: &[PricedLine]) -> laravel::Result<()> {
    for line in lines {
        create!(PurchaseItem {
            tenant_id,
            purchase_id,
            product_id: line.product_id,
            quantity: line.quantity.clone(),
            unit_price: line.unit_price.clone(),
            line_total: line.line_total.clone(),
        })
        .await?;
    }

    Ok(())
}

/// Saves a purchase as a draft: the document, its lines, and an audit entry. A draft has no number and moves no
/// stock.
pub async fn create_purchase_draft(actor: &User, input: PurchaseInput) -> laravel::Result<Purchase> {
    let (note, lines, total) = prepare(&input)?;
    let tenant_id = active_tenant()?;

    within_tenant(async || {
        ensure_usable(&input).await?;

        let purchase = create!(Purchase {
            tenant_id,
            supplier_id: input.supplier_id,
            warehouse_id: input.warehouse_id,
            purchased_on: input.purchased_on,
            due_on: input.due_on,
            note,
            total: total.clone(),
            created_by_id: Some(actor.id),
        })
        .await?;
        save_lines(tenant_id, purchase.id, &lines).await?;

        AuditLog::record(
            actor,
            "purchase.drafted",
            "purchase",
            purchase.id,
            json!({ "supplier_id": purchase.supplier_id, "total": purchase.total.to_string(), "items": lines.len() }),
        )
        .await?;

        Ok(purchase)
    })
    .await
}

/// Replaces everything a draft holds. A received purchase is refused (`NotDraft`).
pub async fn update_purchase_draft(actor: &User, id: u64, input: PurchaseInput) -> laravel::Result<Purchase> {
    let (note, lines, total) = prepare(&input)?;
    let tenant_id = active_tenant()?;

    within_tenant(async || {
        let mut purchase = lock_purchase(id).await?;
        if purchase.status != "draft" {
            return Err(PurchaseError::NotDraft.into());
        }
        ensure_usable(&input).await?;

        let purchase_id = id as i64;
        db::query!("DELETE FROM purchase_items WHERE purchase_id = {purchase_id}")
            .update()
            .await?;
        save_lines(tenant_id, id, &lines).await?;
        update!(purchase {
            supplier_id: input.supplier_id,
            warehouse_id: input.warehouse_id,
            purchased_on: input.purchased_on,
            due_on: input.due_on,
            note: note,
            total: total.clone(),
        })
        .await?;

        AuditLog::record(
            actor,
            "purchase.draft_updated",
            "purchase",
            purchase.id,
            json!({ "supplier_id": purchase.supplier_id, "total": purchase.total.to_string(), "items": lines.len() }),
        )
        .await?;

        Ok(purchase)
    })
    .await
}

/// Deletes a draft with its lines. Nothing else refers to a draft: it has no number and has moved no stock.
pub async fn delete_purchase_draft(actor: &User, id: u64) -> laravel::Result<()> {
    within_tenant(async || {
        let purchase = lock_purchase(id).await?;
        if purchase.status != "draft" {
            return Err(PurchaseError::NotDraft.into());
        }

        let purchase_id = id as i64;
        db::query!("DELETE FROM purchase_items WHERE purchase_id = {purchase_id}")
            .update()
            .await?;
        db::query!("DELETE FROM purchases WHERE id = {purchase_id}")
            .update()
            .await?;

        AuditLog::record(
            actor,
            "purchase.draft_deleted",
            "purchase",
            purchase.id,
            json!({ "supplier_id": purchase.supplier_id, "total": purchase.total.to_string() }),
        )
        .await?;

        Ok(())
    })
    .await
}

/// Receives a draft: adds each line's quantity to the stock of the warehouse, gives the purchase its number, and
/// makes it final, in one transaction. A refusal from the stock (an inactive warehouse or product) leaves the draft
/// as it was and uses no number. The product's buying price is not touched (decision D112).
pub async fn receive_purchase(actor: &User, id: u64) -> laravel::Result<Purchase> {
    let tenant_id = active_tenant()?;

    within_tenant(async || {
        let mut purchase = lock_purchase(id).await?;
        if purchase.status != "draft" {
            return Err(PurchaseError::NotDraft.into());
        }
        let items = PurchaseItem::query()
            .filter(PurchaseItem::purchase_id.eq(id))
            .order_by(PurchaseItem::id.asc())
            .get()
            .await?;
        if items.is_empty() {
            return Err(PurchaseError::NoItems.into());
        }

        let changes = items
            .iter()
            .map(|item| StockChange {
                warehouse_id: purchase.warehouse_id,
                product_id: item.product_id,
                quantity_change: item.quantity.clone(),
                kind: StockKind::Purchase,
                document_type: Some("purchase".to_string()),
                document_id: Some(purchase.id),
                note: None,
            })
            .collect();
        post_stock_changes(Some(actor.id), changes).await?;

        let number = next_document_number(Document::Purchase, tenant_id).await?;
        update!(purchase {
            number: Some(number),
            status: "received".to_string(),
            received_by_id: Some(actor.id),
            received_at: Some(laravel::now().timestamp()),
        })
        .await?;

        AuditLog::record(
            actor,
            "purchase.received",
            "purchase",
            purchase.id,
            json!({
                "number": &purchase.number,
                "supplier_id": purchase.supplier_id,
                "warehouse_id": purchase.warehouse_id,
                "total": purchase.total.to_string(),
                "items": items.len(),
            }),
        )
        .await?;

        Ok(purchase)
    })
    .await
}
