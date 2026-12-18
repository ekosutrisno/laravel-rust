use laravel::auth::Auth;
use laravel::config::Section;
use laravel::config::social::Social;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::url;

use crate::config::services::KeycloakConfig;
use crate::http::handlers::social;
use crate::models::User;
use crate::social::{KEYCLOAK, Keycloak};

#[laravel::auth::page(login)]
pub async fn create(oauth: Section<Social>) -> Page {
    inertia::render("auth/Login", props! { keycloak => oauth.client(KEYCLOAK).is_some() })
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
