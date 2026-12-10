use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Apartment, ApartmentStatus, ApartmentStay, ApartmentStayStatus, RoomType};

const PER_PAGE: u64 = 8;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GovernanceRow {
    id: u64,
    number: String,
    type_name: String,
    status: String,
    situation: String,
    notes: Option<String>,
    has_active_stay: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PageInfo {
    current_page: u64,
    last_page: u64,
    total: u64,
    per_page: u64,
}

#[laravel::query]
pub struct GovernanceFilters {
    search: Option<String>,
    #[default = 1]
    #[validate(min_value(1))]
    page: u32,
}

pub async fn index(Query(filters): Query<GovernanceFilters>) -> laravel::Result<Page> {
    let search = filters
        .search
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let page = Apartment::query()
        .filter(Apartment::status.eq(ApartmentStatus::Limpeza) | Apartment::status.eq(ApartmentStatus::Manutencao))
        .when_some(search, |query, search| query.filter(Apartment::numero.contains(search)))
        .order_by(Apartment::numero)
        .order_by(Apartment::id)
        .paginate(PER_PAGE)
        .page(u64::from(filters.page))
        .await?;
    let info = PageInfo {
        current_page: page.current_page(),
        last_page: page.last_page(),
        total: page.total(),
        per_page: page.per_page(),
    };
    let apartments = page.into_items();
    let type_names = room_type_names(&apartments).await?;
    let active_stays = active_stay_ids(&apartments).await?;
    let apartments = apartments
        .into_iter()
        .map(|apartment| governance_row(apartment, &type_names, &active_stays))
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "Operacao/Governanca",
        props! {
            apartments => apartments,
            pagination => info,
            search => search.unwrap_or("").to_owned(),
        },
    ))
}

async fn room_type_names(apartments: &[Apartment]) -> laravel::Result<HashMap<u64, String>> {
    let ids = apartments
        .iter()
        .map(|apartment| apartment.room_type_id)
        .collect::<Vec<_>>();
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let room_types = RoomType::query().filter(RoomType::id.is_in(ids)).get().await?;

    Ok(room_types
        .into_iter()
        .map(|room_type| (room_type.id, room_type.nome))
        .collect())
}

async fn active_stay_ids(apartments: &[Apartment]) -> laravel::Result<HashMap<u64, bool>> {
    let ids = apartments.iter().map(|apartment| apartment.id).collect::<Vec<_>>();
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let stays = ApartmentStay::query()
        .filter(ApartmentStay::apartment_id.is_in(ids))
        .filter(ApartmentStay::status.eq(ApartmentStayStatus::Ativa))
        .get()
        .await?;

    Ok(stays.into_iter().map(|stay| (stay.apartment_id, true)).collect())
}

fn governance_row(
    apartment: Apartment,
    type_names: &HashMap<u64, String>,
    active_stays: &HashMap<u64, bool>,
) -> GovernanceRow {
    GovernanceRow {
        id: apartment.id,
        number: apartment.numero,
        type_name: type_names.get(&apartment.room_type_id).cloned().unwrap_or_default(),
        status: status_label(apartment.status).to_owned(),
        situation: situation_label(apartment.situacao).to_owned(),
        notes: apartment.observacao,
        has_active_stay: active_stays.contains_key(&apartment.id),
    }
}

fn status_label(status: ApartmentStatus) -> &'static str {
    match status {
        ApartmentStatus::Limpeza => "Limpeza",
        ApartmentStatus::Manutencao => "Manutenção",
        ApartmentStatus::Disponivel => "Disponível",
        ApartmentStatus::Ocupado => "Ocupado",
    }
}

fn situation_label(situation: crate::models::ApartmentSituation) -> &'static str {
    match situation {
        crate::models::ApartmentSituation::Ativo => "Ativo",
        crate::models::ApartmentSituation::Inativo => "Inativo",
    }
}
