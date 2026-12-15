use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;

use crate::actions;
use crate::http::handlers::tenants::redirect_to_tenant;
use crate::models::{AreaPolicy, Tenant, User};

#[laravel::input]
pub struct ExtendTrial {
    #[validate(required.message(":Attribute wajib diisi."), min_value(1).message(":Attribute minimal :min."), max_value(90).message(":Attribute maksimal :max."), invalid = ":Attribute tidak valid.", label = "tambahan hari")]
    days: i32,
}

impl ValidatesRequest for ExtendTrial {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(AreaPolicy::platform, ()).await
    }
}

/// Adds days to the tenant's running trial.
pub async fn store(
    actor: Authenticated<User>,
    tenant: Tenant,
    Valid(form): Valid<ExtendTrial>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| actions::extend_trial(&actor, &tenant, form.days).await).await?;

    Ok(redirect_to_tenant(&tenant, "Trial diperpanjang."))
}
