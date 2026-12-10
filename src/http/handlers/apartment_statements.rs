use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::InvalidInput;

use crate::http::handlers::apartment_exits::active_stay;
use crate::models::{Apartment, ApartmentCharge, ApartmentStatus};
use crate::support::{local_time, statement};

#[laravel::input]
#[validate(authenticated)]
pub struct PrintStatement {
    #[validate(
        required.message("Informe a data e hora de saída do extrato."),
        date_format("%Y-%m-%dT%H:%M").message("Informe uma data e hora de saída válidas."),
    )]
    pub data_saida: String,
}

pub async fn store(apartment: Apartment, Valid(form): Valid<PrintStatement>) -> laravel::Result<Redirect> {
    if apartment.status != ApartmentStatus::Ocupado {
        return Err(InvalidInput::new()
            .with("extrato", "O extrato só pode ser impresso com o apartamento ocupado.")
            .into());
    }

    let mut stay = active_stay(apartment.id).await?;
    let data_saida = local_time::parse_input(&form.data_saida, "data_saida")?;
    if data_saida <= stay.data_entrada {
        return Err(InvalidInput::new()
            .with("data_saida", "A saída precisa ser depois da entrada.")
            .into());
    }

    let charges = ApartmentCharge::query()
        .filter(ApartmentCharge::apartment_stay_id.eq(stay.id))
        .order_by(ApartmentCharge::id)
        .get()
        .await?;
    let valor_hospedagem_impresso = statement::lodging_amount(&stay, &data_saida);
    let extrato_lancamentos = statement::charge_fingerprint(&charges);

    update!(stay {
        extrato_impresso_em: Some(laravel::now().timestamp()),
        data_saida_impressa: Some(data_saida),
        valor_hospedagem_impresso: Some(valor_hospedagem_impresso),
        extrato_lancamentos: Some(extrato_lancamentos),
    })
    .await?;

    Ok(Redirect::to("/apartamentos").with("status", "Extrato impresso. Registre a saída e o pagamento."))
}

pub fn payment_label(value: &str) -> Option<&'static str> {
    match value {
        "dinheiro" => Some("Dinheiro"),
        "pix" => Some("Pix"),
        "debito" | "cartao_debito" => Some("Cartão de débito"),
        "credito" | "cartao_credito" => Some("Cartão de crédito"),
        "transferencia" => Some("Transferência"),
        _ => None,
    }
}
