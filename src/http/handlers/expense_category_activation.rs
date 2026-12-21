//! Activating and deactivating an expense category. Nothing is deleted: a deactivated category stays in the list.

use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::actions;
use crate::models::{AreaPolicy, User};

pub async fn store(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Redirect> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    actions::set_expense_category_active(&user, id, true).await?;

    Ok(Redirect::to("/admin/expense-categories").with("status", "Kategori pengeluaran diaktifkan."))
}

pub async fn destroy(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Redirect> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    actions::set_expense_category_active(&user, id, false).await?;

    Ok(Redirect::to("/admin/expense-categories").with("status", "Kategori pengeluaran dinonaktifkan."))
}
