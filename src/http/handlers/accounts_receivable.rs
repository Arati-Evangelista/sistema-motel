use laravel::inertia::Page;
use laravel::prelude::*;

use crate::http::handlers::financial_titles::{
    self, InstallmentIdParam, SettleInstallmentForm, StoreFinancialTitle, TitleFilters, TitleIdParam,
    UpdateFinancialTitle,
};
use crate::models::{FinancialTitleKind, User};

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<TitleFilters>,
) -> laravel::Result<Page> {
    financial_titles::render_index(&user, filters, FinancialTitleKind::Receber, "Financeiro/ContasReceber").await
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreFinancialTitle>,
) -> laravel::Result<Redirect> {
    financial_titles::store_title(
        &user,
        input,
        FinancialTitleKind::Receber,
        "/financeiro/contas-receber",
        "Conta a receber cadastrada.",
    )
    .await
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(params): Params<TitleIdParam>,
    Valid(input): Valid<UpdateFinancialTitle>,
) -> laravel::Result<Redirect> {
    financial_titles::update_installment(
        &user,
        params.id,
        input,
        FinancialTitleKind::Receber,
        "/financeiro/contas-receber",
        "Conta a receber atualizada.",
    )
    .await
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(params): Params<TitleIdParam>,
) -> laravel::Result<Redirect> {
    financial_titles::destroy_installment(
        &user,
        params.id,
        FinancialTitleKind::Receber,
        "/financeiro/contas-receber",
        "Conta a receber excluída.",
    )
    .await
}

pub async fn settle(
    Authenticated(user): Authenticated<User>,
    Params(params): Params<InstallmentIdParam>,
    Valid(input): Valid<SettleInstallmentForm>,
) -> laravel::Result<Redirect> {
    financial_titles::settle(
        &user,
        params.id,
        input,
        FinancialTitleKind::Receber,
        "/financeiro/contas-receber",
        "Recebimento registrado com sucesso.",
    )
    .await
}
