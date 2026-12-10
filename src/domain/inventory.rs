use laravel::numeric::Decimal;

use crate::domain::CompanyId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProductStock {
    pub company_id: CompanyId,
    pub estoque_atual: Decimal,
    pub preco: Decimal,
    pub ativo: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConsumptionEffect {
    pub company_id: CompanyId,
    pub quantidade: Decimal,
    pub estoque_atual: Decimal,
    pub valor_unitario: Decimal,
    pub valor_total: Decimal,
}
