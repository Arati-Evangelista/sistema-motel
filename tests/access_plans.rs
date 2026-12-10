use app::models::{AccessPlan, AccessPlanOption, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

#[laravel::test]
async fn default_users_receive_the_administrator_plan(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let plan = AccessPlan::find_or_fail(user.access_plan_id).await?;

    assert_eq!(plan.name, "Administrador");
    assert!(plan.is_admin);

    app.get("/configuracoes/planos-de-acesso")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Configuracoes/PlanosDeAcesso")
        .equals("plans.0.name", "Administrador")
        .equals("plans.0.isAdmin", true);

    Ok(())
}

#[laravel::test]
async fn administrators_can_create_a_plan_with_selected_options(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.post("/configuracoes/planos-de-acesso")
        .acting_as(&admin)
        .form([
            ("name", "Recepção"),
            ("description", "Acesso operacional"),
            ("option_keys", "motel.apartments,motel.governance"),
        ])
        .await
        .assert_redirect_to("/configuracoes/planos-de-acesso");

    let plan = AccessPlan::query()
        .filter(AccessPlan::name.eq("Recepção"))
        .first()
        .await?
        .expect("created access plan");
    assert!(!plan.is_admin);

    let permissions = AccessPlanOption::query()
        .filter(AccessPlanOption::access_plan_id.eq(plan.id))
        .get()
        .await?;
    assert_eq!(permissions.len(), 2);

    Ok(())
}

#[laravel::test]
async fn users_without_an_option_are_denied_by_the_server(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let plan = create!(AccessPlan {
        name: "Somente planos",
        description: None,
        is_admin: false,
    })
    .await?;
    create!(AccessPlanOption {
        access_plan_id: plan.id,
        module_key: "settings",
        option_key: "access_plans",
    })
    .await?;
    update!(user {
        access_plan_id: plan.id
    })
    .await?;

    app.get("/cadastros/usuarios").acting_as(&user).await.assert_forbidden();

    app.get("/configuracoes/planos-de-acesso")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Configuracoes/PlanosDeAcesso");

    Ok(())
}

#[laravel::test]
async fn users_cannot_grant_options_they_do_not_have(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let plan = create!(AccessPlan {
        name: "Gerencia de planos",
        description: None,
        is_admin: false,
    })
    .await?;
    create!(AccessPlanOption {
        access_plan_id: plan.id,
        module_key: "settings",
        option_key: "access_plans",
    })
    .await?;
    update!(user {
        access_plan_id: plan.id
    })
    .await?;

    app.post("/configuracoes/planos-de-acesso")
        .acting_as(&user)
        .from("/configuracoes/planos-de-acesso")
        .form([
            ("name", "Plano indevido"),
            ("description", ""),
            ("option_keys", "motel.apartments"),
        ])
        .await
        .assert_invalid(&["option_keys"]);

    assert!(
        AccessPlan::query()
            .filter(AccessPlan::name.eq("Plano indevido"))
            .first()
            .await?
            .is_none()
    );

    Ok(())
}

#[laravel::test]
async fn the_last_administrator_cannot_be_removed(app: Application) -> laravel::Result<()> {
    let mut actor = User::factory().create().await?;
    let admin = User::factory().create().await?;
    let plan = create!(AccessPlan {
        name: "Gerenciamento de usuários",
        description: None,
        is_admin: false,
    })
    .await?;
    create!(AccessPlanOption {
        access_plan_id: plan.id,
        module_key: "settings",
        option_key: "users",
    })
    .await?;
    update!(actor {
        access_plan_id: plan.id
    })
    .await?;

    app.delete(&format!("/cadastros/usuarios/{}", admin.id))
        .acting_as(&actor)
        .from("/cadastros/usuarios")
        .await
        .assert_invalid(&["user"]);

    assert!(User::find(admin.id).await?.is_some());

    Ok(())
}
