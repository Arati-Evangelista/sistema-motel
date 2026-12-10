use crate::domain::DomainError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CompanyId(u64);

impl CompanyId {
    pub fn new(id: u64) -> Result<Self, DomainError> {
        if id == 0 {
            return Err(DomainError::MissingCompany);
        }

        Ok(Self(id))
    }

    pub fn get(self) -> u64 {
        self.0
    }

    pub fn same_as(self, other: Self) -> Result<(), DomainError> {
        if self == other {
            Ok(())
        } else {
            Err(DomainError::CrossCompany)
        }
    }
}
