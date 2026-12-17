//! Activating and deactivating a product. Nothing is deleted: a deactivated product stays in the list.

use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::actions;
use crate::models::{AreaPolicy, User};

pub async fn store(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Redirect> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    actions::set_product_active(&user, id, true).await?;

    Ok(Redirect::to("/admin/products").with("status", "Produk diaktifkan."))
}

pub async fn destroy(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Redirect> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    actions::set_product_active(&user, id, false).await?;

    Ok(Redirect::to("/admin/products").with("status", "Produk dinonaktifkan."))
}
