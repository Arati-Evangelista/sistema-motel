use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::InvalidInput;

use crate::models::{Apartment, ApartmentSituation, ApartmentStatus, ApartmentStay, ApartmentStayStatus};
use crate::support::local_time;

#[laravel::input]
#[validate(authenticated)]
pub struct StoreEntry {
    #[validate(max_length(120).message("O nome deve ter no máximo 120 caracteres."))]
    pub nome: Option<String>,
    #[validate(
        max_length(30).message("O documento deve ter no máximo 30 caracteres."),
        regex(r"\A(?:\d{11}|\d{3}\.\d{3}\.\d{3}-\d{2})\z").message("Informe um CPF válido."),
    )]
    pub documento: Option<String>,
    #[validate(
        max_length(30).message("O telefone deve ter no máximo 30 caracteres."),
        regex(r"\A(?:\(\d{2}\) \d{4,5}-\d{4}|\d{10,11})\z").message("Informe um telefone válido."),
    )]
    pub telefone: Option<String>,
    #[validate(
        max_length(12).message("A placa deve ter no máximo 12 caracteres."),
        regex(r"\A[A-Z]{3}[0-9][A-Z0-9][0-9]{2}\z").message("Informe uma placa válida."),
    )]
    pub placa: Option<String>,
    #[validate(
        required.message("Informe a data e hora de entrada."),
        date_format("%Y-%m-%dT%H:%M").message("Informe uma data e hora de entrada válidas."),
    )]
    pub data_entrada: String,
    #[validate(
        required.message("Informe a quantidade de pessoas."),
        min_value(1).message("Informe ao menos 1 pessoa."),
        max_value(20).message("O registro aceita no máximo 20 pessoas."),
    )]
    pub pessoas: i32,
    #[validate(max_length(500).message("As observações devem ter no máximo 500 caracteres."))]
    pub observacoes: Option<String>,
}

pub async fn store(mut apartment: Apartment, Valid(form): Valid<StoreEntry>) -> laravel::Result<Redirect> {
    if apartment.situacao != ApartmentSituation::Ativo || apartment.status != ApartmentStatus::Disponivel {
        return Err(InvalidInput::new()
            .with("entrada", "A entrada só é permitida em apartamento ativo e disponível.")
            .into());
    }

    let active = ApartmentStay::query()
        .filter(ApartmentStay::apartment_id.eq(apartment.id))
        .filter(ApartmentStay::status.eq(ApartmentStayStatus::Ativa))
        .count()
        .await?;
    if active > 0 {
        return Err(InvalidInput::new()
            .with("entrada", "Este apartamento já tem uma entrada em aberto.")
            .into());
    }

    create!(ApartmentStay {
        apartment_id: apartment.id,
        data_entrada: local_time::parse_input(&form.data_entrada, "data_entrada")?,
        valor_diaria: apartment.valor_diaria.clone(),
        minutos: apartment.minutos,
        valor_total: apartment.valor_diaria.clone(),
        status: ApartmentStayStatus::Ativa,
        nome: form.nome.unwrap_or_default(),
        documento: form.documento.unwrap_or_default(),
        telefone: form.telefone.unwrap_or_default(),
        placa: form.placa,
        pessoas: form.pessoas,
        observacoes: form.observacoes,
    })
    .await?;
    update!(apartment {
        status: ApartmentStatus::Ocupado
    })
    .await?;

    Ok(Redirect::to("/apartamentos").with("status", "Entrada registrada."))
}
