use app::models::{Apartment, ApartmentStatus};
use laravel::model::update;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_open_governance(app: Application) {
    app.get("/governanca").await.assert_redirect_to("/");
}

#[laravel::test]
async fn operators_release_apartments_in_cleaning_or_maintenance(app: Application) -> laravel::Result<()> {
    let user = app::models::User::factory().create().await?;
    let mut cleaning = Apartment::factory().create().await?;
    update!(cleaning {
        numero: "201".to_owned(),
        status: ApartmentStatus::Limpeza,
    })
    .await?;
    let mut maintenance = Apartment::factory().create().await?;
    update!(maintenance {
        numero: "202".to_owned(),
        status: ApartmentStatus::Manutencao,
    })
    .await?;
    let mut available = Apartment::factory().create().await?;
    update!(available {
        numero: "203".to_owned(),
        status: ApartmentStatus::Disponivel,
    })
    .await?;

    app.get("/governanca")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Operacao/Governanca")
        .equals("apartments.0.number", "201")
        .equals("apartments.0.status", "Limpeza")
        .equals("apartments.1.number", "202")
        .equals("apartments.1.status", "Manutenção")
        .missing("apartments.2");

    app.post(&format!("/governanca/{}/liberacoes", cleaning.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/governanca");

    let released = Apartment::find_or_fail(cleaning.id).await?;
    assert_eq!(released.status, ApartmentStatus::Disponivel);

    app.post(&format!("/governanca/{}/liberacoes", maintenance.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/governanca");

    let released = Apartment::find_or_fail(maintenance.id).await?;
    assert_eq!(released.status, ApartmentStatus::Disponivel);

    app.post(&format!("/governanca/{}/liberacoes", available.id))
        .acting_as(&user)
        .from("/governanca")
        .await
        .assert_invalid(&["liberacao"]);

    let unchanged = Apartment::find_or_fail(available.id).await?;
    assert_eq!(unchanged.status, ApartmentStatus::Disponivel);

    Ok(())
}

#[laravel::test]
async fn governance_report_tracks_cleaning_and_maintenance_durations(app: Application) -> laravel::Result<()> {
    let user = app::models::User::factory().create().await?;
    let mut room_a = Apartment::factory().create().await?;
    update!(room_a {
        numero: "301".to_owned(),
        status: ApartmentStatus::Limpeza,
    })
    .await?;
    let mut room_b = Apartment::factory().create().await?;
    update!(room_b {
        numero: "302".to_owned(),
        status: ApartmentStatus::Manutencao,
    })
    .await?;

    app::actions::governance::open_log(room_a.id, app::models::GovernanceLogKind::Limpeza, Some(user.id), None).await?;
    app::actions::governance::open_log(
        room_b.id,
        app::models::GovernanceLogKind::Manutencao,
        Some(user.id),
        Some("Troca de chuveiro".to_owned()),
    )
    .await?;

    app.travel(25.minutes());

    app.post(format!("/governanca/{}/liberacoes", room_a.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/governanca");

    let log_a = app::models::GovernanceLog::query()
        .filter(app::models::GovernanceLog::apartment_id.eq(room_a.id))
        .first()
        .await?
        .expect("log de limpeza");
    assert_eq!(log_a.duracao_minutos, Some(25));

    let today = laravel::time::today().to_string();
    app.get("/governanca/relatorio?tipo=limpeza")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Operacao/RelatorioGovernanca")
        .equals("filters.inicio", today.as_str())
        .equals("filters.fim", today.as_str())
        .equals("filters.tipo", "limpeza")
        .equals("summary.cleaningReleased", 1)
        .equals("summary.cleaningMinutes", 25)
        .equals("summary.maintenanceTotal", 0)
        .has("rows")
        .has("dailySummary");

    // Liberar manutenção apaga observação no apartamento e preserva na governança
    app.post(format!("/governanca/{}/liberacoes", room_b.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/governanca");
    let released_b = Apartment::find_or_fail(room_b.id).await?;
    assert!(released_b.observacao.is_none());

    app.get("/governanca/relatorio?tipo=manutencao")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Operacao/RelatorioGovernanca")
        .equals("filters.tipo", "manutencao")
        .equals("summary.maintenanceReleased", 1)
        .equals("rows.0.notes", "Troca de chuveiro");

    Ok(())
}
