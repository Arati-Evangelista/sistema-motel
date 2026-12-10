use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::InvalidInput;

use crate::actions::governance as governance_actions;
use crate::models::{Apartment, ApartmentStatus, ApartmentStay, ApartmentStayStatus, User};

pub async fn store(Authenticated(user): Authenticated<User>, mut apartment: Apartment) -> laravel::Result<Redirect> {
    if !matches!(apartment.status, ApartmentStatus::Limpeza | ApartmentStatus::Manutencao) {
        return Err(InvalidInput::new()
            .with(
                "liberacao",
                "Só é possível liberar apartamentos em limpeza ou manutenção.",
            )
            .into());
    }

    let has_active_stay = ApartmentStay::query()
        .filter(ApartmentStay::apartment_id.eq(apartment.id))
        .filter(ApartmentStay::status.eq(ApartmentStayStatus::Ativa))
        .exists()
        .await?;
    if has_active_stay {
        return Err(InvalidInput::new()
            .with("liberacao", "Encerre a hospedagem antes de liberar o apartamento.")
            .into());
    }

    let apartment_id = apartment.id;
    update!(apartment {
        status: ApartmentStatus::Disponivel,
        observacao: None::<String>,
    })
    .await?;
    governance_actions::close_open_log(apartment_id, Some(user.id)).await?;

    Ok(Redirect::to("/governanca").with("status", "Apartamento liberado e disponível."))
}
