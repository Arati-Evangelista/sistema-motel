use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_open_dashboard(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/");
}

#[laravel::test]
async fn authenticated_users_can_view_dashboard_summary(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for periodo in ["dia", "semana", "mes", "ano"] {
        app.get(format!("/dashboard?periodo={periodo}&ano=2026&mes=12&dia=2026-12-10"))
            .acting_as(&user)
            .await
            .assert_inertia()
            .component("Dashboard")
            .has("motel")
            .has("finance")
            .has("charts")
            .equals("charts.period", periodo)
            .has("charts.availableYears")
            .has("stock")
            .has("system");
    }
    Ok(())
}
