use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum GovernanceLogKind {
    Limpeza,
    Manutencao,
}

#[model(table = "governance_logs")]
pub struct GovernanceLog {
    pub id: u64,
    pub apartment_id: u64,
    pub tipo: GovernanceLogKind,
    pub iniciado_em: Timestamp,
    #[default]
    pub liberado_em: Option<Timestamp>,
    #[default]
    pub duracao_minutos: Option<i32>,
    #[default]
    pub iniciado_por: Option<u64>,
    #[default]
    pub liberado_por: Option<u64>,
    #[default]
    pub observacao: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
