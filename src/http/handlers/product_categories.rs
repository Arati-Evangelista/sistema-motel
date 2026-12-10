use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::ProductCategory;

const PER_PAGE: u64 = 8;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CategoryRow {
    id: u64,
    name: String,
    active: bool,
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
pub struct CategoryFilters {
    search: Option<String>,
    #[default = 1]
    #[validate(min_value(1))]
    page: u32,
}

#[laravel::input(fills = ProductCategory)]
#[validate(authenticated)]
pub struct StoreCategory {
    #[validate(
        required.message("Informe o nome."),
        max_length(255).message("O nome deve ter no máximo 255 caracteres."),
        unique(ProductCategory::nome).message("Já existe uma categoria com este nome."),
    )]
    nome: String,
    #[serde(default = "default_active")]
    ativo: bool,
}

#[laravel::input(fills = ProductCategory)]
#[validate(authenticated)]
pub struct UpdateCategory {
    #[validate(
        required.message("Informe o nome."),
        max_length(255).message("O nome deve ter no máximo 255 caracteres."),
        unique(ProductCategory::nome, ignore = route("product_category")).message("Já existe uma categoria com este nome."),
    )]
    nome: String,
    #[serde(default = "default_active")]
    ativo: bool,
}

pub async fn index(Query(filters): Query<CategoryFilters>) -> laravel::Result<Page> {
    let search = filters
        .search
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let page = ProductCategory::query()
        .when_some(search, |query, search| {
            query.filter(ProductCategory::nome.contains(search))
        })
        .order_by(ProductCategory::nome)
        .order_by(ProductCategory::id)
        .paginate(PER_PAGE)
        .page(u64::from(filters.page))
        .await?;
    let info = PageInfo {
        current_page: page.current_page(),
        last_page: page.last_page(),
        total: page.total(),
        per_page: page.per_page(),
    };
    let categories = page
        .into_items()
        .into_iter()
        .map(|category| CategoryRow {
            id: category.id,
            name: category.nome,
            active: category.ativo,
        })
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "Estoque/Categorias",
        props! {
            categories => categories,
            pagination => info,
            search => search.unwrap_or("").to_owned(),
        },
    ))
}

pub async fn store(Valid(input): Valid<StoreCategory>) -> laravel::Result<Redirect> {
    create!(ProductCategory { ..input }).await?;

    Ok(Redirect::to("/estoque/categorias").with("status", "Categoria cadastrada."))
}

pub async fn update(
    mut product_category: ProductCategory,
    Valid(input): Valid<UpdateCategory>,
) -> laravel::Result<Redirect> {
    update!(product_category { ..input }).await?;

    Ok(Redirect::to("/estoque/categorias").with("status", "Categoria atualizada."))
}

pub async fn destroy(product_category: ProductCategory) -> laravel::Result<Redirect> {
    product_category.delete().await?;

    Ok(Redirect::to("/estoque/categorias").with("status", "Categoria excluída."))
}

fn default_active() -> bool {
    true
}
