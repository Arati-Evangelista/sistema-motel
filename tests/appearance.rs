use app::models::{AccessPlan, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_change_appearance(app: Application) {
    app.get("/configuracoes/aparencia").await.assert_redirect_to("/");
    app.put("/configuracoes/aparencia")
        .form([("appearance_theme", "dark")])
        .await
        .assert_redirect_to("/");
}

#[laravel::test]
async fn appearance_is_validated_and_saved_for_the_current_user(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let plan = create!(AccessPlan {
        name: "Sem permissões",
        description: None,
        is_admin: false,
    })
    .await?;
    update!(user {
        access_plan_id: plan.id
    })
    .await?;

    app.get("/configuracoes/aparencia")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Configuracoes/Aparencia")
        .equals("user.appearanceTheme", "light")
        .equals("user.reduceMotion", false);

    app.put("/configuracoes/aparencia")
        .acting_as(&user)
        .from("/configuracoes/aparencia")
        .form([("appearance_theme", "invalid")])
        .await
        .assert_invalid(&["appearance_theme"]);

    app.put("/configuracoes/aparencia")
        .acting_as(&user)
        .form([
            ("appearance_theme", "dark"),
            ("reduce_motion", "1"),
            ("id", &other.id.to_string()),
        ])
        .await
        .assert_redirect_to("/configuracoes/aparencia");

    let updated = User::find_or_fail(user.id).await?;
    let unchanged = User::find_or_fail(other.id).await?;
    assert_eq!(updated.appearance_theme, "dark");
    assert!(updated.reduce_motion);
    assert_eq!(unchanged.appearance_theme, "light");
    assert!(!unchanged.reduce_motion);

    app.get("/configuracoes/aparencia")
        .acting_as(&updated)
        .await
        .assert_inertia()
        .equals("user.appearanceTheme", "dark")
        .equals("user.reduceMotion", true);

    app.put("/configuracoes/aparencia")
        .acting_as(&updated)
        .form([("appearance_theme", "system")])
        .await
        .assert_redirect_to("/configuracoes/aparencia");
    let updated = User::find_or_fail(user.id).await?;
    assert_eq!(updated.appearance_theme, "system");
    assert!(!updated.reduce_motion);

    let custom_palette = r##"{"sidebarBg":"#0f2537","topbarBg":"#ffffff","pageBg":"#f2f6fa","surfaceBg":"#ffffff","accent":"#145374","text":"#12263a"}"##;
    app.put("/configuracoes/aparencia")
        .acting_as(&updated)
        .from("/configuracoes/aparencia")
        .form([("appearance_theme", "light"), ("daily_alert_minutes", "-5")])
        .await
        .assert_invalid(&["daily_alert_minutes"]);

    app.put("/configuracoes/aparencia")
        .acting_as(&updated)
        .form([
            ("appearance_theme", "light"),
            ("color_plan", "personalizado"),
            ("color_palette", custom_palette),
            ("daily_alert_minutes", "25"),
        ])
        .await
        .assert_redirect_to("/configuracoes/aparencia");
    let updated = User::find_or_fail(user.id).await?;
    assert_eq!(updated.color_plan, "personalizado");
    assert_eq!(updated.daily_alert_minutes, 25);
    assert!(
        updated
            .color_palette
            .as_deref()
            .is_some_and(|raw| raw.contains("#0f2537"))
    );

    app.get("/configuracoes/aparencia")
        .acting_as(&updated)
        .await
        .assert_inertia()
        .equals("user.dailyAlertMinutes", 25);

    Ok(())
}
