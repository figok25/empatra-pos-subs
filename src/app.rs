use laravel::foundation::ApplicationBuilder;
use laravel::http::Method;
use laravel::inertia::props;
use laravel::prelude::*;
use laravel::{Application, inertia, model};
use serde_json::json;

use crate::http::middleware::{HandleInertiaRequests, TenantBlocked, example_middleware};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_errors(|errors, _| {
            // A form that the server refuses with 409 or 422 (an invoice that is no longer unpaid, a bank account
            // not set yet) goes back to the page with the reason in a banner, instead of a bare error page.
            errors.respond(|response, error, request| {
                let status = response.status();
                let refused_form = request.header("X-Inertia").is_some()
                    && request.method() != Method::GET
                    && (status == 409 || status == 422);
                if !refused_form {
                    return response;
                }

                Redirect::back()
                    .status(303)
                    .with("error", refusal_message(&error.to_string()))
                    .into_response()
            });
            errors.render(|error: &TenantBlocked, request, status| {
                if request.wants_json() {
                    return Some((status, Json(json!({ "message": error.to_string() }))).into_response());
                }

                let reason = match error {
                    TenantBlocked::Suspended => "suspended",
                    TenantBlocked::Lapsed => "lapsed",
                };
                let page = request.inertia()?.render(
                    "tenant/Blocked",
                    props! { "reason" => reason, "message" => error.to_string() },
                );

                Some((status, page).into_response())
            });
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}

/// The sentence shown to the user. Our own errors carry an Indonesian message; a bare status (`abort(409)`) only
/// carries the framework's English reason phrase, which we replace with a general sentence.
fn refusal_message(message: &str) -> String {
    match message {
        "" | "Conflict" | "Unprocessable Content" | "Unprocessable Entity" => {
            "Aksi ini tidak bisa dilakukan karena keadaan datanya sudah berubah. Muat ulang halaman lalu coba lagi."
                .to_string()
        }
        other => other.to_string(),
    }
}
