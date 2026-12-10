use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_see_the_login_page_at_the_entry(app: Application) {
    app.get("/").await.assert_ok().assert_inertia().component("Auth/Login");
}

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/motel").await.assert_redirect_to("/");
}

#[laravel::test]
async fn invalid_credentials_stay_on_the_login_page(app: Application) -> laravel::Result<()> {
    User::factory().create().await?;

    app.post("/login")
        .from("/")
        .form([("email", "nao-existe@example.com"), ("password", "password")])
        .await
        .assert_invalid_messages(&[("email", "E-mail ou senha não conferem.")]);

    Ok(())
}

#[laravel::test]
async fn users_can_sign_in_and_sign_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/apartamentos");

    app.post("/logout").acting_as(&user).await.assert_redirect_to("/");

    Ok(())
}
