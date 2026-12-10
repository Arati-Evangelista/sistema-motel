use app::models::User;
use laravel::hash;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_open_users(app: Application) {
    app.get("/cadastros/usuarios").await.assert_redirect_to("/");
}

#[laravel::test]
async fn users_can_manage_accounts(app: Application) -> laravel::Result<()> {
    let actor = User::factory().create().await?;
    let access_plan_id = actor.access_plan_id.to_string();

    app.post("/cadastros/usuarios")
        .acting_as(&actor)
        .from("/cadastros/usuarios")
        .form([
            ("name", "Ana"),
            ("email", "ana"),
            ("access_plan_id", &access_plan_id),
            ("password", "curta"),
            ("password_confirmation", "curta"),
        ])
        .await
        .assert_invalid(&["email", "password"]);

    app.post("/cadastros/usuarios")
        .acting_as(&actor)
        .form([
            ("name", "Ana Operação"),
            ("email", "Ana@Motel.Local"),
            ("access_plan_id", &access_plan_id),
            ("password", "senha-segura"),
            ("password_confirmation", "senha-segura"),
        ])
        .await
        .assert_redirect_to("/cadastros/usuarios");

    let created = User::query()
        .filter(User::email.eq("ana@motel.local"))
        .first()
        .await?
        .expect("user");
    assert_eq!(created.name, "Ana Operação");
    assert_eq!(created.access_plan_id, actor.access_plan_id);
    assert!(hash::check("senha-segura", &created.password).await);

    app.get("/cadastros/usuarios?search=Ana")
        .acting_as(&actor)
        .await
        .assert_inertia()
        .component("Cadastros/Usuarios")
        .equals("users.0.name", "Ana Operação")
        .equals("users.0.email", "ana@motel.local")
        .equals("users.0.accessPlanName", "Administrador");

    app.put(&format!("/cadastros/usuarios/{}", created.id))
        .acting_as(&actor)
        .form([
            ("name", "Ana Recepção"),
            ("email", "ana@motel.local"),
            ("access_plan_id", &access_plan_id),
            ("password", "outra-senha"),
            ("password_confirmation", "outra-senha"),
        ])
        .await
        .assert_redirect_to("/cadastros/usuarios");

    let updated = User::find_or_fail(created.id).await?;
    assert_eq!(updated.name, "Ana Recepção");
    assert!(hash::check("outra-senha", &updated.password).await);

    app.delete(&format!("/cadastros/usuarios/{}", actor.id))
        .acting_as(&actor)
        .from("/cadastros/usuarios")
        .await
        .assert_invalid(&["user"]);

    app.delete(&format!("/cadastros/usuarios/{}", created.id))
        .acting_as(&actor)
        .await
        .assert_redirect_to("/cadastros/usuarios");

    assert!(User::find(created.id).await?.is_none());

    Ok(())
}
