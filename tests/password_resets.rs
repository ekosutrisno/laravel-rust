use app::http::handlers::sessions;
use app::models::User;
use app::social::KEYCLOAK;
use laravel::auth::ResetPasswordEmail;
use laravel::auth::social::Provider;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_forgot_password_page_renders(app: Application) {
    app.get("/forgot-password")
        .await
        .assert_inertia()
        .component("auth/ForgotPassword");
}

#[laravel::test]
async fn the_reset_password_page_renders_with_the_token_and_email(app: Application) {
    app.get("/reset-password/some-token?email=taylor%40example.com")
        .await
        .assert_inertia()
        .component("auth/ResetPassword")
        .equals("token", "some-token")
        .equals("email", "taylor@example.com");
}

#[laravel::test]
async fn users_can_reset_their_password(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect();

    let emails = mail.queued::<ResetPasswordEmail>();
    let token = &emails[0].mailable().token;

    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_to(route!(sessions::create)?);

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn users_without_a_password_can_set_one_with_a_reset(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = create!(User::factory() {
        password: None,
        provider: Provider::new(KEYCLOAK),
        provider_id: "kc-123",
    })
    .await?;

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect();

    let emails = mail.queued::<ResetPasswordEmail>();
    let token = &emails[0].mailable().token;

    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_to(route!(sessions::create)?);

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn unknown_emails_get_the_same_response_and_no_email(app: Application) {
    let mail = mail::fake();

    app.post("/forgot-password")
        .form([("email", "nobody@example.com")])
        .await
        .assert_redirect()
        .assert_session_has("status", "If that email has an account, we've sent it a reset link.");

    mail.assert_nothing_sent();
}

#[laravel::test]
async fn an_invalid_token_cannot_reset_a_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/reset-password")
        .form([
            ("token", "invalid-token"),
            ("email", user.email.as_str()),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_invalid(&["email"]);

    Ok(())
}
