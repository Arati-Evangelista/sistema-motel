use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::{ApartmentCharge, ApartmentStay};
use crate::support::lodging;

pub fn is_current(stay: &ApartmentStay, charges: &[ApartmentCharge], exit_at: &Timestamp) -> bool {
    let Some(printed_exit) = stay.data_saida_impressa else {
        return false;
    };
    let Some(printed_lodging) = stay.valor_hospedagem_impresso.clone() else {
        return false;
    };
    let Some(printed_charges) = stay.extrato_lancamentos.as_deref() else {
        return false;
    };

    stay.extrato_impresso_em.is_some()
        && printed_exit == *exit_at
        && lodging_amount(stay, exit_at) == printed_lodging.round(2)
        && charge_fingerprint(charges) == printed_charges
}

pub fn lodging_amount(stay: &ApartmentStay, exit_at: &Timestamp) -> Decimal {
    let elapsed = (exit_at.as_second() - stay.data_entrada.as_second()).div_euclid(60);
    lodging::quote_lodging(&stay.valor_diaria, stay.minutos, elapsed).valor
}

pub fn charge_fingerprint(charges: &[ApartmentCharge]) -> String {
    let mut rows = charges
        .iter()
        .map(|charge| {
            format!(
                "{}:{}:{}",
                charge.id,
                charge.quantidade.round(3),
                charge.valor_total.round(2)
            )
        })
        .collect::<Vec<_>>();
    rows.sort();
    rows.join("|")
}
