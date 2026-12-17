use laravel::errors::Status;
use laravel::http::{Next, Request, Response, middleware};

use crate::models::{Subscription, current_tenant_id};

/// A feature a plan may or may not include.
#[derive(Clone, Copy)]
pub enum Feature {
    Members,
}

#[derive(Debug, thiserror::Error, Status)]
pub enum FeatureBlocked {
    #[error("Fitur Member tidak tersedia di paket Anda. Perpanjang atau pilih paket yang menyertakannya.")]
    #[status(403)]
    Members,
}

/// Whether the plan the tenant is on includes `feature`, read from its subscription as it was when it started
/// (blueprint 5.4). A tenant without a subscription has none.
pub async fn has_feature(tenant_id: u64, feature: Feature) -> laravel::Result<bool> {
    let subscription = Subscription::latest_for(tenant_id).await?;

    Ok(subscription.is_some_and(|subscription| match feature {
        Feature::Members => subscription.has_members,
    }))
}

/// Register it after `resolve_tenant` and `check_subscription`; requests without an active tenant pass through.
/// The data of a feature the plan lost is kept: only its pages close.
#[middleware]
pub async fn require_feature(request: Request, next: Next, feature: Feature) -> laravel::Result<Response> {
    let Some(tenant_id) = current_tenant_id() else {
        return Ok(next.run(request).await);
    };

    if has_feature(tenant_id, feature).await? {
        Ok(next.run(request).await)
    } else {
        Err(match feature {
            Feature::Members => FeatureBlocked::Members.into(),
        })
    }
}
