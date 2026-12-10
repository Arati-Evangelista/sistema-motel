mod company;
mod error;
mod financial;
mod inventory;

pub use company::CompanyId;
pub use error::DomainError;
pub use financial::{
    CashRegisterTotals, InstallmentPlanItem, SettlementResult, apply_cashflow_movement, apply_installment_settlement,
    reverse_cashflow_movement, split_installments,
};
pub use inventory::{ConsumptionEffect, ProductStock};
