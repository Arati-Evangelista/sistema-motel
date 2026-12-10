use laravel::numeric::Decimal;

use crate::domain::{CompanyId, ConsumptionEffect, DomainError, ProductStock};

/// Valida o lançamento e devolve a baixa já calculada.
/// A gravação do consumo e a atualização de `estoque_atual` precisam ocorrer na mesma transação.
pub fn post_consumption(
    company_id: CompanyId,
    stay_company_id: CompanyId,
    product: &ProductStock,
    quantidade: Decimal,
) -> Result<ConsumptionEffect, DomainError> {
    company_id.same_as(stay_company_id)?;
    company_id.same_as(product.company_id)?;

    if !product.ativo {
        return Err(DomainError::InactiveProduct);
    }
    if quantidade <= Decimal::from(0) {
        return Err(DomainError::InvalidQuantity);
    }
    if product.estoque_atual < quantidade {
        return Err(DomainError::InsufficientStock);
    }

    let estoque_atual = (product.estoque_atual.clone() - quantidade.clone()).round(3);
    let valor_total = (product.preco.clone() * quantidade.clone()).round(2);

    Ok(ConsumptionEffect {
        company_id,
        quantidade,
        estoque_atual,
        valor_unitario: product.preco.clone(),
        valor_total,
    })
}

#[cfg(test)]
mod tests {
    use super::post_consumption;
    use crate::domain::{CompanyId, DomainError, ProductStock};

    fn money(value: &str) -> laravel::numeric::Decimal {
        value.parse().unwrap()
    }

    fn product(company_id: u64, estoque: &str, ativo: bool) -> ProductStock {
        ProductStock {
            company_id: CompanyId::new(company_id).unwrap(),
            estoque_atual: money(estoque),
            preco: money("12.50"),
            ativo,
        }
    }

    #[test]
    fn decrements_stock_and_prices_the_consumption_together() {
        let company = CompanyId::new(7).unwrap();
        let effect = post_consumption(company, company, &product(7, "5.000", true), money("1.500")).unwrap();

        assert_eq!(effect.estoque_atual, money("3.500"));
        assert_eq!(effect.valor_total, money("18.75"));
        assert_eq!(effect.company_id, company);
    }

    #[test]
    fn rejects_insufficient_stock_without_changing_the_calculation_result() {
        let company = CompanyId::new(7).unwrap();
        let error = post_consumption(company, company, &product(7, "1.000", true), money("1.001")).unwrap_err();

        assert_eq!(error, DomainError::InsufficientStock);
    }

    #[test]
    fn rejects_other_company_inactive_product_and_non_positive_quantity() {
        let company = CompanyId::new(7).unwrap();
        let other_stay = CompanyId::new(8).unwrap();

        assert_eq!(
            post_consumption(company, other_stay, &product(7, "5.000", true), money("1")).unwrap_err(),
            DomainError::CrossCompany
        );
        assert_eq!(
            post_consumption(company, company, &product(9, "5.000", true), money("1")).unwrap_err(),
            DomainError::CrossCompany
        );
        assert_eq!(
            post_consumption(company, company, &product(7, "5.000", false), money("1")).unwrap_err(),
            DomainError::InactiveProduct
        );
        assert_eq!(
            post_consumption(company, company, &product(7, "5.000", true), money("0")).unwrap_err(),
            DomainError::InvalidQuantity
        );
    }
}
