use app::models::{AccessPlan, AccessPlanOption, SystemSetting, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_open_system_settings(app: Application) {
    app.get("/configuracoes/sistema").await.assert_redirect_to("/");
}

#[laravel::test]
async fn users_without_the_option_cannot_open_system_settings(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let plan = create!(AccessPlan {
        name: "Sem sistema",
        description: None,
        is_admin: false,
    })
    .await?;
    update!(user {
        access_plan_id: plan.id
    })
    .await?;

    app.get("/configuracoes/sistema")
        .acting_as(&user)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn administrators_can_view_and_update_system_settings(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.get("/configuracoes/sistema")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Configuracoes/Sistema")
        .equals("settings.nome", "Motel");

    app.put("/configuracoes/sistema")
        .acting_as(&admin)
        .from("/configuracoes/sistema")
        .form([
            ("nome", ""),
            ("cnpj", "123"),
            ("email", "contato"),
            ("cep", "123"),
            ("uf", "São Paulo"),
        ])
        .await
        .assert_invalid(&["nome", "cnpj", "email", "cep", "uf"]);

    app.put("/configuracoes/sistema")
        .acting_as(&admin)
        .form([
            ("nome", "Motel das Águas"),
            ("razao_social", "Motel das Águas Ltda"),
            ("cnpj", "12.345.678/0001-95"),
            ("telefone", "(11) 98888-0000"),
            ("email", "Contato@Motel.Local"),
            ("cep", "01310-100"),
            ("logradouro", "Avenida Paulista"),
            ("numero", "1000"),
            ("complemento", "Loja 1"),
            ("bairro", "Bela Vista"),
            ("cidade", "São Paulo"),
            ("uf", "sp"),
            ("observacao", "Documento sem valor fiscal."),
        ])
        .await
        .assert_redirect_to("/configuracoes/sistema");

    let settings = SystemSetting::current().await?;
    assert_eq!(settings.nome, "Motel das Águas");
    assert_eq!(settings.razao_social.as_deref(), Some("Motel das Águas Ltda"));
    assert_eq!(settings.cnpj.as_deref(), Some("12.345.678/0001-95"));
    assert_eq!(settings.email.as_deref(), Some("contato@motel.local"));
    assert_eq!(settings.cidade.as_deref(), Some("São Paulo"));
    assert_eq!(settings.uf.as_deref(), Some("SP"));
    assert_eq!(settings.observacao.as_deref(), Some("Documento sem valor fiscal."));

    app.put("/configuracoes/sistema")
        .acting_as(&admin)
        .form([("nome", "Motel das Águas")])
        .await
        .assert_redirect_to("/configuracoes/sistema");

    let cleared = SystemSetting::current().await?;
    assert!(cleared.cidade.is_none());
    assert!(cleared.observacao.is_none());

    Ok(())
}

#[laravel::test]
async fn users_with_the_option_can_open_system_settings(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let plan = create!(AccessPlan {
        name: "Configuração",
        description: None,
        is_admin: false,
    })
    .await?;
    create!(AccessPlanOption {
        access_plan_id: plan.id,
        module_key: "settings",
        option_key: "system",
    })
    .await?;
    update!(user {
        access_plan_id: plan.id
    })
    .await?;

    app.get("/configuracoes/sistema")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Configuracoes/Sistema");

    Ok(())
}
