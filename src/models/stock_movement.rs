use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::Product;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum StockMovementKind {
    Entrada,
    Saida,
    Ajuste,
    Consumo,
}

#[model]
pub struct StockMovement {
    pub id: u64,
    pub product_id: u64,
    pub supplier_id: Option<u64>,
    pub tipo: StockMovementKind,
    pub quantidade: Decimal,
    pub saldo_anterior: Decimal,
    pub saldo_posterior: Decimal,
    pub valor_unitario: Option<Decimal>,
    pub observacao: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub product: BelongsTo<Product>,
}

#[factory(StockMovement)]
pub struct StockMovementFactory;

impl StockMovementFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<StockMovement> {
        create!(StockMovement {
            product: Product::factory(),
            tipo: StockMovementKind::Entrada,
            quantidade: fake.decimal(1..=20, 3),
            saldo_anterior: Decimal::from(0),
            saldo_posterior: fake.decimal(1..=20, 3),
            valor_unitario: None,
            observacao: None,
        })
    }
}
