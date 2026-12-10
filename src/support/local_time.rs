use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::InvalidInput;

const ZONE: &str = "America/Sao_Paulo";

pub fn format_input(timestamp: &Timestamp) -> String {
    timestamp
        .in_tz(ZONE)
        .expect("fuso de Brasília")
        .format("%Y-%m-%dT%H:%M")
        .to_string()
}

pub fn parse_input(value: &str, field: &str) -> laravel::Result<Timestamp> {
    let local = laravel::time::civil::DateTime::strptime("%Y-%m-%dT%H:%M", value).map_err(|_| invalid(field))?;
    let zoned = local.in_tz(ZONE).map_err(|_| invalid(field))?;

    Ok(zoned.timestamp())
}

fn invalid(field: &str) -> InvalidInput {
    InvalidInput::new().with(field, "Informe uma data e hora válidas.")
}
