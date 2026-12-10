use app::models::{Apartment, RoomType, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_open_apartments(app: Application) {
    app.get("/cadastros/apartamentos").await.assert_redirect_to("/");
}

#[laravel::test]
async fn users_can_manage_apartments(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let room_type = RoomType::factory().create().await?;
    let room_type_id = room_type.id.to_string();

    app.post("/cadastros/apartamentos")
        .acting_as(&user)
        .from("/cadastros/apartamentos")
        .form([
            ("numero", ""),
            ("room_type_id", room_type_id.as_str()),
            ("valor_diaria", "-1"),
            ("minutos", "0"),
            ("status", "disponivel"),
            ("situacao", "ativo"),
        ])
        .await
        .assert_invalid(&["numero", "valor_diaria", "minutos"]);

    app.post("/cadastros/apartamentos")
        .acting_as(&user)
        .form([
            ("numero", "12"),
            ("room_type_id", room_type_id.as_str()),
            ("valor_diaria", "180.00"),
            ("minutos", "1440"),
            ("status", "disponivel"),
            ("situacao", "ativo"),
        ])
        .await
        .assert_redirect_to("/cadastros/apartamentos");

    app.get("/cadastros/apartamentos?search=12")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Cadastros/Apartamentos")
        .equals("apartments.0.number", "12")
        .equals("apartments.0.minutes", 1440)
        .equals("apartments.0.status", "disponivel")
        .equals("apartments.0.situation", "ativo");

    let apartment = Apartment::query().first().await?.expect("apartment");

    app.put(&format!("/cadastros/apartamentos/{}", apartment.id))
        .acting_as(&user)
        .form([
            ("numero", "12-A"),
            ("room_type_id", room_type_id.as_str()),
            ("valor_diaria", "220.50"),
            ("minutos", "720"),
            ("status", "limpeza"),
            ("situacao", "inativo"),
        ])
        .await
        .assert_redirect_to("/cadastros/apartamentos");

    app.delete(&format!("/cadastros/apartamentos/{}", apartment.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/cadastros/apartamentos");

    assert!(Apartment::find(apartment.id).await?.is_none());

    Ok(())
}
