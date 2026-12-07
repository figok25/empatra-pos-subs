use app::models::User;
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_upload_or_download_payment_proofs(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;

    app.post("/payment-proofs")
        .attach("proof", Attachment::fake_image("proof.png", 64, 64))
        .await
        .assert_redirect_to("/login");

    app.get("/payment-proofs/proof.png").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn users_can_upload_a_png_that_is_stored_privately(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let user = User::factory().create().await?;

    let response = app
        .post("/payment-proofs")
        .acting_as(&user)
        .attach("proof", Attachment::fake_image("proof.png", 64, 64))
        .await;

    response.assert_ok();

    let path = response.json()["path"]
        .as_str()
        .expect("the response has a path")
        .to_string();

    assert!(path.starts_with(&format!("payment-proofs/{}/", user.id)));
    disk.assert_exists(&path).await;

    Ok(())
}

#[laravel::test]
async fn files_that_are_not_images_or_pdfs_are_rejected(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;

    app.post("/payment-proofs")
        .acting_as(&user)
        .attach("proof", Attachment::fake("notes.txt", 10))
        .await
        .assert_invalid(&["proof"]);

    Ok(())
}

#[laravel::test]
async fn only_the_owner_can_download_a_proof(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;

    storage::put(&format!("payment-proofs/{}/proof.png", owner.id), "proof-bytes").await?;

    app.get("/payment-proofs/proof.png").acting_as(&owner).await.assert_ok();

    app.get("/payment-proofs/proof.png")
        .acting_as(&other)
        .await
        .assert_not_found();

    Ok(())
}
