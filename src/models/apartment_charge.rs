use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::{ApartmentStay, Product};

#[model]
pub struct ApartmentCharge {
    pub id: u64,
    pub apartment_stay_id: u64,
    pub product_id: u64,
    pub quantidade: Decimal,
    pub valor_unitario: Decimal,
    pub valor_total: Decimal,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub apartment_stay: BelongsTo<ApartmentStay>,
    #[belongs_to]
    pub product: BelongsTo<Product>,
}

#[factory(ApartmentCharge)]
pub struct ApartmentChargeFactory;

impl ApartmentChargeFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ApartmentCharge> {
        let unit = fake.decimal(5..=30, 2);
        create!(ApartmentCharge {
            apartment_stay: ApartmentStay::factory(),
            product: Product::factory(),
            quantidade: Decimal::from(1),
            valor_unitario: unit.clone(),
            valor_total: unit,
        })
    }
}
