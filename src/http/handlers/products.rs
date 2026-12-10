use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{LegacyProductCategory, Product, ProductCategory};

const PER_PAGE: u64 = 8;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProductRow {
    id: u64,
    name: String,
    category_id: Option<u64>,
    category_name: Option<String>,
    price: String,
    stock: String,
    minimum: String,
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

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CategoryOptionRow {
    id: u64,
    name: String,
    active: bool,
}

#[laravel::query]
pub struct ProductFilters {
    search: Option<String>,
    #[default = 1]
    #[validate(min_value(1))]
    page: u32,
}

#[laravel::input(fills = Product)]
#[validate(authenticated)]
pub struct StoreProduct {
    #[validate(
        required.message("Informe o nome."),
        max_length(255).message("O nome deve ter no máximo 255 caracteres."),
        unique(Product::nome).message("Já existe um produto com este nome."),
    )]
    nome: String,
    #[validate(required.message("Selecione a categoria."), exists(ProductCategory::id).message("Selecione uma categoria válida."))]
    product_category_id: u64,
    #[validate(required.message("Informe o preço de venda."), min_value(0).message("O preço não pode ser negativo."))]
    preco: Decimal,
    #[validate(
        required.message("Informe o estoque atual."),
        min_value(0).message("O estoque não pode ser negativo."),
    )]
    estoque_atual: Decimal,
    #[validate(
        required.message("Informe o estoque mínimo."),
        min_value(0).message("O estoque mínimo não pode ser negativo."),
    )]
    estoque_minimo: Decimal,
    #[serde(default = "default_active")]
    ativo: bool,
}

#[laravel::input(fills = Product)]
#[validate(authenticated)]
pub struct UpdateProduct {
    #[validate(
        required.message("Informe o nome."),
        max_length(255).message("O nome deve ter no máximo 255 caracteres."),
        unique(Product::nome, ignore = route("product")).message("Já existe um produto com este nome."),
    )]
    nome: String,
    #[validate(required.message("Selecione a categoria."), exists(ProductCategory::id).message("Selecione uma categoria válida."))]
    product_category_id: u64,
    #[validate(required.message("Informe o preço de venda."), min_value(0).message("O preço não pode ser negativo."))]
    preco: Decimal,
    #[validate(
        required.message("Informe o estoque atual."),
        min_value(0).message("O estoque não pode ser negativo."),
    )]
    estoque_atual: Decimal,
    #[validate(
        required.message("Informe o estoque mínimo."),
        min_value(0).message("O estoque mínimo não pode ser negativo."),
    )]
    estoque_minimo: Decimal,
    #[serde(default = "default_active")]
    ativo: bool,
}

pub async fn index(Query(filters): Query<ProductFilters>) -> laravel::Result<Page> {
    let search = filters
        .search
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let page = Product::query()
        .when_some(search, |query, search| query.filter(Product::nome.contains(search)))
        .order_by(Product::nome)
        .order_by(Product::id)
        .paginate(PER_PAGE)
        .page(u64::from(filters.page))
        .await?;
    let info = PageInfo {
        current_page: page.current_page(),
        last_page: page.last_page(),
        total: page.total(),
        per_page: page.per_page(),
    };
    let categories = ProductCategory::query()
        .order_by(ProductCategory::nome)
        .order_by(ProductCategory::id)
        .get()
        .await?;
    let category_names = categories
        .iter()
        .map(|category| (category.id, category.nome.clone()))
        .collect::<std::collections::HashMap<_, _>>();
    let category_rows = categories
        .iter()
        .map(|category| CategoryOptionRow {
            id: category.id,
            name: category.nome.clone(),
            active: category.ativo,
        })
        .collect::<Vec<_>>();
    let products = page
        .into_items()
        .into_iter()
        .map(|product| product_row(product, &category_names))
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "Cadastros/Produtos",
        props! {
            products => products,
            pagination => info,
            search => search.unwrap_or("").to_owned(),
            categories => category_rows,
        },
    ))
}

pub async fn store(Valid(input): Valid<StoreProduct>) -> laravel::Result<Redirect> {
    create!(Product {
        nome: input.nome,
        categoria: LegacyProductCategory::Bebidas,
        product_category_id: Some(input.product_category_id),
        preco: input.preco,
        estoque_atual: input.estoque_atual,
        estoque_minimo: input.estoque_minimo,
        ativo: input.ativo,
    })
    .await?;

    Ok(Redirect::to("/estoque/produtos").with("status", "Produto cadastrado."))
}

pub async fn update(mut product: Product, Valid(input): Valid<UpdateProduct>) -> laravel::Result<Redirect> {
    update!(product {
        nome: input.nome,
        product_category_id: Some(input.product_category_id),
        preco: input.preco,
        estoque_atual: input.estoque_atual,
        estoque_minimo: input.estoque_minimo,
        ativo: input.ativo,
    })
    .await?;

    Ok(Redirect::to("/estoque/produtos").with("status", "Produto atualizado."))
}

pub async fn destroy(product: Product) -> laravel::Result<Redirect> {
    product.delete().await?;

    Ok(Redirect::to("/estoque/produtos").with("status", "Produto excluído."))
}

fn product_row(product: Product, category_names: &std::collections::HashMap<u64, String>) -> ProductRow {
    let category_name = product
        .product_category_id
        .and_then(|id| category_names.get(&id).cloned());
    ProductRow {
        id: product.id,
        name: product.nome,
        category_id: product.product_category_id,
        category_name,
        price: product.preco.to_string(),
        stock: product.estoque_atual.to_string(),
        minimum: product.estoque_minimo.to_string(),
        active: product.ativo,
    }
}

fn default_active() -> bool {
    true
}
