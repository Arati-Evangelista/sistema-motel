use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct Supplier {
    pub id: u64,
    pub nome: String,
    pub cpf_cnpj: Option<String>,
    pub telefone: Option<String>,
    pub email: Option<String>,
    pub observacoes: Option<String>,
    #[default]
    pub ativo: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Supplier)]
pub struct SupplierFactory;

impl SupplierFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Supplier> {
        create!(Supplier {
            nome: fake.unique().company(),
            cpf_cnpj: None,
            telefone: Some(fake.phone_number()),
            email: Some(fake.email()),
            observacoes: None,
            ativo: true,
        })
    }
}
