use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum FinancialCategoryKind {
    Receita,
    Despesa,
}

#[model]
pub struct FinancialCategory {
    pub id: u64,
    pub company_id: u64,
    pub nome: String,
    pub tipo: FinancialCategoryKind,
    #[default]
    pub ativo: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
