use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Apartment, ApartmentCharge};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ApartmentStayStatus {
    Ativa,
    Finalizada,
}

#[model]
pub struct ApartmentStay {
    pub id: u64,
    pub apartment_id: u64,
    pub data_entrada: Timestamp,
    #[default]
    pub data_saida: Option<Timestamp>,
    #[default]
    pub status: ApartmentStayStatus,
    pub valor_diaria: Decimal,
    pub minutos: i32,
    #[default]
    pub valor_lancamentos: Decimal,
    #[default]
    pub valor_hospedagem: Decimal,
    #[default]
    pub valor_total: Decimal,
    pub nome: String,
    pub documento: String,
    pub telefone: String,
    #[default]
    pub placa: Option<String>,
    #[default]
    pub pessoas: i32,
    #[default]
    pub observacoes: Option<String>,
    #[default]
    pub forma_pagamento: Option<String>,
    #[default]
    pub extrato_impresso_em: Option<Timestamp>,
    #[default]
    pub data_saida_impressa: Option<Timestamp>,
    #[default]
    pub valor_hospedagem_impresso: Option<Decimal>,
    #[default]
    pub extrato_lancamentos: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub apartment: BelongsTo<Apartment>,
    #[has_many]
    pub charges: HasMany<ApartmentCharge>,
}

#[factory(ApartmentStay)]
pub struct ApartmentStayFactory;

impl ApartmentStayFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ApartmentStay> {
        let diaria = fake.decimal(80..=300, 2);
        create!(ApartmentStay {
            apartment: Apartment::factory(),
            data_entrada: laravel::now(),
            valor_diaria: diaria.clone(),
            minutos: 1440,
            valor_total: diaria,
            status: ApartmentStayStatus::Ativa,
            nome: fake.name(),
            documento: fake.unique().alphanumeric(11),
            telefone: fake.phone_number(),
            pessoas: 2,
        })
    }
}
