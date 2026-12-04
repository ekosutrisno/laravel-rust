use app::http::handlers::{email_verification_links, sessions};
use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_redirected_to_the_login_page(app: Application) -> laravel::Result<()> {
    app.get("/dashboard")
        .await
        .assert_redirect_to(route!(sessions::create)?);

    Ok(())
}

#[laravel::test]
async fn unverified_users_are_redirected_to_the_verification_notice(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(email_verification_links::create)?);

    Ok(())
}

#[laravel::test]
async fn verified_users_can_see_the_dashboard(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Dashboard")
        .equals("auth.user.email", user.email.as_str())
        .missing("auth.user.password");

    Ok(())
}
