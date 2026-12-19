use laravel::db;
use laravel::errors::Status;
use laravel::model::create;
use laravel::numeric::Decimal;
use serde_json::json;

use super::numbered_code::{Document, next_document_number};
use super::stock_ledger::{StockChange, StockKind, post_stock_changes};
use crate::models::{AuditLog, StockAdjustment, StockAdjustmentItem, User, current_tenant_id, within_tenant};

/// Why stock is adjusted. Stored as text; the database accepts only these six.
pub const REASONS: [&str; 6] = ["opening", "count", "damaged", "lost", "expired", "other"];

#[derive(Debug, thiserror::Error, Status)]
pub enum AdjustmentError {
    #[error("Alasan penyesuaian tidak dikenal.")]
    #[status(422)]
    UnknownReason,
    #[error("Penyesuaian harus berisi minimal satu produk.")]
    #[status(422)]
    NoItems,
    #[error("Produk yang sama tidak boleh muncul dua kali dalam satu penyesuaian.")]
    #[status(422)]
    DuplicateProduct,
    #[error("Isi catatan bila alasannya \"Lainnya\".")]
    #[status(422)]
    NoteRequired,
}

pub struct AdjustmentInput {
    pub warehouse_id: u64,
    pub reason: String,
    pub note: Option<String>,
    /// `(product_id, signed change)`.
    pub items: Vec<(u64, Decimal)>,
}

/// Saves a stock adjustment and applies it: the document, its lines, one stock movement per line, and an audit entry,
/// in one transaction. A line that would take a balance below zero refuses the whole adjustment
/// (`StockError::Insufficient`).
///
/// The document's id is reserved from its sequence before the stock is posted, so the movements can point at the
/// document while the document number, which locks the counter until commit, is still taken last (see
/// `post_stock_changes` for the lock order). A reserved id that is not used (the transaction rolled back) is simply
/// skipped; numbers, unlike ids, never have gaps.
pub async fn create_stock_adjustment(actor: &User, input: AdjustmentInput) -> laravel::Result<StockAdjustment> {
    if !REASONS.contains(&input.reason.as_str()) {
        return Err(AdjustmentError::UnknownReason.into());
    }
    if input.items.is_empty() {
        return Err(AdjustmentError::NoItems.into());
    }
    let note = input
        .note
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty());
    if input.reason == "other" && note.is_none() {
        return Err(AdjustmentError::NoteRequired.into());
    }
    let mut products: Vec<u64> = input.items.iter().map(|(product_id, _)| *product_id).collect();
    products.sort_unstable();
    products.dedup();
    if products.len() != input.items.len() {
        return Err(AdjustmentError::DuplicateProduct.into());
    }

    let tenant_id = current_tenant_id().ok_or_else(|| laravel::Error::msg("there is no active tenant"))?;

    within_tenant(async || {
        let id = db::query!("SELECT nextval(pg_get_serial_sequence('stock_adjustments', 'id'))")
            .scalar::<i64>()
            .await?
            .ok_or_else(|| laravel::Error::msg("the adjustment sequence returned nothing"))? as u64;

        let kind = if input.reason == "opening" {
            StockKind::Opening
        } else {
            StockKind::Adjustment
        };
        let changes = input
            .items
            .iter()
            .map(|(product_id, quantity_change)| StockChange {
                warehouse_id: input.warehouse_id,
                product_id: *product_id,
                quantity_change: quantity_change.clone(),
                kind,
                document_type: Some("stock_adjustment".to_string()),
                document_id: Some(id),
                note: None,
            })
            .collect();

        post_stock_changes(Some(actor.id), changes).await?;

        let number = next_document_number(Document::Adjustment, tenant_id).await?;
        let adjustment = create!(StockAdjustment {
            id,
            tenant_id,
            number,
            warehouse_id: input.warehouse_id,
            reason: input.reason.clone(),
            note,
            created_by_id: Some(actor.id),
        })
        .await?;

        for (product_id, quantity_change) in &input.items {
            create!(StockAdjustmentItem {
                tenant_id,
                adjustment_id: adjustment.id,
                product_id: *product_id,
                quantity_change: quantity_change.clone(),
            })
            .await?;
        }

        AuditLog::record(
            actor,
            "stock.adjusted",
            "stock_adjustment",
            adjustment.id,
            json!({
                "number": &adjustment.number,
                "warehouse_id": adjustment.warehouse_id,
                "reason": &adjustment.reason,
                "items": input.items.len(),
            }),
        )
        .await?;

        Ok(adjustment)
    })
    .await
}
