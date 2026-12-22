//! Selling, for the cashier panel (blueprint 4.3 D). There is no page here yet: the cashier screen (patch 4.6) sends
//! the sale as JSON and shows what comes back. The prices are never part of the request; the server reads them from
//! the products.

use laravel::auth::Authenticated;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;
use serde_json::json;

use crate::actions::{self, SaleInput, SaleLine};
use crate::models::{AreaPolicy, User};

#[laravel::input]
pub struct SaleForm {
    #[validate(required.message(":Attribute wajib diisi."), min_value(1).message(":Attribute tidak valid."), invalid = ":Attribute tidak valid.", label = "outlet")]
    outlet_id: u64,
    #[validate(min_value(1).message(":Attribute tidak valid."), invalid = ":Attribute tidak valid.", label = "member")]
    member_id: Option<u64>,
    #[validate(required.message(":Attribute wajib diisi."), min_length(16).message(":Attribute minimal :min karakter."), max_length(64).message(":Attribute maksimal :max karakter."), label = "kunci transaksi")]
    idempotency_key: String,
    #[validate(required.message(":Attribute wajib diisi."), one_of("cash", "transfer", "qris", "other").message(":Attribute tidak valid."), label = "cara bayar")]
    payment_method: String,
    #[validate(decimal(0, 2).message(":Attribute maksimal 2 angka di belakang koma."), min_value(0.01).message(":Attribute harus lebih dari nol."), max_value(999999999999).message(":Attribute terlalu besar."), invalid = ":Attribute tidak valid.", label = "uang diterima")]
    tendered: Option<Decimal>,
    #[validate(required.message("Tambahkan minimal satu produk."), min_items(1).message("Tambahkan minimal satu produk."), max_items(100).message("Maksimal :max produk dalam satu penjualan."))]
    items: Vec<SaleLineForm>,
}

#[laravel::input]
pub struct SaleLineForm {
    #[validate(required.message(":Attribute wajib diisi."), min_value(1).message(":Attribute tidak valid."), invalid = ":Attribute tidak valid.", label = "produk")]
    product_id: u64,
    #[validate(required.message(":Attribute wajib diisi."), decimal(0, 3).message(":Attribute maksimal 3 angka di belakang koma."), min_value(0.001).message(":Attribute harus lebih dari nol."), max_value(1000000).message(":Attribute maksimal :max."), invalid = ":Attribute tidak valid.", label = "jumlah")]
    quantity: Decimal,
}

impl ValidatesRequest for SaleForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(AreaPolicy::cashier_panel, ()).await
    }
}

pub async fn store(
    user: Authenticated<User>,
    Valid(form): Valid<SaleForm>,
) -> laravel::Result<Json<serde_json::Value>> {
    user.authorize(AreaPolicy::cashier_panel, ()).await?;

    let outcome = actions::create_sale(
        &user,
        SaleInput {
            outlet_id: form.outlet_id,
            member_id: form.member_id,
            idempotency_key: form.idempotency_key,
            payment_method: form.payment_method,
            tendered: form.tendered,
            lines: form
                .items
                .into_iter()
                .map(|line| SaleLine {
                    product_id: line.product_id,
                    quantity: line.quantity,
                })
                .collect(),
        },
    )
    .await?;

    Ok(Json(json!({
        "id": outcome.sale.id,
        "number": &outcome.sale.number,
        "total": outcome.sale.total.to_string(),
        "payment_method": &outcome.payment.payment_method,
        "tendered": outcome.payment.tendered.as_ref().map(|amount| amount.to_string()),
        "change": outcome.payment.change_given.as_ref().map(|amount| amount.to_string()),
        "replayed": outcome.replayed,
    })))
}
