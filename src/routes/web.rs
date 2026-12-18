use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequireVerifiedEmail};
use laravel::head::Head;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{
    dashboard, email_verification_links, password_reset_links, password_resets, registrations, sessions, social,
    verified_emails, welcome,
};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route
            .get("/register", registrations::create)
            .with_head(Head::new().title("Register"));
        route
            .post("/register", registrations::store)
            .middleware(Throttle::per_minute(6).bucket("registrations"));

        route
            .get("/login", sessions::create)
            .with_head(Head::new().title("Log in"));
        route.post("/login", sessions::store);

        route.get("/auth/keycloak/redirect", social::redirect);
        route.get("/auth/keycloak/callback", social::callback);

        route
            .get("/forgot-password", password_reset_links::create)
            .with_head(Head::new().title("Forgot password"));
        route
            .post("/forgot-password", password_reset_links::store)
            .middleware(Throttle::per_minute(6).bucket("password-reset-links"));

        route
            .get("/reset-password/{token}", password_resets::create)
            .with_head(Head::new().title("Reset password"));
        route
            .post("/reset-password", password_resets::store)
            .middleware(Throttle::per_minute(6).bucket("password-resets"));
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);

        route
            .get("/verify-email", email_verification_links::create)
            .with_head(Head::new().title("Verify email"));
        route
            .post("/verify-email", email_verification_links::store)
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));
        route
            .get("/verify-email/{id}/{hash}", verified_emails::store)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));

        route.middleware(RequireVerifiedEmail).group(|route| {
            route
                .get("/dashboard", dashboard::show)
                .with_head(Head::new().title("Dashboard"));
        });
    });

    route.fallback(async || laravel::abort(404));
}
