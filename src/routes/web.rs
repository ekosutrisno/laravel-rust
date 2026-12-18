use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::head::Head;
use laravel::prelude::*;

use crate::http::handlers::{dashboard, sessions, social, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route
            .get("/login", sessions::create)
            .with_head(Head::new().title("Log in"));

        route.get("/auth/keycloak/redirect", social::redirect);
        route.get("/auth/keycloak/callback", social::callback);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);

        route
            .get("/dashboard", dashboard::show)
            .with_head(Head::new().title("Dashboard"));
    });

    route.fallback(async || laravel::abort(404));
}
