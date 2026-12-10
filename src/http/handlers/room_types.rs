use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::RoomType;

const PER_PAGE: u64 = 8;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RoomTypeRow {
    id: u64,
    name: String,
    description: Option<String>,
    capacity: i32,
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
pub struct RoomTypeFilters {
    search: Option<String>,
    #[default = 1]
    #[validate(min_value(1))]
    page: u32,
}

#[laravel::input(fills = RoomType)]
#[validate(authenticated)]
pub struct StoreRoomType {
    #[validate(
        required.message("Informe o nome."),
        max_length(255).message("O nome deve ter no máximo 255 caracteres."),
        unique(RoomType::nome).message("Já existe um tipo de quarto com este nome."),
    )]
    nome: String,
    #[validate(max_length(1000).message("A descrição deve ter no máximo 1000 caracteres."))]
    descricao: Option<String>,
    #[validate(
        required.message("Informe a capacidade."),
        min_value(1).message("A capacidade precisa ser de ao menos 1 pessoa."),
        max_value(20).message("A capacidade não pode passar de 20 pessoas."),
    )]
    capacidade: i32,
}

#[laravel::input(fills = RoomType)]
#[validate(authenticated)]
pub struct UpdateRoomType {
    #[validate(
        required.message("Informe o nome."),
        max_length(255).message("O nome deve ter no máximo 255 caracteres."),
        unique(RoomType::nome, ignore = route("room_type")).message("Já existe um tipo de quarto com este nome."),
    )]
    nome: String,
    #[validate(max_length(1000).message("A descrição deve ter no máximo 1000 caracteres."))]
    descricao: Option<String>,
    #[validate(
        required.message("Informe a capacidade."),
        min_value(1).message("A capacidade precisa ser de ao menos 1 pessoa."),
        max_value(20).message("A capacidade não pode passar de 20 pessoas."),
    )]
    capacidade: i32,
}

pub async fn index(Query(filters): Query<RoomTypeFilters>) -> laravel::Result<Page> {
    let search = filters
        .search
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let page = RoomType::query()
        .when_some(search, |query, search| {
            query.filter(RoomType::nome.contains(search) | RoomType::descricao.contains(search))
        })
        .order_by(RoomType::nome)
        .order_by(RoomType::id)
        .paginate(PER_PAGE)
        .page(u64::from(filters.page))
        .await?;
    let info = PageInfo {
        current_page: page.current_page(),
        last_page: page.last_page(),
        total: page.total(),
        per_page: page.per_page(),
    };
    let room_types = page.into_items().into_iter().map(room_type_row).collect::<Vec<_>>();

    Ok(inertia::render(
        "Cadastros/TiposDeQuartos",
        props! {
            roomTypes => room_types,
            pagination => info,
            search => search.unwrap_or("").to_owned(),
        },
    ))
}

pub async fn store(Valid(input): Valid<StoreRoomType>) -> laravel::Result<Redirect> {
    create!(RoomType { ..input }).await?;

    Ok(Redirect::to("/cadastros/tipos-de-quartos").with("status", "Tipo de quarto cadastrado."))
}

pub async fn update(mut room_type: RoomType, Valid(input): Valid<UpdateRoomType>) -> laravel::Result<Redirect> {
    update!(room_type { ..input }).await?;

    Ok(Redirect::to("/cadastros/tipos-de-quartos").with("status", "Tipo de quarto atualizado."))
}

pub async fn destroy(room_type: RoomType) -> laravel::Result<Redirect> {
    room_type.delete().await?;

    Ok(Redirect::to("/cadastros/tipos-de-quartos").with("status", "Tipo de quarto excluído."))
}

fn room_type_row(room_type: RoomType) -> RoomTypeRow {
    RoomTypeRow {
        id: room_type.id,
        name: room_type.nome,
        description: room_type.descricao,
        capacity: room_type.capacidade,
    }
}
