use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::models::{CashflowTransactionKind, FinancialInstallmentStatus, PaymentMethod};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CashRegisterTotals {
    pub entradas: Decimal,
    pub saidas: Decimal,
    pub dinheiro_esperado: Decimal,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstallmentPlanItem {
    pub number: i32,
    pub amount: Decimal,
    pub due_date: Date,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettlementResult {
    pub new_paid_amount: Decimal,
    pub status: FinancialInstallmentStatus,
}

pub fn apply_cashflow_movement(
    totals: &CashRegisterTotals,
    kind: CashflowTransactionKind,
    payment_method: PaymentMethod,
    amount: Decimal,
) -> CashRegisterTotals {
    let mut updated = totals.clone();
    match kind {
        CashflowTransactionKind::Entrada => {
            updated.entradas = (updated.entradas + amount.clone()).round(2);
            if payment_method == PaymentMethod::Dinheiro {
                updated.dinheiro_esperado = (updated.dinheiro_esperado + amount).round(2);
            }
        }
        CashflowTransactionKind::Saida => {
            updated.saidas = (updated.saidas + amount.clone()).round(2);
            if payment_method == PaymentMethod::Dinheiro {
                updated.dinheiro_esperado = (updated.dinheiro_esperado - amount).round(2);
            }
        }
    }

    updated
}

pub fn reverse_cashflow_movement(
    totals: &CashRegisterTotals,
    kind: CashflowTransactionKind,
    payment_method: PaymentMethod,
    amount: Decimal,
) -> CashRegisterTotals {
    let mut updated = totals.clone();
    match kind {
        CashflowTransactionKind::Entrada => {
            updated.entradas = (updated.entradas - amount.clone()).round(2);
            if payment_method == PaymentMethod::Dinheiro {
                updated.dinheiro_esperado = (updated.dinheiro_esperado - amount).round(2);
            }
        }
        CashflowTransactionKind::Saida => {
            updated.saidas = (updated.saidas - amount.clone()).round(2);
            if payment_method == PaymentMethod::Dinheiro {
                updated.dinheiro_esperado = (updated.dinheiro_esperado + amount).round(2);
            }
        }
    }

    updated
}

pub fn split_installments(total: Decimal, count: i32, first_due_date: Date) -> Vec<InstallmentPlanItem> {
    let count = count.max(1);
    let total = total.round(2);
    let base = (total.clone() / Decimal::from(count)).round(2);
    let mut accumulated = Decimal::from(0);
    let mut items = Vec::with_capacity(count as usize);

    for index in 0..count {
        let number = index + 1;
        let amount = if number == count {
            (total.clone() - accumulated.clone()).round(2)
        } else {
            accumulated = (accumulated + base.clone()).round(2);
            base.clone()
        };
        let due_date = first_due_date.plus(index.months());
        items.push(InstallmentPlanItem {
            number,
            amount,
            due_date,
        });
    }

    items
}

pub fn apply_installment_settlement(
    original: Decimal,
    already_paid: Decimal,
    payment: Decimal,
) -> Result<SettlementResult, &'static str> {
    let payment = payment.round(2);
    if payment <= Decimal::from(0) {
        return Err("O valor da baixa deve ser maior que zero.");
    }
    let remaining = (original.clone() - already_paid.clone()).round(2);
    if remaining <= Decimal::from(0) {
        return Err("Esta parcela já está quitada.");
    }
    if payment > remaining {
        return Err("O valor da baixa não pode ultrapassar o saldo em aberto da parcela.");
    }

    let new_paid_amount = (already_paid + payment).round(2);
    let status = if new_paid_amount >= original.round(2) {
        FinancialInstallmentStatus::Pago
    } else {
        FinancialInstallmentStatus::Parcial
    };

    Ok(SettlementResult {
        new_paid_amount,
        status,
    })
}

#[cfg(test)]
mod tests {
    use super::{CashRegisterTotals, apply_cashflow_movement, apply_installment_settlement, split_installments};
    use crate::models::{CashflowTransactionKind, FinancialInstallmentStatus, PaymentMethod};
    use laravel::numeric::Decimal;
    use laravel::time::civil::Date;

    fn totals() -> CashRegisterTotals {
        CashRegisterTotals {
            entradas: Decimal::from(20),
            saidas: Decimal::from(5),
            dinheiro_esperado: Decimal::from(15),
        }
    }

    #[test]
    fn only_cash_movements_change_expected_drawer_balance() {
        let updated = apply_cashflow_movement(
            &totals(),
            CashflowTransactionKind::Entrada,
            PaymentMethod::Pix,
            Decimal::from(10),
        );
        assert_eq!(updated.entradas, Decimal::from(30));
        assert_eq!(updated.dinheiro_esperado, Decimal::from(15));
    }

    #[test]
    fn cash_withdrawals_reduce_the_expected_drawer_balance() {
        let updated = apply_cashflow_movement(
            &totals(),
            CashflowTransactionKind::Saida,
            PaymentMethod::Dinheiro,
            Decimal::from(7),
        );
        assert_eq!(updated.saidas, Decimal::from(12));
        assert_eq!(updated.dinheiro_esperado, Decimal::from(8));
    }

    #[test]
    fn split_installments_preserves_exact_total_and_monthly_due_dates() {
        let total: Decimal = "100.00".parse().expect("decimal");
        let start: Date = "2026-01-31".parse().expect("date");
        let items = split_installments(total.clone(), 3, start);

        assert_eq!(items.len(), 3);
        assert_eq!(items[0].amount.to_string(), "33.33");
        assert_eq!(items[1].amount.to_string(), "33.33");
        assert_eq!(items[2].amount.to_string(), "33.34");
        assert_eq!(items[0].due_date.to_string(), "2026-01-31");
        assert_eq!(items[1].due_date.to_string(), "2026-02-28");
        assert_eq!(items[2].due_date.to_string(), "2026-03-31");
    }

    #[test]
    fn partial_and_final_settlements_transition_installment_status() {
        let original: Decimal = "100.00".parse().expect("decimal");
        let first = apply_installment_settlement(original.clone(), Decimal::from(0), "40.00".parse().expect("decimal"))
            .expect("baixa parcial");
        assert_eq!(first.new_paid_amount.to_string(), "40.00");
        assert_eq!(first.status, FinancialInstallmentStatus::Parcial);

        let second = apply_installment_settlement(original, first.new_paid_amount, "60.00".parse().expect("decimal"))
            .expect("baixa final");
        assert_eq!(second.new_paid_amount.to_string(), "100.00");
        assert_eq!(second.status, FinancialInstallmentStatus::Pago);
    }
}
