use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Apartment, ApartmentStay};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ApartmentMovementKind {
    Diaria,
    Consumo,
}

#[model]
pub struct ApartmentMovement {
    pub id: u64,
    pub apartment_id: u64,
    pub apartment_stay_id: u64,
    pub tipo: ApartmentMovementKind,
    pub valor: Decimal,
    pub data_movimento: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub apartment: BelongsTo<Apartment>,
    #[belongs_to]
    pub apartment_stay: BelongsTo<ApartmentStay>,
}

#[factory(ApartmentMovement)]
pub struct ApartmentMovementFactory;

impl ApartmentMovementFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ApartmentMovement> {
        create!(ApartmentMovement {
            apartment: Apartment::factory(),
            apartment_stay: ApartmentStay::factory(),
            tipo: ApartmentMovementKind::Diaria,
            valor: fake.decimal(10..=200, 2),
            data_movimento: laravel::now().timestamp(),
        })
    }
}
