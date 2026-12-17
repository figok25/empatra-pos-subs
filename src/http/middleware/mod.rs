mod feature_gate;
mod handle_inertia_requests;
mod subscription_check;
mod tenant_resolve;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use feature_gate::{Feature, FeatureBlocked, has_feature, require_feature};
pub use handle_inertia_requests::HandleInertiaRequests;
pub use subscription_check::{Needs, TenantBlocked, check_subscription};
pub use tenant_resolve::resolve_tenant;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
