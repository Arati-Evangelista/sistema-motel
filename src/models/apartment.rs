use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{ApartmentStay, RoomType};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ApartmentStatus {
    Disponivel,
    Ocupado,
    Limpeza,
    Manutencao,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ApartmentSituation {
    Ativo,
    Inativo,
}

#[model]
pub struct Apartment {
    pub id: u64,
    pub numero: String,
    pub room_type_id: u64,
    pub valor_diaria: Decimal,
    pub minutos: i32,
    #[default]
    pub status: ApartmentStatus,
    #[default]
    pub situacao: ApartmentSituation,
    #[default]
    pub observacao: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub room_type: BelongsTo<RoomType>,
    #[has_many]
    pub stays: HasMany<ApartmentStay>,
}

#[factory(Apartment)]
pub struct ApartmentFactory;

impl ApartmentFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Apartment> {
        create!(Apartment {
            numero: fake.unique().number(100..=999).to_string(),
            room_type: RoomType::factory(),
            valor_diaria: fake.decimal(80..=400, 2),
            minutos: fake.number(30..=1440),
            status: ApartmentStatus::Disponivel,
            situacao: ApartmentSituation::Ativo,
        })
    }
}
