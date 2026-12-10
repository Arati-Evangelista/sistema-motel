use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{InvalidInput, ValidRequest};

use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(
        required.message("Informe o e-mail."),
        regex(r"\A[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}\z").message("Informe um e-mail válido."),
    )]
    email: String,
    #[validate(required.message("Informe a senha."))]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::auth::page(login)]
pub async fn show() -> Page {
    inertia::render("Auth/Login", props! {})
}

pub async fn store(auth: Auth<User>, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", login.email.to_lowercase(), login.request().ip());

    if rate_limit::check(&key, limit).await?.is_err() {
        return Err(invalid_login("Muitas tentativas. Aguarde um minuto e tente novamente.").into());
    }

    if let Err(error) = auth
        .attempt(&login.email, &login.password)
        .remember(login.remember)
        .await
    {
        rate_limit::hit(&key, limit).await?;

        if error.is::<InvalidInput>() {
            return Err(invalid_login("E-mail ou senha não conferem.").into());
        }

        return Err(error);
    }

    rate_limit::clear(&key).await?;

    Ok(Redirect::intended(crate::http::handlers::apartment_board::index, ()))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();

    Ok(Redirect::to("/").with("status", "Você saiu da conta."))
}

fn invalid_login(message: &str) -> InvalidInput {
    InvalidInput::new().with("email", message)
}
