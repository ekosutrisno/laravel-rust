use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct KeycloakConfig {
    #[env("KEYCLOAK_URL", default = "http://localhost:8080")]
    pub url: String,
    #[env("KEYCLOAK_REALM", default = "master")]
    pub realm: String,
}
