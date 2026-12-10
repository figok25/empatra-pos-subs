use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{areas, auth, dashboard, payment_proofs, plans, tenants};
use crate::http::middleware::{Needs, check_subscription, resolve_tenant};

pub fn routes(route: &mut Router) {
    route.get("/", dashboard::root);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);
        route.get("/platform", areas::platform);
        route.get("/platform/tenants/create", tenants::create);
        route.post("/platform/tenants", tenants::store);
        route.get("/platform/plans", plans::index);
        route.get("/platform/plans/create", plans::create);
        route.post("/platform/plans", plans::store);
        route.get("/platform/plans/{plan}/edit", plans::edit);
        route.put("/platform/plans/{plan}", plans::update);
        route.post("/logout", auth::logout);
        route.post("/payment-proofs", payment_proofs::store);
        route.get("/payment-proofs/{name}", payment_proofs::show);

        route.middleware(resolve_tenant).group(|route| {
            route.middleware(check_subscription(Needs::Billing)).group(|route| {
                route.get("/admin", areas::admin);
            });

            route.middleware(check_subscription(Needs::Operations)).group(|route| {
                route.get("/kasir", areas::cashier);
            });
        });
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
