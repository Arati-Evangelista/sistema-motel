use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_legacy_motel_url_redirects_to_apartments(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/motel")
        .acting_as(&user)
        .await
        .assert_redirect_to("/apartamentos");

    Ok(())
}
