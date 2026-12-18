use laravel::auth::Auth;
use laravel::config::Section;
use laravel::config::social::Social;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::url;
use laravel::validation::ValidRequest;

use crate::config::services::KeycloakConfig;
use crate::http::handlers::{dashboard, social};
use crate::models::User;
use crate::social::{KEYCLOAK, Keycloak};

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::auth::page(login)]
pub async fn create(oauth: Section<Social>) -> Page {
    inertia::render("auth/Login", props! { keycloak => oauth.client(KEYCLOAK).is_some() })
}

pub async fn store(auth: Auth<User>, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", login.email, login.request().ip());

    rate_limit::check(&key, limit).await??;

    if let Err(error) = auth
        .attempt(&login.email, &login.password)
        .remember(login.remember)
        .await
    {
        rate_limit::hit(&key, limit).await?;
        return Err(error);
    }

    rate_limit::clear(&key).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

pub async fn destroy(
    auth: Auth<User>,
    inertia: Inertia,
    session: Session,
    oauth: Section<Social>,
    keycloak: Section<KeycloakConfig>,
) -> laravel::Result<Response> {
    let sso_provider: Option<String> = session.get(social::PROVIDER_SESSION_KEY);

    auth.logout().await?;

    inertia.clear_history();

    if sso_provider.as_deref() == Some(KEYCLOAK)
        && let Some(client) = oauth.client(KEYCLOAK)
    {
        let logout_url = Keycloak::new(&keycloak).logout_url(&client.client_id, &url::to("/"))?;

        return Ok(inertia.location(logout_url).into_response());
    }

    Ok(Redirect::to("/").into_response())
}
