use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::InvalidInput;

use crate::actions::governance as governance_actions;
use crate::models::{Apartment, ApartmentStatus, User};

pub async fn store(Authenticated(user): Authenticated<User>, mut apartment: Apartment) -> laravel::Result<Redirect> {
    if apartment.status != ApartmentStatus::Limpeza {
        return Err(InvalidInput::new()
            .with(
                "limpeza",
                "A limpeza só pode ser concluída quando o apartamento está em limpeza.",
            )
            .into());
    }

    let apartment_id = apartment.id;
    update!(apartment {
        status: ApartmentStatus::Disponivel
    })
    .await?;
    governance_actions::close_open_log(apartment_id, Some(user.id)).await?;

    Ok(Redirect::to("/apartamentos").with("status", "Limpeza concluída. Apartamento disponível."))
}
