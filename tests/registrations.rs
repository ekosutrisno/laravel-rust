use app::http::handlers::dashboard;
use app::models::User;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_registration_page_renders(app: Application) {
    app.get("/register").await.assert_inertia().component("auth/Register");
}

#[laravel::test]
async fn new_users_can_register(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    app.post("/register")
        .form([
            ("name", "Taylor Otwell"),
            ("email", "Taylor@Example.com"),
            ("password", "password"),
            ("password_confirmation", "password"),
        ])
        .await
        .assert_redirect_to(route!(dashboard::show)?)
        .assert_authenticated();

    app.assert_database_has(
        "users",
        json!({ "name": "Taylor Otwell", "email": "taylor@example.com" }),
    )
    .await;

    mail.assert_queued_where::<VerificationEmail>(|email| email.has_to("taylor@example.com"));

    Ok(())
}

#[laravel::test]
async fn registration_requires_a_unique_email_and_confirmed_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/register")
        .form([
            ("name", "Taylor Otwell"),
            ("email", user.email.as_str()),
            ("password", "password"),
            ("password_confirmation", "different"),
        ])
        .await
        .assert_invalid(&["email", "password"])
        .assert_guest();

    Ok(())
}
