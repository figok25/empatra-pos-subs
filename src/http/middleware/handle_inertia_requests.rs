use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use super::feature_gate::{Feature, has_feature};
use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        // What the tenant's plan includes, so the menu can leave out what it does not. `share` runs before
        // `resolve_tenant`, so the tenant comes from the signed-in user, the same place `resolve_tenant` reads it.
        let user: Option<User> = request.user().await?;
        let role = user.as_ref().map(|user| user.role);
        let members = match user.and_then(|user| user.tenant_id) {
            Some(tenant_id) => has_feature(tenant_id, Feature::Members).await?,
            None => false,
        };

        Ok(props! {
            features => serde_json::json!({ "members": members }),
            role => role,
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            flashError => request.session().ok().and_then(|session| session.get::<String>("error")),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
