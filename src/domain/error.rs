use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum DomainError {
    #[error("empresa obrigatória")]
    MissingCompany,
    #[error("registro de outra empresa")]
    CrossCompany,
    #[error("quantidade inválida")]
    InvalidQuantity,
    #[error("produto inativo")]
    InactiveProduct,
    #[error("estoque insuficiente")]
    InsufficientStock,
}
