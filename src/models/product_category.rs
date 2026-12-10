use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct ProductCategory {
    pub id: u64,
    pub nome: String,
    #[default]
    pub ativo: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(ProductCategory)]
pub struct ProductCategoryFactory;

impl ProductCategoryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ProductCategory> {
        create!(ProductCategory {
            nome: fake.unique().word(),
            ativo: true,
        })
    }
}
