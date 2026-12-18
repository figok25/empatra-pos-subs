//! An admin sets a new password for a cashier. The cashier's open sessions end with it.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;

use super::tenant_context::tenant_context;
use crate::actions;
use crate::models::{AreaPolicy, User};

#[laravel::input]
pub struct ResetPassword {
    #[validate(bail, required.message(":Attribute wajib diisi."), min_length(8).message(":Attribute minimal :min karakter."), max_length(72).message(":Attribute maksimal :max karakter."), label = "kata sandi baru")]
    password: String,
}

impl ValidatesRequest for ResetPassword {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(AreaPolicy::admin_panel, ()).await
    }
}

pub async fn edit(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Page> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let (tenant, access) = tenant_context().await?;
    let cashier = actions::find_cashier(tenant.id, id).await?;

    Ok(inertia::render(
        "admin/cashiers/Password",
        props! { "name" => &user.name, "tenant" => &tenant.name, "access" => access, "cashier" => cashier },
    ))
}

pub async fn update(
    user: Authenticated<User>,
    Params(id): Params<u64>,
    Valid(form): Valid<ResetPassword>,
) -> laravel::Result<Redirect> {
    user.authorize(AreaPolicy::admin_panel, ()).await?;

    let cashier = actions::reset_cashier_password(&user, id, form.password).await?;

    Ok(Redirect::to("/admin/cashiers").with(
        "status",
        format!("Kata sandi {} sudah diganti. Kasir itu perlu masuk lagi.", cashier.name),
    ))
}
