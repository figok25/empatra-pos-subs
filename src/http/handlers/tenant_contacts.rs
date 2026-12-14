use laravel::auth::Authenticated;
use laravel::db;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;
use serde_json::json;

use crate::http::handlers::tenants::redirect_to_tenant;
use crate::models::{AreaPolicy, AuditLog, Tenant, User};

#[laravel::input]
pub struct UpdateContact {
    #[validate(regex(r"\A\+?[0-9][0-9 \-]{5,18}\z").message("Format :attribute tidak valid."), label = "telepon pemilik")]
    owner_phone: Option<String>,
}

impl ValidatesRequest for UpdateContact {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(AreaPolicy::platform, ()).await
    }
}

/// Changes the owner's phone number. The audit entry names what changed, never the number itself.
pub async fn update(
    actor: Authenticated<User>,
    mut tenant: Tenant,
    Valid(form): Valid<UpdateContact>,
) -> laravel::Result<Redirect> {
    if tenant.owner_phone == form.owner_phone {
        return Ok(redirect_to_tenant(&tenant, "Tidak ada perubahan."));
    }

    db::transaction(async |_| {
        update!(tenant {
            owner_phone: &form.owner_phone
        })
        .await?;

        AuditLog::record(
            &actor,
            "tenant.contact_updated",
            "tenant",
            tenant.id,
            json!({ "changed": ["owner_phone"] }),
        )
        .await
    })
    .await?;

    Ok(redirect_to_tenant(&tenant, "Kontak tenant disimpan."))
}
