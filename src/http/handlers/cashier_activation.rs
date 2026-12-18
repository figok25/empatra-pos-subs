//! Activating and deactivating a cashier. Nothing is deleted: a deactivated cashier stays in the list and cannot
//! sign in.

use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::actions;
use crate::models::{AreaPolicy, User};

pub async fn store(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Redirect> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    actions::set_cashier_active(&user, id, true).await?;

    Ok(Redirect::to("/admin/cashiers").with("status", "Kasir diaktifkan."))
}

pub async fn destroy(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Redirect> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    actions::set_cashier_active(&user, id, false).await?;

    Ok(Redirect::to("/admin/cashiers").with("status", "Kasir dinonaktifkan."))
}
