use app::http::handlers::{dashboard, sessions};
use app::models::User;
use app::social::KEYCLOAK;
use laravel::auth::social::{self, Provider};
use laravel::model::create;
use laravel::testing::prelude::*;

const LOGOUT_URL: &str = "https://sso.example.com/realms/acme/protocol/openid-connect/logout?client_id=laravel-app&post_logout_redirect_uri=https%3A%2F%2Fapp.example.com";

fn app_with_keycloak() -> Application {
    app::testing::configure()
        .with_envs([
            ("APP_URL", "https://app.example.com"),
            ("KEYCLOAK_URL", "https://sso.example.com/"),
            ("KEYCLOAK_REALM", "acme"),
            ("KEYCLOAK_CLIENT_ID", "laravel-app"),
            ("KEYCLOAK_CLIENT_SECRET", "secret"),
        ])
        .create()
}

fn app_without_keycloak() -> Application {
    app::testing::configure()
        .with_envs([("KEYCLOAK_CLIENT_ID", ""), ("KEYCLOAK_CLIENT_SECRET", "")])
        .create()
}

#[laravel::test]
async fn the_redirect_route_sends_users_to_keycloak(app: Application) {
    let social = social::fake();

    app.get("/auth/keycloak/redirect").await.assert_redirect();

    social.assert_redirected(KEYCLOAK);
}

#[laravel::test(app = app_with_keycloak)]
async fn the_redirect_route_targets_the_configured_realm(app: Application) {
    app.get("/auth/keycloak/redirect")
        .await
        .assert_redirect_contains("https://sso.example.com/realms/acme/protocol/openid-connect/auth?")
        .assert_redirect_contains("client_id=laravel-app")
        .assert_redirect_contains("scope=openid+profile+email");
}

#[laravel::test(app = app_without_keycloak)]
async fn the_redirect_route_is_not_found_until_keycloak_is_configured(app: Application) {
    app.get("/auth/keycloak/redirect").await.assert_not_found();
}

#[laravel::test]
async fn a_first_keycloak_login_creates_a_verified_user(app: Application) -> laravel::Result<()> {
    let _social = social::fake().with(
        KEYCLOAK,
        social::User::fake("kc-123")
            .name("Taylor Otwell")
            .verified_email("Taylor@Example.com"),
    );

    let response = app.get("/auth/keycloak/callback").await;

    response
        .assert_redirect_to(route!(dashboard::show)?)
        .assert_authenticated()
        .assert_session_has("auth.sso_provider", KEYCLOAK);

    app.get("/dashboard").with_cookies_from(&response).await.assert_ok();

    let user = User::first_where(User::email.eq("taylor@example.com"))
        .await?
        .expect("the user was created");
    assert_eq!(user.name, "Taylor Otwell");
    assert_eq!(user.provider, Some(Provider::new(KEYCLOAK)));
    assert_eq!(user.provider_id.as_deref(), Some("kc-123"));
    assert!(user.password.is_none());
    assert!(user.email_verified_at.is_some());

    Ok(())
}

#[laravel::test]
async fn returning_users_are_found_by_their_keycloak_id(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() {
        email: "taylor@example.com",
        provider: Provider::new(KEYCLOAK),
        provider_id: "kc-123",
    })
    .await?;
    let _social = social::fake().with(
        KEYCLOAK,
        social::User::fake("kc-123").verified_email("taylor@new-domain.com"),
    );

    app.get("/auth/keycloak/callback")
        .await
        .assert_redirect_to(route!(dashboard::show)?)
        .assert_authenticated_as(&user);

    app.assert_database_count("users", 1).await;

    Ok(())
}

#[laravel::test]
async fn verified_password_users_are_linked_and_keep_their_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: "taylor@example.com", password: "password" }).await?;
    let _social = social::fake().with(
        KEYCLOAK,
        social::User::fake("kc-123").verified_email("taylor@example.com"),
    );

    app.get("/auth/keycloak/callback").await.assert_authenticated_as(&user);

    let linked = User::find_or_fail(user.id).await?;
    assert_eq!(linked.provider, Some(Provider::new(KEYCLOAK)));
    assert_eq!(linked.provider_id.as_deref(), Some("kc-123"));

    app.post("/login")
        .form([("email", "taylor@example.com"), ("password", "password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn unverified_password_users_lose_their_password_when_linked(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory().unverified() { email: "taylor@example.com", password: "password" }).await?;
    let _social = social::fake().with(
        KEYCLOAK,
        social::User::fake("kc-123").verified_email("taylor@example.com"),
    );

    app.get("/auth/keycloak/callback").await.assert_authenticated_as(&user);

    let linked = User::find_or_fail(user.id).await?;
    assert_eq!(linked.provider_id.as_deref(), Some("kc-123"));
    assert!(linked.password.is_none());
    assert!(linked.email_verified_at.is_some());

    app.post("/login")
        .form([("email", "taylor@example.com"), ("password", "password")])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn unverified_keycloak_emails_are_refused(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let _social = social::fake().with(KEYCLOAK, social::User::fake("kc-123").unverified_email(&user.email));

    app.get("/auth/keycloak/callback")
        .await
        .assert_redirect_to(route!(sessions::create)?)
        .assert_session_has("status", "We couldn't confirm your email address.")
        .assert_guest();

    app.assert_database_count("users", 1).await;
    assert!(User::find_or_fail(user.id).await?.provider_id.is_none());

    Ok(())
}

#[laravel::test]
async fn emails_linked_to_another_keycloak_account_are_refused(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() {
        email: "taylor@example.com",
        provider: Provider::new(KEYCLOAK),
        provider_id: "kc-original",
    })
    .await?;
    let _social = social::fake().with(
        KEYCLOAK,
        social::User::fake("kc-other").verified_email("taylor@example.com"),
    );

    app.get("/auth/keycloak/callback")
        .await
        .assert_redirect_to(route!(sessions::create)?)
        .assert_session_has(
            "status",
            "This email address is already linked to a different Keycloak account.",
        )
        .assert_guest();

    app.assert_database_count("users", 1).await;
    assert_eq!(
        User::find_or_fail(user.id).await?.provider_id.as_deref(),
        Some("kc-original")
    );

    Ok(())
}

#[laravel::test]
async fn cancelled_keycloak_logins_return_to_the_login_page(app: Application) -> laravel::Result<()> {
    let _social = social::fake().denied(KEYCLOAK);

    app.get("/auth/keycloak/callback")
        .await
        .assert_redirect_to(route!(sessions::create)?)
        .assert_session_has("status", "The Keycloak login was cancelled.")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn logged_in_users_are_redirected_away_from_keycloak_login(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let _social = social::fake();

    app.get("/auth/keycloak/redirect")
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(dashboard::show)?);

    Ok(())
}

#[laravel::test(app = app_with_keycloak)]
async fn logging_out_of_a_keycloak_session_logs_out_of_keycloak(app: Application) {
    let _social = social::fake().with(
        KEYCLOAK,
        social::User::fake("kc-123").verified_email("taylor@example.com"),
    );

    let login = app.get("/auth/keycloak/callback").await;

    app.post("/logout")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to(LOGOUT_URL)
        .assert_guest();

    let login = app.get("/auth/keycloak/callback").await;

    app.post("/logout")
        .with_cookies_from(&login)
        .header("x-inertia", "true")
        .await
        .assert_status(409)
        .assert_header("x-inertia-location", LOGOUT_URL)
        .assert_guest();
}

#[laravel::test(app = app_with_keycloak)]
async fn logging_out_of_a_password_session_stays_in_the_app(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    app.post("/logout")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    Ok(())
}

#[laravel::test(app = app_without_keycloak)]
async fn the_login_page_hides_keycloak_until_it_is_configured(app: Application) {
    app.get("/login")
        .await
        .assert_inertia()
        .component("auth/Login")
        .equals("keycloak", false);
}

#[laravel::test(app = app_with_keycloak)]
async fn the_login_page_offers_keycloak_once_it_is_configured(app: Application) {
    app.get("/login")
        .await
        .assert_inertia()
        .component("auth/Login")
        .equals("keycloak", true);
}
