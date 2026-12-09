use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::models::{Role, User};

/// Sends each user to the area that belongs to their role.
#[laravel::auth::page(home)]
pub async fn show(user: Authenticated<User>) -> laravel::Result<Redirect> {
    let area = match user.role {
        Role::SuperAdmin => "/platform",
        Role::TenantAdmin => "/admin",
        Role::Cashier => "/kasir",
    };

    Ok(Redirect::to(area))
}

/// The site root has no page of its own: everyone goes through the dashboard, which sends guests to login.
pub async fn root() -> laravel::Result<Redirect> {
    Ok(Redirect::to("/dashboard"))
}
