use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::{Timestamp, civil::Date};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum FinancialTitleKind {
    Pagar,
    Receber,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum FinancialInstallmentStatus {
    Pendente,
    Parcial,
    Pago,
    Cancelado,
}

#[model(table = "financial_titles")]
pub struct FinancialTitle {
    pub id: u64,
    pub company_id: u64,
    pub financial_category_id: u64,
    #[default]
    pub supplier_id: Option<u64>,
    #[default]
    pub stock_movement_id: Option<u64>,
    pub user_id: u64,
    pub tipo: FinancialTitleKind,
    pub contraparte: String,
    pub descricao: String,
    #[default]
    pub numero_documento: Option<String>,
    pub valor_total: Decimal,
    #[default]
    pub quantidade_parcelas: i32,
    #[default]
    pub observacoes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "financial_installments")]
pub struct FinancialInstallment {
    pub id: u64,
    pub company_id: u64,
    pub financial_title_id: u64,
    pub numero_parcela: i32,
    pub total_parcelas: i32,
    pub valor_original: Decimal,
    #[default]
    pub valor_pago: Decimal,
    pub data_vencimento: Date,
    #[default]
    pub status: FinancialInstallmentStatus,
    #[default]
    pub quitado_em: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
