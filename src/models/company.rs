use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Company {
    pub id: u64,
    pub nome: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
