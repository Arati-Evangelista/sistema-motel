use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct SystemSetting {
    pub id: u64,
    pub nome: String,
    pub razao_social: Option<String>,
    pub cnpj: Option<String>,
    pub telefone: Option<String>,
    pub email: Option<String>,
    pub cep: Option<String>,
    pub logradouro: Option<String>,
    pub numero: Option<String>,
    pub complemento: Option<String>,
    pub bairro: Option<String>,
    pub cidade: Option<String>,
    pub uf: Option<String>,
    pub observacao: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl SystemSetting {
    pub async fn current() -> laravel::Result<Self> {
        if let Some(settings) = Self::query().order_by(Self::id).first().await? {
            return Ok(settings);
        }

        create!(Self { nome: "Motel" }).await
    }
}

#[factory(SystemSetting)]
pub struct SystemSettingFactory;

impl SystemSettingFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<SystemSetting> {
        create!(SystemSetting { nome: fake.company() })
    }
}
