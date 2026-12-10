use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::{Timestamp, civil::Date};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CashflowTransactionKind {
    Entrada,
    Saida,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CashflowOrigin {
    Estadia,
    ContaPagar,
    ContaReceber,
    Sangria,
    Suprimento,
    ReceitaAvulsa,
    DespesaAvulsa,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PaymentMethod {
    Pix,
    Credito,
    Debito,
    Dinheiro,
    Transferencia,
}

#[model(table = "financial_transactions")]
pub struct CashflowTransaction {
    pub id: u64,
    pub company_id: u64,
    #[default]
    pub cash_register_id: Option<u64>,
    #[default]
    pub financial_category_id: Option<u64>,
    #[default]
    pub financial_installment_id: Option<u64>,
    #[default]
    pub stay_id: Option<u64>,
    pub user_id: u64,
    pub tipo: CashflowTransactionKind,
    pub origem: CashflowOrigin,
    pub descricao: String,
    pub forma_pagamento: PaymentMethod,
    pub valor: Decimal,
    pub data_competencia: Date,
    #[default]
    pub pago_em: Option<Timestamp>,
    #[default]
    pub observacoes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
