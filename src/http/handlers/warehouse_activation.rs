//! Activating and deactivating a warehouse. Nothing is deleted: a deactivated warehouse stays in the list.

use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::actions;
use crate::models::{AreaPolicy, User};

pub async fn store(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Redirect> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    actions::set_warehouse_active(&user, id, true).await?;

    Ok(Redirect::to("/admin/warehouses").with("status", "Gudang diaktifkan."))
}

pub async fn destroy(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Redirect> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    actions::set_warehouse_active(&user, id, false).await?;

    Ok(Redirect::to("/admin/warehouses").with("status", "Gudang dinonaktifkan."))
}
