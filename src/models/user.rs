use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::AccessPlan;

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    #[default]
    pub company_id: Option<u64>,
    #[default]
    pub access_plan_id: u64,
    pub name: String,
    pub email: String,
    #[default]
    pub appearance_theme: String,
    #[default]
    pub reduce_motion: bool,
    #[default]
    pub color_plan: String,
    #[default]
    pub color_palette: Option<String>,
    #[default]
    pub daily_alert_minutes: i32,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub access_plan: BelongsTo<AccessPlan>,
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}
