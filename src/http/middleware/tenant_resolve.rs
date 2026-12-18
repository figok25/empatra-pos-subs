use laravel::auth::Auth;
use laravel::http::{IntoResponse, Next, Request, Response, middleware};
use laravel::prelude::*;

use crate::http::handlers::auth::DEACTIVATED;
use crate::models::{User, set_current_tenant_id};

/// Makes the signed-in user's tenant the active tenant. Register it after `Authenticate`. The tenant comes
/// from the user record only; query strings, headers and form fields are never consulted.
///
/// A user an admin has deactivated is signed out here, on the next request of a session that was already open
/// (D77): the check reads the user this request already loaded, so it costs no query.
#[middleware]
pub async fn resolve_tenant(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let user = auth.user().await?;

    if user.as_ref().is_some_and(|user| user.deactivated_at.is_some()) {
        auth.logout().await?;

        return Ok(Redirect::to("/login").with("error", DEACTIVATED).into_response());
    }

    if let Some(tenant_id) = user.and_then(|user| user.tenant_id) {
        set_current_tenant_id(tenant_id);
    }

    Ok(next.run(request).await)
}
