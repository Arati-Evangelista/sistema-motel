use std::collections::{BTreeMap, HashMap};

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::InvalidInput;
use serde::Serialize;

use crate::actions::governance::elapsed_minutes;
use crate::models::{Apartment, GovernanceLog, GovernanceLogKind, RoomType, SystemSetting, User};
use crate::support::local_time;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct EstablishmentHeader {
    name: String,
    legal_name: Option<String>,
    cnpj: Option<String>,
    phone: Option<String>,
    city: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GovernanceLogRow {
    id: u64,
    apartment_number: String,
    room_type: String,
    kind: String,
    kind_label: String,
    day: String,
    started_time: String,
    released_day: Option<String>,
    released_time: Option<String>,
    status: String,
    status_label: String,
    duration_minutes: i32,
    notes: Option<String>,
    started_by: Option<String>,
    released_by: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DailySummaryRow {
    day: String,
    cleaning_count: usize,
    cleaning_minutes: i32,
    maintenance_count: usize,
    maintenance_minutes: i32,
    total_count: usize,
    total_minutes: i32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GovernanceReportSummary {
    cleaning_total: usize,
    cleaning_open: usize,
    cleaning_released: usize,
    cleaning_minutes: i32,
    cleaning_avg_minutes: i32,
    maintenance_total: usize,
    maintenance_open: usize,
    maintenance_released: usize,
    maintenance_minutes: i32,
    total_records: usize,
    total_minutes: i32,
}

#[laravel::query]
pub struct GovernanceReportFilters {
    pub inicio: Option<String>,
    pub fim: Option<String>,
    pub tipo: Option<String>,
    pub situacao: Option<String>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<GovernanceReportFilters>,
) -> laravel::Result<Page> {
    let today = laravel::time::today();
    let inicio = parse_date(filters.inicio.as_deref(), today, "inicio")?;
    let fim = parse_date(filters.fim.as_deref(), today, "fim")?;
    if fim < inicio {
        return Err(InvalidInput::new()
            .with("fim", "A data final deve ser igual ou posterior à data inicial.")
            .into());
    }

    let report_type = match filters.tipo.as_deref().map(str::trim) {
        Some("manutencao") => "manutencao",
        _ => "limpeza",
    };
    let kind_filter = Some(report_type);
    let status_filter = filters
        .situacao
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());

    let now = laravel::now().timestamp();
    let settings = SystemSetting::current().await?;
    let city = match (&settings.cidade, &settings.uf) {
        (Some(c), Some(u)) if !c.is_empty() && !u.is_empty() => Some(format!("{c} / {u}")),
        (Some(c), _) if !c.is_empty() => Some(c.clone()),
        _ => None,
    };
    let establishment = EstablishmentHeader {
        name: settings.nome,
        legal_name: settings.razao_social,
        cnpj: settings.cnpj,
        phone: settings.telefone,
        city,
    };

    let apartments = Apartment::query().get().await?;
    let room_types = RoomType::query().get().await?;
    let type_names = room_types
        .into_iter()
        .map(|rt| (rt.id, rt.nome))
        .collect::<HashMap<_, _>>();
    let apartments_by_id = apartments.into_iter().map(|ap| (ap.id, ap)).collect::<HashMap<_, _>>();
    let users = User::query().get().await?;
    let user_names = users
        .into_iter()
        .map(|item| (item.id, item.name))
        .collect::<HashMap<_, _>>();

    let logs = GovernanceLog::query()
        .order_by(GovernanceLog::iniciado_em.desc())
        .order_by(GovernanceLog::id.desc())
        .get()
        .await?;

    let mut rows = Vec::new();
    let mut daily_map: BTreeMap<String, (usize, i32, usize, i32)> = BTreeMap::new();

    let mut cleaning_total = 0usize;
    let mut cleaning_open = 0usize;
    let mut cleaning_released = 0usize;
    let mut cleaning_minutes = 0i32;
    let mut maintenance_total = 0usize;
    let mut maintenance_open = 0usize;
    let mut maintenance_released = 0usize;
    let mut maintenance_minutes = 0i32;

    for log in logs {
        let started_local = local_time::format_input(&log.iniciado_em);
        let started_day_str = started_local[..10].to_owned();
        let started_time = started_local.get(11..16).unwrap_or("00:00").to_owned();

        let released_local = log.liberado_em.as_ref().map(local_time::format_input);
        let released_day_str = released_local.as_ref().map(|v| v[..10].to_owned());
        let released_time = released_local.as_ref().and_then(|v| v.get(11..16)).map(str::to_owned);

        let started_date = started_day_str.parse::<Date>().ok();
        let released_date = released_day_str.as_deref().and_then(|d| d.parse::<Date>().ok());
        let is_open = log.liberado_em.is_none();

        let in_period = match (started_date, released_date) {
            (Some(s), Some(r)) => (s >= inicio && s <= fim) || (r >= inicio && r <= fim),
            (Some(s), None) => (s >= inicio && s <= fim) || (s <= fim && fim >= today),
            _ => false,
        };
        if !in_period {
            continue;
        }

        let kind_key = match log.tipo {
            GovernanceLogKind::Limpeza => "limpeza",
            GovernanceLogKind::Manutencao => "manutencao",
        };
        if let Some(expected) = kind_filter
            && kind_key != expected
        {
            continue;
        }
        if let Some(expected) = status_filter {
            let matches = match expected {
                "em_andamento" => is_open,
                "liberado" => !is_open,
                _ => true,
            };
            if !matches {
                continue;
            }
        }

        let duration_minutes = match log.duracao_minutos {
            Some(mins) => mins,
            None => elapsed_minutes(&log.iniciado_em, &now),
        };

        let daily = daily_map.entry(started_day_str.clone()).or_insert((0, 0, 0, 0));
        match log.tipo {
            GovernanceLogKind::Limpeza => {
                cleaning_total += 1;
                cleaning_minutes += duration_minutes;
                if is_open {
                    cleaning_open += 1;
                } else {
                    cleaning_released += 1;
                }
                daily.0 += 1;
                daily.1 += duration_minutes;
            }
            GovernanceLogKind::Manutencao => {
                maintenance_total += 1;
                maintenance_minutes += duration_minutes;
                if is_open {
                    maintenance_open += 1;
                } else {
                    maintenance_released += 1;
                }
                daily.2 += 1;
                daily.3 += duration_minutes;
            }
        }

        let (apartment_number, room_type) = match apartments_by_id.get(&log.apartment_id) {
            Some(ap) => (
                ap.numero.clone(),
                type_names
                    .get(&ap.room_type_id)
                    .cloned()
                    .unwrap_or_else(|| "Quarto".to_owned()),
            ),
            None => (format!("#{}", log.apartment_id), "Quarto".to_owned()),
        };

        let status_label = if !is_open {
            "Liberado para uso"
        } else if log.tipo == GovernanceLogKind::Limpeza {
            "Em limpeza"
        } else {
            "Em manutenção"
        };

        rows.push(GovernanceLogRow {
            id: log.id,
            apartment_number,
            room_type,
            kind: kind_key.to_owned(),
            kind_label: match log.tipo {
                GovernanceLogKind::Limpeza => "Limpeza".to_owned(),
                GovernanceLogKind::Manutencao => "Manutenção".to_owned(),
            },
            day: started_day_str,
            started_time,
            released_day: released_day_str,
            released_time,
            status: if is_open {
                "em_andamento".to_owned()
            } else {
                "liberado".to_owned()
            },
            status_label: status_label.to_owned(),
            duration_minutes,
            notes: log.observacao,
            started_by: log.iniciado_por.and_then(|id| user_names.get(&id).cloned()),
            released_by: log.liberado_por.and_then(|id| user_names.get(&id).cloned()),
        });
    }

    let daily_summary = daily_map
        .into_iter()
        .rev()
        .map(|(day, (cc, cm, mc, mm))| DailySummaryRow {
            day,
            cleaning_count: cc,
            cleaning_minutes: cm,
            maintenance_count: mc,
            maintenance_minutes: mm,
            total_count: cc + mc,
            total_minutes: cm + mm,
        })
        .collect::<Vec<_>>();

    let total_records = cleaning_total + maintenance_total;
    let total_minutes = cleaning_minutes + maintenance_minutes;
    let cleaning_avg_minutes = if cleaning_total > 0 {
        cleaning_minutes / (cleaning_total as i32)
    } else {
        0
    };

    let summary = GovernanceReportSummary {
        cleaning_total,
        cleaning_open,
        cleaning_released,
        cleaning_minutes,
        cleaning_avg_minutes,
        maintenance_total,
        maintenance_open,
        maintenance_released,
        maintenance_minutes,
        total_records,
        total_minutes,
    };

    let generated_at = local_time::format_input(&now);

    Ok(inertia::render(
        "Operacao/RelatorioGovernanca",
        props! {
            establishment => establishment,
            generatedAt => generated_at,
            generatedBy => user.name,
            summary => summary,
            rows => rows,
            dailySummary => daily_summary,
            filters => serde_json::json!({
                "inicio": inicio.to_string(),
                "fim": fim.to_string(),
                "tipo": report_type,
                "situacao": filters.situacao.unwrap_or_default(),
            }),
        },
    ))
}

fn parse_date(value: Option<&str>, default: Date, field: &str) -> laravel::Result<Date> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(default);
    };
    value
        .parse()
        .map_err(|_| InvalidInput::new().with(field, "Informe uma data válida.").into())
}
