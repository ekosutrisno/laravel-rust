use app::http::handlers::{dashboard, sessions};
use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_login_page_renders(app: Application) {
    app.get("/login").await.assert_inertia().component("auth/Login");
}

#[laravel::test]
async fn password_logins_are_rejected(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    let response = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    response.assert_status(405);

    app.get("/dashboard")
        .with_cookies_from(&response)
        .await
        .assert_redirect_to(route!(sessions::create)?)
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn the_password_pages_are_gone(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/register").await.assert_not_found();
    app.get("/forgot-password").await.assert_not_found();
    app.get("/reset-password/some-token").await.assert_not_found();
    app.get("/verify-email").acting_as(&user).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn logged_in_users_are_redirected_away_from_the_login_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/login")
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(dashboard::show)?);

    Ok(())
}

#[laravel::test]
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    Ok(())
}
