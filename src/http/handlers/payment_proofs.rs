use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::storage::{self, FileResponse};
use serde_json::{Value, json};

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct StorePaymentProof {
    #[validate(required, mimes("image/jpeg", "image/png", "application/pdf"), max_kilobytes(2048))]
    proof: UploadedFile,
}

/// Stores the proof on the private default disk, under a directory owned by the uploader.
pub async fn store(user: Authenticated<User>, Valid(form): Valid<StorePaymentProof>) -> laravel::Result<Json<Value>> {
    let path = form.proof.store(format!("payment-proofs/{}", user.id)).await?;

    Ok(Json(json!({ "path": path })))
}

/// Streams a stored proof back, but only from the signed-in user's own directory.
pub async fn show(user: Authenticated<User>, Params(name): Params<String>) -> laravel::Result<FileResponse> {
    laravel::abort_if(name.contains(".."), 404)?;

    storage::response(&format!("payment-proofs/{}/{name}", user.id))
}
