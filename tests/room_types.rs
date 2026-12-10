use app::models::{RoomType, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_open_room_types(app: Application) {
    app.get("/cadastros/tipos-de-quartos").await.assert_redirect_to("/");
}

#[laravel::test]
async fn users_can_manage_room_types(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/cadastros/tipos-de-quartos")
        .acting_as(&user)
        .from("/cadastros/tipos-de-quartos")
        .form([("nome", ""), ("capacidade", "0")])
        .await
        .assert_invalid(&["nome", "capacidade"]);

    app.post("/cadastros/tipos-de-quartos")
        .acting_as(&user)
        .form([
            ("nome", "Suíte casal"),
            ("descricao", "Cama king e hidromassagem"),
            ("capacidade", "2"),
        ])
        .await
        .assert_redirect_to("/cadastros/tipos-de-quartos");

    app.get("/cadastros/tipos-de-quartos?search=casal")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Cadastros/TiposDeQuartos")
        .equals("roomTypes.0.name", "Suíte casal")
        .equals("roomTypes.0.capacity", 2);

    let room_type = RoomType::query().first().await?.expect("room type");

    app.put(&format!("/cadastros/tipos-de-quartos/{}", room_type.id))
        .acting_as(&user)
        .form([
            ("nome", "Suíte master"),
            ("descricao", "Dois ambientes"),
            ("capacidade", "4"),
        ])
        .await
        .assert_redirect_to("/cadastros/tipos-de-quartos");

    app.delete(&format!("/cadastros/tipos-de-quartos/{}", room_type.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/cadastros/tipos-de-quartos");

    assert!(RoomType::find(room_type.id).await?.is_none());

    Ok(())
}
