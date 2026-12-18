use laravel::auth::Auth;
use laravel::auth::social;
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::http::handlers::{dashboard, sessions};
use crate::models::User;
use crate::social::KEYCLOAK;

pub const PROVIDER_SESSION_KEY: &str = "auth.sso_provider";

const CANCELLED: &str = "The Keycloak login was cancelled.";
const UNCONFIRMED_EMAIL: &str = "We couldn't confirm your email address.";
const LINKED_ELSEWHERE: &str = "This email address is already linked to a different Keycloak account.";

pub async fn redirect() -> laravel::Result<Redirect> {
    social::redirect(KEYCLOAK)
}

pub async fn callback(auth: Auth<User>, session: Session) -> laravel::Result<Redirect> {
    let profile = match social::user(KEYCLOAK).await {
        Ok(profile) => profile,
        Err(social::Error::Denied) => return Ok(redirect!(sessions::create).with("status", CANCELLED)),
        Err(error) => return Err(error.into()),
    };

    let user = match find_or_create_user(&profile).await? {
        Ok(user) => user,
        Err(refusal) => return Ok(redirect!(sessions::create).with("status", refusal)),
    };

    // A remember cookie would keep the user logged in here after they log out of Keycloak...
    auth.login(&user).remember(false).await?;

    session.put(PROVIDER_SESSION_KEY, KEYCLOAK);

    Ok(Redirect::intended(dashboard::show, ()))
}

async fn find_or_create_user(profile: &social::User) -> laravel::Result<Result<User, &'static str>> {
    let linked = User::first_where(User::provider.eq(&profile.provider) & User::provider_id.eq(&profile.id)).await?;

    if let Some(user) = linked {
        return Ok(Ok(user));
    }

    let Some(email) = profile.verified_email().map(str::to_lowercase) else {
        return Ok(Err(UNCONFIRMED_EMAIL));
    };

    if let Some(mut user) = User::first_where(User::email.eq(&email)).await? {
        if user.provider.is_some() {
            return Ok(Err(LINKED_ELSEWHERE));
        }

        // Whoever registered this unverified address may not own it, so their password must not survive linking...
        if user.email_verified_at.is_none() {
            update!(user {
                password: None,
                email_verified_at: laravel::now()
            })
            .await?;
        }

        update!(user {
            provider: &profile.provider,
            provider_id: &profile.id
        })
        .await?;

        return Ok(Ok(user));
    }

    let user = create!(User {
        name: profile.name.as_deref().unwrap_or(&email),
        email: &email,
        email_verified_at: laravel::now(),
        provider: &profile.provider,
        provider_id: &profile.id,
    })
    .await?;

    Ok(Ok(user))
}
