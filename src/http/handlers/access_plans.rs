use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::Serialize;

use crate::models::{AccessPlan, AccessPlanOption, User};
use crate::support::access_control;

const PER_PAGE: u64 = 8;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AccessPlanRow {
    id: u64,
    name: String,
    description: Option<String>,
    is_admin: bool,
    option_keys: Vec<String>,
    users_count: u64,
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
pub struct AccessPlanFilters {
    search: Option<String>,
    #[default = 1]
    #[validate(min_value(1))]
    page: u32,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreAccessPlan {
    #[validate(
        required.message("Informe o nome do plano."),
        max_length(255).message("O nome deve ter no máximo 255 caracteres."),
        unique(AccessPlan::name).message("Já existe um plano com este nome."),
    )]
    name: String,
    #[validate(max_length(1000).message("A descrição deve ter no máximo 1000 caracteres."))]
    description: Option<String>,
    #[validate(max_length(2000).message("Seleção de permissões inválida."))]
    option_keys: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateAccessPlan {
    #[validate(
        required.message("Informe o nome do plano."),
        max_length(255).message("O nome deve ter no máximo 255 caracteres."),
        unique(AccessPlan::name, ignore = route("access_plan"))
            .message("Já existe um plano com este nome."),
    )]
    name: String,
    #[validate(max_length(1000).message("A descrição deve ter no máximo 1000 caracteres."))]
    description: Option<String>,
    #[validate(max_length(2000).message("Seleção de permissões inválida."))]
    option_keys: String,
}

pub async fn index(
    Authenticated(_actor): Authenticated<User>,
    Query(filters): Query<AccessPlanFilters>,
) -> laravel::Result<Page> {
    let search = filters
        .search
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let page = AccessPlan::query()
        .when_some(search, |query, search| query.filter(AccessPlan::name.contains(search)))
        .order_by(AccessPlan::name)
        .order_by(AccessPlan::id)
        .paginate(PER_PAGE)
        .page(u64::from(filters.page))
        .await?;
    let info = PageInfo {
        current_page: page.current_page(),
        last_page: page.last_page(),
        total: page.total(),
        per_page: page.per_page(),
    };
    let plans = page.into_items();
    let plan_ids = plans.iter().map(|plan| plan.id).collect::<Vec<_>>();
    let mut option_keys = HashMap::<u64, Vec<String>>::new();
    if !plan_ids.is_empty() {
        for option in AccessPlanOption::query()
            .filter(AccessPlanOption::access_plan_id.is_in(&plan_ids))
            .order_by(AccessPlanOption::module_key)
            .order_by(AccessPlanOption::option_key)
            .get()
            .await?
        {
            option_keys
                .entry(option.access_plan_id)
                .or_default()
                .push(access_control::permission_key(&option.module_key, &option.option_key));
        }
    }

    let mut rows = Vec::with_capacity(plans.len());
    for plan in plans {
        rows.push(AccessPlanRow {
            id: plan.id,
            name: plan.name,
            description: plan.description,
            is_admin: plan.is_admin,
            option_keys: option_keys.remove(&plan.id).unwrap_or_default(),
            users_count: User::query().filter(User::access_plan_id.eq(plan.id)).count().await?,
        });
    }

    Ok(inertia::render(
        "Configuracoes/PlanosDeAcesso",
        props! {
            plans => rows,
            pagination => info,
            search => search.unwrap_or("").to_owned(),
            modules => access_control::MODULES,
        },
    ))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<StoreAccessPlan>,
) -> laravel::Result<Redirect> {
    let options = parse_option_keys(&input.option_keys)?;
    ensure_can_grant_options(&actor, &options).await?;
    let name = input.name;
    let description = input.description;

    laravel::db::transaction(async move |_| {
        let plan = create!(AccessPlan {
            name,
            description,
            is_admin: false,
        })
        .await?;
        replace_options(plan.id, options).await
    })
    .await?;

    Ok(Redirect::to("/configuracoes/planos-de-acesso").with("status", "Plano de acesso cadastrado."))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    mut access_plan: AccessPlan,
    Valid(input): Valid<UpdateAccessPlan>,
) -> laravel::Result<Redirect> {
    if access_plan.is_admin {
        return Err(InvalidInput::new()
            .with("access_plan", "O plano Administrador não pode ser alterado.")
            .into());
    }

    let options = parse_option_keys(&input.option_keys)?;
    ensure_can_grant_options(&actor, &options).await?;
    let name = input.name;
    let description = input.description;

    laravel::db::transaction(async move |_| {
        update!(access_plan { name, description }).await?;
        replace_options(access_plan.id, options).await
    })
    .await?;

    Ok(Redirect::to("/configuracoes/planos-de-acesso").with("status", "Plano de acesso atualizado."))
}

pub async fn destroy(access_plan: AccessPlan) -> laravel::Result<Redirect> {
    if access_plan.is_admin {
        return Err(InvalidInput::new()
            .with("access_plan", "O plano Administrador não pode ser excluído.")
            .into());
    }

    if User::query()
        .filter(User::access_plan_id.eq(access_plan.id))
        .exists()
        .await?
    {
        return Err(InvalidInput::new()
            .with("access_plan", "Não é possível excluir um plano atribuído a usuários.")
            .into());
    }

    access_plan.delete().await?;

    Ok(Redirect::to("/configuracoes/planos-de-acesso").with("status", "Plano de acesso excluído."))
}

async fn ensure_can_grant_options(actor: &User, options: &[(String, String)]) -> laravel::Result<()> {
    let plan = AccessPlan::find_or_fail(actor.access_plan_id).await?;
    if plan.is_admin {
        return Ok(());
    }

    let allowed = access_control::allowed_options(actor).await?;
    if options
        .iter()
        .any(|(module, option)| !allowed.contains(&access_control::permission_key(module, option)))
    {
        return Err(InvalidInput::new()
            .with("option_keys", "Você não pode conceder permissões que não possui.")
            .into());
    }

    Ok(())
}

fn parse_option_keys(value: &str) -> laravel::Result<Vec<(String, String)>> {
    let mut keys = Vec::new();
    let mut seen = Vec::new();

    for key in value.split(',').map(str::trim).filter(|key| !key.is_empty()) {
        if !access_control::is_valid_option(key) {
            return Err(InvalidInput::new()
                .with("option_keys", "Uma ou mais opções selecionadas são inválidas.")
                .into());
        }
        if seen.iter().any(|selected| selected == key) {
            return Err(InvalidInput::new()
                .with("option_keys", "Uma opção não pode ser selecionada mais de uma vez.")
                .into());
        }

        let Some((module_key, option_key)) = key.split_once('.') else {
            return Err(InvalidInput::new()
                .with("option_keys", "Uma ou mais opções selecionadas são inválidas.")
                .into());
        };
        seen.push(key.to_owned());
        keys.push((module_key.to_owned(), option_key.to_owned()));
    }

    if keys.is_empty() {
        return Err(InvalidInput::new()
            .with("option_keys", "Selecione ao menos uma opção para o plano.")
            .into());
    }

    Ok(keys)
}

async fn replace_options(plan_id: u64, options: Vec<(String, String)>) -> laravel::Result<()> {
    for option in AccessPlanOption::query()
        .filter(AccessPlanOption::access_plan_id.eq(plan_id))
        .get()
        .await?
    {
        option.delete().await?;
    }

    for (module_key, option_key) in options {
        create!(AccessPlanOption {
            access_plan_id: plan_id,
            module_key,
            option_key,
        })
        .await?;
    }

    Ok(())
}
