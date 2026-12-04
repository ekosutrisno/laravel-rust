use app::http::handlers::{dashboard, email_verification_links};
use app::models::User;
use laravel::auth::{MustVerifyEmail, VerificationEmail};
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn unverified_users_see_the_verification_notice(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get("/verify-email")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("auth/VerifyEmail")
        .equals("email", user.email.as_str());

    Ok(())
}

#[laravel::test]
async fn verified_users_skip_the_verification_notice(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/verify-email")
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(dashboard::show)?);

    Ok(())
}

#[laravel::test]
async fn users_can_verify_their_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.post("/verify-email").acting_as(&user).await.assert_redirect();

    let emails = mail.queued::<VerificationEmail>();
    let link = &emails[0].mailable().url;

    app.get(link)
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(dashboard::show)?);

    assert!(User::find_or_fail(user.id).await?.has_verified_email());

    Ok(())
}

#[laravel::test]
async fn a_tampered_link_returns_to_the_notice(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get(format!("/verify-email/{}/not-the-hash", user.id))
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(email_verification_links::create)?);

    assert!(!User::find_or_fail(user.id).await?.has_verified_email());

    Ok(())
}
