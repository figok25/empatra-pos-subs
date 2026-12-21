//! Payments toward a received purchase, for the tenant's admin: record one, or cancel one with a reason. There is no
//! edit: a wrong payment is cancelled and the right one entered. The page that shows them is the purchase's.

use laravel::auth::Authenticated;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::ValidatesRequest;

use crate::actions::{self, PaymentInput};
use crate::models::{AreaPolicy, User};

#[laravel::input]
pub struct RecordPayment {
    #[validate(required.message(":Attribute wajib diisi."), decimal(0, 2).message(":Attribute maksimal 2 angka di belakang koma."), min_value(0.01).message(":Attribute harus lebih dari nol."), max_value(999999999999).message(":Attribute terlalu besar."), invalid = ":Attribute tidak valid.", label = "jumlah")]
    amount: Decimal,
    #[validate(required.message(":Attribute wajib diisi."), invalid = "Format :attribute tidak valid.", label = "tanggal bayar")]
    paid_on: Date,
    #[validate(required.message(":Attribute wajib diisi."), one_of("cash", "transfer", "qris", "other").message(":Attribute tidak valid."), label = "cara bayar")]
    payment_method: String,
    #[validate(max_length(255).message(":Attribute maksimal :max karakter."), label = "catatan")]
    note: Option<String>,
}

impl ValidatesRequest for RecordPayment {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(AreaPolicy::admin_panel, ()).await
    }
}

#[laravel::input]
pub struct CancelPayment {
    #[validate(required.message(":Attribute wajib diisi."), max_length(255).message(":Attribute maksimal :max karakter."), label = "alasan pembatalan")]
    reason: String,
}

impl ValidatesRequest for CancelPayment {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(AreaPolicy::admin_panel, ()).await
    }
}

pub async fn store(
    user: Authenticated<User>,
    Params(purchase_id): Params<u64>,
    Valid(form): Valid<RecordPayment>,
) -> laravel::Result<Redirect> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    actions::record_purchase_payment(
        &user,
        purchase_id,
        PaymentInput {
            amount: form.amount,
            paid_on: form.paid_on,
            payment_method: form.payment_method,
            note: form.note,
        },
    )
    .await?;

    Ok(Redirect::to(format!("/admin/purchases/{purchase_id}")).with("status", "Pembayaran tercatat."))
}

pub async fn cancel(
    user: Authenticated<User>,
    Params((purchase_id, payment_id)): Params<(u64, u64)>,
    Valid(form): Valid<CancelPayment>,
) -> laravel::Result<Redirect> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    actions::cancel_purchase_payment(&user, purchase_id, payment_id, &form.reason).await?;

    Ok(Redirect::to(format!("/admin/purchases/{purchase_id}")).with("status", "Pembayaran dibatalkan."))
}
