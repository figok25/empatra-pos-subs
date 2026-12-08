//! Placeholder pages for the three areas. They exist so access can be enforced and tested now; the real
//! admin and cashier layouts replace them later in Phase 1.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{AreaPolicy, User, current_tenant_id};

pub async fn platform(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::platform, ()).await?;

    Ok(inertia::render("Dashboard", props! { "name" => &user.name }))
}

pub async fn admin(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    Ok(inertia::render(
        "Dashboard",
        props! { "name" => &user.name, "tenantId" => current_tenant_id() },
    ))
}

pub async fn cashier(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::cashier_panel, ()).await?;

    Ok(inertia::render(
        "Dashboard",
        props! { "name" => &user.name, "tenantId" => current_tenant_id() },
    ))
}
