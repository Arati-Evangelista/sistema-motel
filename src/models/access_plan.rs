use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::User;
use crate::support::access_control;

#[model]
pub struct AccessPlan {
    pub id: u64,
    pub name: String,
    pub description: Option<String>,
    #[default]
    pub is_admin: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub options: HasMany<AccessPlanOption>,
}

#[model]
pub struct AccessPlanOption {
    pub id: u64,
    pub access_plan_id: u64,
    pub module_key: String,
    pub option_key: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub access_plan: BelongsTo<AccessPlan>,
}

pub struct AccessPolicy;

#[policy]
impl AccessPolicy {
    pub async fn access(user: &User, module_key: &str, option_key: &str) -> laravel::Result<Access> {
        if access_control::can_access(user, module_key, option_key).await? {
            Ok(Access::allow())
        } else {
            Ok(Access::deny("Você não tem permissão para acessar esta opção."))
        }
    }
}

#[factory(AccessPlan)]
pub struct AccessPlanFactory;

impl AccessPlanFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<AccessPlan> {
        create!(AccessPlan {
            name: fake.unique().word(),
            description: Some(fake.sentence()),
            is_admin: false,
        })
    }
}
