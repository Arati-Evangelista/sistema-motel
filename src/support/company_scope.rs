use crate::domain::{CompanyId, DomainError};

/// Consulta parametrizada. O identificador da empresa nunca entra no texto SQL.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompanyQuery {
    pub sql: &'static str,
    pub company_id: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompanyScope {
    company_id: CompanyId,
}

impl CompanyScope {
    pub fn new(company_id: u64) -> Result<Self, DomainError> {
        Ok(Self {
            company_id: CompanyId::new(company_id)?,
        })
    }

    pub fn company_id(self) -> CompanyId {
        self.company_id
    }

    pub fn require_same(self, record_company_id: CompanyId) -> Result<(), DomainError> {
        self.company_id.same_as(record_company_id)
    }

    pub fn products(self) -> CompanyQuery {
        self.query("select id, nome, estoque_atual, preco, ativo from products where company_id = $1 order by nome, id")
    }

    fn query(self, sql: &'static str) -> CompanyQuery {
        CompanyQuery {
            sql,
            company_id: self.company_id.get(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::CompanyScope;

    #[test]
    fn rejects_missing_company() {
        assert!(CompanyScope::new(0).is_err());
    }

    #[test]
    fn keeps_company_id_out_of_the_sql_text() {
        let scope = CompanyScope::new(42).unwrap();
        let products = scope.products();

        assert!(products.sql.contains("company_id = $1"));
        assert!(!products.sql.contains("42"));
        assert_eq!(products.company_id, 42);
        assert!(scope.require_same(scope.company_id()).is_ok());
    }
}
