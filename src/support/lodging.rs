use laravel::numeric::Decimal;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LodgingQuote {
    pub periodos: u32,
    pub valor: Decimal,
}

pub fn quote_lodging(rate: &Decimal, minutes: i32, elapsed_minutes: i64) -> LodgingQuote {
    let period = i64::from(minutes).max(1);
    let elapsed = elapsed_minutes.max(1);
    let periodos = u32::try_from((elapsed + period - 1) / period).unwrap_or(1).max(1);
    let valor = (rate.clone() * Decimal::from(periodos)).round(2);

    LodgingQuote { periodos, valor }
}

pub fn minutes_until_next_daily(minutes: i32, elapsed_minutes: i64) -> i64 {
    let period = i64::from(minutes).max(1);
    if elapsed_minutes <= 0 {
        return period;
    }
    let periodos = (elapsed_minutes + period - 1) / period;
    (periodos * period) - elapsed_minutes
}

#[cfg(test)]
mod tests {
    use super::{minutes_until_next_daily, quote_lodging};

    fn money(value: &str) -> laravel::numeric::Decimal {
        value.parse().unwrap()
    }

    #[test]
    fn one_period_covers_the_configured_minutes() {
        let quote = quote_lodging(&money("100.00"), 120, 120);
        assert_eq!(quote.periodos, 1);
        assert_eq!(quote.valor, money("100.00"));
    }

    #[test]
    fn each_started_period_adds_another_daily_rate() {
        let quote = quote_lodging(&money("100.00"), 120, 121);
        assert_eq!(quote.periodos, 2);
        assert_eq!(quote.valor, money("200.00"));
    }

    #[test]
    fn remaining_minutes_counts_down_to_the_next_daily_rollover() {
        assert_eq!(minutes_until_next_daily(120, 0), 120);
        assert_eq!(minutes_until_next_daily(120, 105), 15);
        assert_eq!(minutes_until_next_daily(120, 120), 0);
        assert_eq!(minutes_until_next_daily(120, 121), 119);
        assert_eq!(minutes_until_next_daily(120, 225), 15);
    }
}
