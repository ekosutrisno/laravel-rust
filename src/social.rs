use laravel::auth::social::{self, Driver, Profile, Tokens};
use url::Url;

use crate::config::services::KeycloakConfig;

pub const KEYCLOAK: &str = "keycloak";

pub struct Keycloak {
    pub url: String,
    pub realm: String,
}

impl Keycloak {
    pub fn new(config: &KeycloakConfig) -> Self {
        Self {
            url: config.url.clone(),
            realm: config.realm.clone(),
        }
    }

    pub fn logout_url(&self, client_id: &str, post_logout_redirect_uri: &str) -> Result<String, url::ParseError> {
        let mut url = Url::parse(&self.endpoint("logout"))?;
        url.query_pairs_mut()
            .append_pair("client_id", client_id)
            .append_pair("post_logout_redirect_uri", post_logout_redirect_uri);

        Ok(url.into())
    }

    fn endpoint(&self, name: &str) -> String {
        format!(
            "{}/realms/{}/protocol/openid-connect/{name}",
            self.url.trim_end_matches('/'),
            self.realm
        )
    }
}

impl Driver for Keycloak {
    fn authorize_url(&self) -> String {
        self.endpoint("auth")
    }

    fn token_url(&self) -> String {
        self.endpoint("token")
    }

    fn scopes(&self) -> &[&str] {
        &["openid", "profile", "email"]
    }

    async fn user(&self, tokens: &Tokens<'_>) -> Result<Profile, social::Error> {
        tokens.user_info(self.endpoint("userinfo")).await
    }
}
