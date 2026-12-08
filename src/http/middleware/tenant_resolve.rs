use laravel::auth::Auth;
use laravel::http::{Next, Request, Response, middleware};

use crate::models::{User, set_current_tenant_id};

/// Makes the signed-in user's tenant the active tenant. Register it after `Authenticate`. The tenant comes
/// from the user record only; query strings, headers and form fields are never consulted.
#[middleware]
pub async fn resolve_tenant(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    if let Some(tenant_id) = auth.user().await?.and_then(|user| user.tenant_id) {
        set_current_tenant_id(tenant_id);
    }

    Ok(next.run(request).await)
}
