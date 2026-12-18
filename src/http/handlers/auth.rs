use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::http::handlers::dashboard;
use crate::models::User;

/// Shown at sign-in and when a session of a deactivated user ends. Same text, so the cashier hears one thing.
pub(crate) const DEACTIVATED: &str = "Akun ini dinonaktifkan. Hubungi admin usaha Anda.";

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required.message(":Attribute wajib diisi."), email.message(":Attribute harus berupa alamat email yang valid."), label = "email")]
    email: String,
    #[validate(required.message(":Attribute wajib diisi."), label = "password")]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    inertia::render("auth/Login", props! {})
}

pub async fn login(auth: Auth<User>, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", login.email.to_lowercase(), login.request().ip());

    rate_limit::check(&key, limit).await??;

    // `validate` then `login` is what `attempt` does; split so a deactivated user is told why. The password is
    // checked first, so the notice never confirms that an email exists to someone who does not know its password.
    let Some(user) = auth.validate(&login.email, &login.password).await? else {
        rate_limit::hit(&key, limit).await?;
        invalid!(email => "Email atau password salah.");
    };

    if user.deactivated_at.is_some() {
        invalid!(email => DEACTIVATED);
    }

    auth.login(&user).remember(login.remember).await?;

    rate_limit::clear(&key).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

pub async fn logout(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;

    inertia.clear_history();

    Ok(Redirect::to("/"))
}
