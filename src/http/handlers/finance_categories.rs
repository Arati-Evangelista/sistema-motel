use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::Serialize;

use crate::actions::finance::{ensure_company_id, ensure_default_categories};
use crate::models::{CashflowTransaction, FinancialCategory, FinancialCategoryKind, FinancialTitle, User};

const PER_PAGE: u64 = 8;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CategoryRow {
    id: u64,
    kind: String,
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
    kind: Option<String>,
    #[default = 1]
    #[validate(min_value(1))]
    page: u32,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreFinanceCategory {
    #[validate(required.message("Selecione o tipo."))]
    tipo: FinancialCategoryKind,
    #[validate(
        required.message("Informe o nome."),
        max_length(255).message("O nome deve ter no máximo 255 caracteres."),
    )]
    nome: String,
    #[serde(default = "default_active")]
    ativo: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateFinanceCategory {
    #[validate(required.message("Selecione o tipo."))]
    tipo: FinancialCategoryKind,
    #[validate(
        required.message("Informe o nome."),
        max_length(255).message("O nome deve ter no máximo 255 caracteres."),
    )]
    nome: String,
    #[serde(default = "default_active")]
    ativo: bool,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<CategoryFilters>,
) -> laravel::Result<Page> {
    let company_id = ensure_company_id(&user).await?;
    ensure_default_categories(company_id).await?;
    let search = filters
        .search
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let mut query = FinancialCategory::query().filter(FinancialCategory::company_id.eq(company_id));
    if let Some(search) = search {
        query = query.filter(FinancialCategory::nome.contains(search));
    }
    if let Some(kind) = filters.kind.as_deref()
        && let Some(kind) = kind_from_string(kind)
    {
        query = query.filter(FinancialCategory::tipo.eq(kind));
    }
    let page = query
        .order_by(FinancialCategory::nome)
        .order_by(FinancialCategory::id)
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
            kind: kind_to_string(category.tipo).to_owned(),
            name: category.nome,
            active: category.ativo,
        })
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "Financeiro/Categorias",
        props! {
            categories => categories,
            pagination => info,
            search => search.unwrap_or("").to_owned(),
            kind => filters.kind.unwrap_or_default(),
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreFinanceCategory>,
) -> laravel::Result<Redirect> {
    let company_id = ensure_company_id(&user).await?;
    ensure_unique(company_id, input.tipo, &input.nome, None).await?;
    create!(FinancialCategory {
        company_id,
        tipo: input.tipo,
        nome: input.nome,
        ativo: input.ativo,
    })
    .await?;
    Ok(Redirect::to("/financeiro/categorias").with("status", "Categoria financeira cadastrada."))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut finance_category: FinancialCategory,
    Valid(input): Valid<UpdateFinanceCategory>,
) -> laravel::Result<Redirect> {
    let company_id = ensure_company_id(&user).await?;
    if finance_category.company_id != company_id {
        return Err(InvalidInput::new()
            .with("categoria", "Categoria não encontrada.")
            .into());
    }
    ensure_unique(company_id, input.tipo, &input.nome, Some(finance_category.id)).await?;
    update!(finance_category {
        tipo: input.tipo,
        nome: input.nome,
        ativo: input.ativo,
    })
    .await?;
    Ok(Redirect::to("/financeiro/categorias").with("status", "Categoria financeira atualizada."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    finance_category: FinancialCategory,
) -> laravel::Result<Redirect> {
    let company_id = ensure_company_id(&user).await?;
    if finance_category.company_id != company_id {
        return Err(InvalidInput::new()
            .with("categoria", "Categoria não encontrada.")
            .into());
    }
    let in_titles = FinancialTitle::query()
        .filter(
            FinancialTitle::company_id.eq(company_id) & FinancialTitle::financial_category_id.eq(finance_category.id),
        )
        .exists()
        .await?;
    let in_transactions = CashflowTransaction::query()
        .filter(
            CashflowTransaction::company_id.eq(company_id)
                & CashflowTransaction::financial_category_id.eq(finance_category.id),
        )
        .exists()
        .await?;
    if in_titles || in_transactions {
        return Err(InvalidInput::new()
            .with(
                "categoria",
                "Esta categoria possui lançamentos vinculados e não pode ser excluída. Desative-a se não quiser mais utilizá-la.",
            )
            .into());
    }
    finance_category.delete().await?;
    Ok(Redirect::to("/financeiro/categorias").with("status", "Categoria financeira excluída."))
}

async fn ensure_unique(
    company_id: u64,
    kind: FinancialCategoryKind,
    name: &str,
    ignore_id: Option<u64>,
) -> laravel::Result<()> {
    let mut query = FinancialCategory::query()
        .filter(FinancialCategory::company_id.eq(company_id))
        .filter(FinancialCategory::tipo.eq(kind))
        .filter(FinancialCategory::nome.eq(name));
    if let Some(id) = ignore_id {
        query = query.filter(FinancialCategory::id.ne(id));
    }
    if query.exists().await? {
        return Err(InvalidInput::new()
            .with("nome", "Já existe uma categoria com este nome e tipo.")
            .into());
    }
    Ok(())
}

fn kind_from_string(value: &str) -> Option<FinancialCategoryKind> {
    match value {
        "receita" => Some(FinancialCategoryKind::Receita),
        "despesa" => Some(FinancialCategoryKind::Despesa),
        _ => None,
    }
}

fn kind_to_string(kind: FinancialCategoryKind) -> &'static str {
    match kind {
        FinancialCategoryKind::Receita => "receita",
        FinancialCategoryKind::Despesa => "despesa",
    }
}

fn default_active() -> bool {
    true
}
