use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::ProductCategory;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum LegacyProductCategory {
    Bebidas,
    Snacks,
    Conveniencia,
}

#[model]
pub struct Product {
    pub id: u64,
    pub nome: String,
    pub categoria: LegacyProductCategory,
    pub product_category_id: Option<u64>,
    pub preco: Decimal,
    #[default]
    pub estoque_atual: Decimal,
    #[default]
    pub estoque_minimo: Decimal,
    pub supplier_id: Option<u64>,
    #[default]
    pub ativo: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub product_category: BelongsTo<Option<ProductCategory>>,
}

#[factory(Product)]
pub struct ProductFactory;

impl ProductFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Product> {
        create!(Product {
            nome: fake.unique().word(),
            categoria: LegacyProductCategory::Bebidas,
            product_category_id: None,
            preco: fake.decimal(1..=50, 2),
            estoque_atual: fake.decimal(0..=30, 3),
            estoque_minimo: fake.decimal(0..=5, 3),
            supplier_id: None,
            ativo: true,
        })
    }
}
