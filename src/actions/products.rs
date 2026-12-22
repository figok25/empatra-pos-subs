use laravel::db;
use laravel::errors::Status;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use serde_json::json;

use crate::actions::lock::lock_tenant;
use crate::actions::plan_limits::{Limited, PlanLimits};
use crate::models::{
    AuditLog, Category, Product, ProductDetails, ProductPriceChange, Unit, User, current_tenant_id, within_tenant,
};

#[derive(Debug, thiserror::Error, Status)]
pub enum ProductError {
    #[error("Kode produk sudah dipakai produk lain.")]
    #[status(422)]
    SkuTaken,
    #[error("Barcode sudah dipakai produk lain.")]
    #[status(422)]
    BarcodeTaken,
    #[error("Kategori tidak ditemukan atau sudah tidak aktif.")]
    #[status(422)]
    CategoryUnavailable,
    #[error("Satuan tidak ditemukan atau sudah tidak aktif.")]
    #[status(422)]
    UnitUnavailable,
    #[error("Kode produk dan satuan tidak bisa diubah karena produk ini sudah dipakai transaksi.")]
    #[status(422)]
    IdentityLocked,
}

fn active_tenant() -> laravel::Result<u64> {
    current_tenant_id().ok_or_else(|| laravel::Error::msg("there is no active tenant"))
}

/// Whether the product appears in any purchase, sale, stock adjustment or stock movement. From then on its SKU and
/// unit are fixed (D95): the history refers to them, and a unit that changes under old quantities changes what
/// they mean. Name, category and prices stay editable because sales keep their own copy. Run inside `within_tenant`.
async fn is_in_use(product_id: u64) -> laravel::Result<bool> {
    let id = product_id as i64;

    Ok(db::query!(
        "SELECT (EXISTS (SELECT 1 FROM purchase_items WHERE product_id = {id}) \
              OR EXISTS (SELECT 1 FROM sale_items WHERE product_id = {id}) \
              OR EXISTS (SELECT 1 FROM stock_adjustment_items WHERE product_id = {id}) \
              OR EXISTS (SELECT 1 FROM stock_movements WHERE product_id = {id}))"
    )
    .scalar::<bool>()
    .await?
    .unwrap_or(false))
}

async fn ensure_free(details: &ProductDetails, except: Option<u64>) -> laravel::Result<()> {
    let sku_used = Product::query()
        .filter(Product::sku.eq(details.sku.as_str()))
        .filter(except.map(|id| Product::id.ne(id)))
        .exists()
        .await?;
    if sku_used {
        return Err(ProductError::SkuTaken.into());
    }

    if let Some(barcode) = &details.barcode {
        let barcode_used = Product::query()
            .filter(Product::barcode.eq(barcode.as_str()))
            .filter(except.map(|id| Product::id.ne(id)))
            .exists()
            .await?;
        if barcode_used {
            return Err(ProductError::BarcodeTaken.into());
        }
    }

    Ok(())
}

/// The category and the unit of a product must be this tenant's and active. A product that already has one keeps
/// it even after it is deactivated (D62), so only a choice that differs from `current` is checked.
async fn ensure_choices_usable(details: &ProductDetails, current: Option<&Product>) -> laravel::Result<()> {
    if let Some(id) = details.category_id
        && current.and_then(|product| product.category_id) != Some(id)
    {
        let usable = Category::query()
            .filter(Category::id.eq(id) & Category::is_active.eq(true))
            .exists()
            .await?;
        if !usable {
            return Err(ProductError::CategoryUnavailable.into());
        }
    }

    if current.map(|product| product.unit_id) != Some(details.unit_id) {
        let usable = Unit::query()
            .filter(Unit::id.eq(details.unit_id) & Unit::is_active.eq(true))
            .exists()
            .await?;
        if !usable {
            return Err(ProductError::UnitUnavailable.into());
        }
    }

    Ok(())
}

/// Appends a line to the price trail. `old` is `None` for the first line, written when the product is made.
async fn record_price_change(actor: &User, product: &Product, old: Option<&(Decimal, Decimal)>) -> laravel::Result<()> {
    create!(ProductPriceChange {
        tenant_id: product.tenant_id,
        product_id: product.id,
        changed_by_id: Some(actor.id),
        old_buy_price: old.map(|prices| prices.0.clone()),
        new_buy_price: product.buy_price.clone(),
        old_sell_price: old.map(|prices| prices.1.clone()),
        new_sell_price: product.sell_price.clone(),
    })
    .await?;

    Ok(())
}

/// Adds a product for the active tenant. The tenant row is locked first, so a double click cannot slip past the
/// plan's limit or reuse a code; the lock sits outside `within_tenant` because the tenant role may not touch
/// `tenants`. The first line of the price trail is written in the same transaction.
pub async fn create_product(actor: &User, details: ProductDetails) -> laravel::Result<Product> {
    let tenant_id = active_tenant()?;

    db::transaction(async |_| {
        lock_tenant(tenant_id).await?;
        let limits = PlanLimits::of(tenant_id).await?;

        within_tenant(async || {
            let active = Product::query().filter(Product::is_active.eq(true)).count().await?;
            limits.ensure_room(Limited::Products, active)?;
            ensure_free(&details, None).await?;
            ensure_choices_usable(&details, None).await?;

            let product = create!(Product {
                tenant_id,
                sku: details.sku,
                barcode: details.barcode,
                name: details.name,
                description: details.description,
                category_id: details.category_id,
                unit_id: details.unit_id,
                buy_price: details.buy_price,
                sell_price: details.sell_price,
                min_stock: details.min_stock,
            })
            .await?;

            record_price_change(actor, &product, None).await?;

            Ok(product)
        })
        .await
    })
    .await
}

/// Changes a product. When a price changes, a line is added to the price trail and an audit entry is written, in
/// the same transaction as the change.
pub async fn update_product(actor: &User, id: u64, details: ProductDetails) -> laravel::Result<Product> {
    let tenant_id = active_tenant()?;

    db::transaction(async |_| {
        lock_tenant(tenant_id).await?;

        within_tenant(async || {
            let mut product = Product::find(id).await?.or_abort(404)?;
            ensure_free(&details, Some(product.id)).await?;
            ensure_choices_usable(&details, Some(&product)).await?;

            if (details.sku != product.sku || details.unit_id != product.unit_id) && is_in_use(product.id).await? {
                return Err(ProductError::IdentityLocked.into());
            }

            let old = (product.buy_price.clone(), product.sell_price.clone());

            update!(product {
                sku: details.sku,
                barcode: details.barcode,
                name: details.name,
                description: details.description,
                category_id: details.category_id,
                unit_id: details.unit_id,
                buy_price: details.buy_price,
                sell_price: details.sell_price,
                min_stock: details.min_stock,
            })
            .await?;

            if product.buy_price != old.0 || product.sell_price != old.1 {
                record_price_change(actor, &product, Some(&old)).await?;

                AuditLog::record(
                    actor,
                    "product.price_changed",
                    "product",
                    product.id,
                    // A price read from the database has two decimals and one just typed may not: fix the scale so
                    // both sides of an entry read the same way.
                    json!({
                        "sku": &product.sku,
                        "old_buy_price": old.0.with_scale(2).to_string(),
                        "new_buy_price": product.buy_price.with_scale(2).to_string(),
                        "old_sell_price": old.1.with_scale(2).to_string(),
                        "new_sell_price": product.sell_price.with_scale(2).to_string(),
                    }),
                )
                .await?;
            }

            Ok(product)
        })
        .await
    })
    .await
}

/// Activates or deactivates a product. Activating counts against the plan's limit like adding one does. Doing what
/// is already done changes nothing and writes no audit entry.
pub async fn set_product_active(actor: &User, id: u64, active: bool) -> laravel::Result<Product> {
    let tenant_id = active_tenant()?;

    db::transaction(async |_| {
        lock_tenant(tenant_id).await?;
        let limits = if active {
            Some(PlanLimits::of(tenant_id).await?)
        } else {
            None
        };

        within_tenant(async || {
            let mut product = Product::find(id).await?.or_abort(404)?;
            if product.is_active == active {
                return Ok(product);
            }

            if let Some(limits) = &limits {
                let count = Product::query().filter(Product::is_active.eq(true)).count().await?;
                limits.ensure_room(Limited::Products, count)?;
            }

            update!(product { is_active: active }).await?;

            let action = if active {
                "product.activated"
            } else {
                "product.deactivated"
            };
            AuditLog::record(
                actor,
                action,
                "product",
                product.id,
                json!({ "sku": &product.sku, "name": &product.name }),
            )
            .await?;

            Ok(product)
        })
        .await
    })
    .await
}
