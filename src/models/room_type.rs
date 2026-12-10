use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct RoomType {
    pub id: u64,
    pub nome: String,
    pub descricao: Option<String>,
    #[default]
    pub capacidade: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(RoomType)]
pub struct RoomTypeFactory;

impl RoomTypeFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<RoomType> {
        create!(RoomType {
            nome: fake.unique().word(),
            descricao: Some(fake.sentence()),
            capacidade: fake.number(1..=6),
        })
    }
}
