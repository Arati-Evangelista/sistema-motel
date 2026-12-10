use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use serde::Serialize;

use crate::actions::governance as governance_actions;
use crate::models::{Apartment, ApartmentSituation, ApartmentStatus, GovernanceLogKind, RoomType, User};

const PER_PAGE: u64 = 8;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ApartmentRow {
    id: u64,
    number: String,
    room_type_id: u64,
    room_type_name: String,
    daily_rate: String,
    minutes: i32,
    status: String,
    situation: String,
    notes: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RoomTypeOption {
    id: u64,
    name: String,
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
pub struct ApartmentFilters {
    search: Option<String>,
    #[default = 1]
    #[validate(min_value(1))]
    page: u32,
}

#[laravel::input(fills = Apartment)]
#[validate(authenticated)]
pub struct StoreApartment {
    #[validate(
        required.message("Informe o número do apartamento."),
        max_length(50).message("O número deve ter no máximo 50 caracteres."),
        unique(Apartment::numero).message("Já existe um apartamento com este número."),
    )]
    numero: String,
    #[validate(
        required.message("Selecione o tipo de apartamento."),
        exists(RoomType::id).message("Selecione um tipo de apartamento válido."),
    )]
    room_type_id: u64,
    #[validate(
        required.message("Informe o valor da diária."),
        min_value(0).message("O valor da diária não pode ser negativo."),
    )]
    valor_diaria: Decimal,
    #[validate(
        required.message("Informe os minutos da diária."),
        min_value(1).message("A diária precisa ter ao menos 1 minuto."),
        max_value(1440).message("A diária não pode passar de 1440 minutos."),
    )]
    minutos: i32,
    status: ApartmentStatus,
    situacao: ApartmentSituation,
    #[validate(max_length(500).message("A observação deve ter no máximo 500 caracteres."))]
    observacao: Option<String>,
}

#[laravel::input(fills = Apartment)]
#[validate(authenticated)]
pub struct UpdateApartment {
    #[validate(
        required.message("Informe o número do apartamento."),
        max_length(50).message("O número deve ter no máximo 50 caracteres."),
        unique(Apartment::numero, ignore = route("apartment")).message("Já existe um apartamento com este número."),
    )]
    numero: String,
    #[validate(
        required.message("Selecione o tipo de apartamento."),
        exists(RoomType::id).message("Selecione um tipo de apartamento válido."),
    )]
    room_type_id: u64,
    #[validate(
        required.message("Informe o valor da diária."),
        min_value(0).message("O valor da diária não pode ser negativo."),
    )]
    valor_diaria: Decimal,
    #[validate(
        required.message("Informe os minutos da diária."),
        min_value(1).message("A diária precisa ter ao menos 1 minuto."),
        max_value(1440).message("A diária não pode passar de 1440 minutos."),
    )]
    minutos: i32,
    status: ApartmentStatus,
    situacao: ApartmentSituation,
    #[validate(max_length(500).message("A observação deve ter no máximo 500 caracteres."))]
    observacao: Option<String>,
}

pub async fn index(Query(filters): Query<ApartmentFilters>) -> laravel::Result<Page> {
    let search = filters
        .search
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let room_types = RoomType::query()
        .order_by(RoomType::nome)
        .order_by(RoomType::id)
        .get()
        .await?;
    let names = room_types
        .iter()
        .map(|room_type| (room_type.id, room_type.nome.clone()))
        .collect::<std::collections::HashMap<_, _>>();
    let page = Apartment::query()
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
    let apartments = page
        .into_items()
        .into_iter()
        .map(|apartment| apartment_row(apartment, &names))
        .collect::<Vec<_>>();
    let room_type_options = room_types
        .into_iter()
        .map(|room_type| RoomTypeOption {
            id: room_type.id,
            name: room_type.nome,
        })
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "Cadastros/Apartamentos",
        props! {
            apartments => apartments,
            roomTypes => room_type_options,
            pagination => info,
            search => search.unwrap_or("").to_owned(),
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(mut input): Valid<StoreApartment>,
) -> laravel::Result<Redirect> {
    let maintenance_note = if input.status == ApartmentStatus::Manutencao {
        input
            .observacao
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .map(str::to_owned)
    } else {
        None
    };
    input.observacao = maintenance_note.clone();

    let apartment = create!(Apartment { ..input }).await?;
    match apartment.status {
        ApartmentStatus::Limpeza => {
            governance_actions::open_log(apartment.id, GovernanceLogKind::Limpeza, Some(user.id), None).await?;
        }
        ApartmentStatus::Manutencao => {
            governance_actions::open_log(
                apartment.id,
                GovernanceLogKind::Manutencao,
                Some(user.id),
                maintenance_note,
            )
            .await?;
        }
        _ => {}
    }

    Ok(Redirect::to("/cadastros/apartamentos").with("status", "Apartamento cadastrado."))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut apartment: Apartment,
    Valid(mut input): Valid<UpdateApartment>,
) -> laravel::Result<Redirect> {
    let previous = apartment.status;
    let next = input.status;
    let apartment_id = apartment.id;
    let maintenance_note = if next == ApartmentStatus::Manutencao {
        input
            .observacao
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .map(str::to_owned)
    } else {
        None
    };
    input.observacao = maintenance_note.clone();

    update!(apartment { ..input }).await?;
    if previous != next {
        match next {
            ApartmentStatus::Limpeza => {
                governance_actions::open_log(apartment_id, GovernanceLogKind::Limpeza, Some(user.id), None).await?;
            }
            ApartmentStatus::Manutencao => {
                governance_actions::open_log(
                    apartment_id,
                    GovernanceLogKind::Manutencao,
                    Some(user.id),
                    maintenance_note,
                )
                .await?;
            }
            ApartmentStatus::Disponivel | ApartmentStatus::Ocupado => {
                governance_actions::close_open_log(apartment_id, Some(user.id)).await?;
            }
        }
    } else if next == ApartmentStatus::Manutencao {
        governance_actions::update_open_note(apartment_id, maintenance_note).await?;
    }

    Ok(Redirect::to("/cadastros/apartamentos").with("status", "Apartamento atualizado."))
}

pub async fn destroy(apartment: Apartment) -> laravel::Result<Redirect> {
    apartment.delete().await?;

    Ok(Redirect::to("/cadastros/apartamentos").with("status", "Apartamento excluído."))
}

fn apartment_row(apartment: Apartment, names: &std::collections::HashMap<u64, String>) -> ApartmentRow {
    ApartmentRow {
        id: apartment.id,
        number: apartment.numero,
        room_type_id: apartment.room_type_id,
        room_type_name: names.get(&apartment.room_type_id).cloned().unwrap_or_default(),
        daily_rate: apartment.valor_diaria.to_string(),
        minutes: apartment.minutos,
        status: status_value(apartment.status).to_owned(),
        situation: situation_value(apartment.situacao).to_owned(),
        notes: apartment.observacao,
    }
}

fn status_value(status: ApartmentStatus) -> &'static str {
    match status {
        ApartmentStatus::Disponivel => "disponivel",
        ApartmentStatus::Ocupado => "ocupado",
        ApartmentStatus::Limpeza => "limpeza",
        ApartmentStatus::Manutencao => "manutencao",
    }
}

fn situation_value(situation: ApartmentSituation) -> &'static str {
    match situation {
        ApartmentSituation::Ativo => "ativo",
        ApartmentSituation::Inativo => "inativo",
    }
}
