use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CashRegisterStatus {
    Aberto,
    Fechado,
}

#[model]
pub struct CashRegister {
    pub id: u64,
    pub company_id: u64,
    pub opened_by: u64,
    #[default]
    pub closed_by: Option<u64>,
    #[default]
    pub status: CashRegisterStatus,
    pub aberto_em: Timestamp,
    #[default]
    pub fechado_em: Option<Timestamp>,
    pub saldo_inicial: Decimal,
    #[default]
    pub total_entradas_sistema: Decimal,
    #[default]
    pub total_saidas_sistema: Decimal,
    pub saldo_esperado_dinheiro: Decimal,
    #[default]
    pub saldo_informado_dinheiro: Option<Decimal>,
    #[default]
    pub diferenca_caixa: Option<Decimal>,
    #[default]
    pub observacoes_fechamento: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
