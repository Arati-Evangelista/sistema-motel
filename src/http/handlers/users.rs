use laravel::auth::Authenticated;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::Serialize;
use std::collections::HashMap;

use crate::models::{AccessPlan, User};
use crate::support::access_control;

const PER_PAGE: u64 = 8;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UserRow {
    id: u64,
    name: String,
    email: String,
    access_plan_id: u64,
    access_plan_name: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AccessPlanSummary {
    id: u64,
    name: String,
    is_admin: bool,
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
pub struct UserFilters {
    search: Option<String>,
    #[default = 1]
    #[validate(min_value(1))]
    page: u32,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreUser {
    #[validate(
        required.message("Informe o nome."),
        max_length(255).message("O nome deve ter no máximo 255 caracteres."),
    )]
    name: String,
    #[transform(lowercase)]
    #[validate(
        required.message("Informe o e-mail."),
        regex(r"\A[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}\z").message("Informe um e-mail válido."),
        max_length(255).message("O e-mail deve ter no máximo 255 caracteres."),
        unique(User::email).message("Já existe um usuário com este e-mail."),
    )]
    email: String,
    #[validate(min_value(1).message("Selecione um plano de acesso válido."))]
    access_plan_id: u64,
    #[validate(
        required.message("Informe a senha."),
        password(min = 8).message("A senha deve ter no mínimo 8 caracteres."),
        confirmed.message("A confirmação da senha não confere."),
    )]
    password: Password,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateUser {
    #[validate(
        required.message("Informe o nome."),
        max_length(255).message("O nome deve ter no máximo 255 caracteres."),
    )]
    name: String,
    #[transform(lowercase)]
    #[validate(
        required.message("Informe o e-mail."),
        regex(r"\A[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}\z").message("Informe um e-mail válido."),
        max_length(255).message("O e-mail deve ter no máximo 255 caracteres."),
        unique(User::email, ignore = route("user")).message("Já existe um usuário com este e-mail."),
    )]
    email: String,
    #[validate(min_value(1).message("Selecione um plano de acesso válido."))]
    access_plan_id: u64,
    #[validate(
        password(min = 8).message("A senha deve ter no mínimo 8 caracteres."),
        confirmed.message("A confirmação da senha não confere."),
    )]
    password: Option<Password>,
}

pub async fn index(
    Authenticated(actor): Authenticated<User>,
    Query(filters): Query<UserFilters>,
) -> laravel::Result<Page> {
    let search = filters
        .search
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let page = User::query()
        .when_some(search, |query, search| {
            query.filter(User::name.contains(search) | User::email.contains(search))
        })
        .order_by(User::name)
        .order_by(User::id)
        .paginate(PER_PAGE)
        .page(u64::from(filters.page))
        .await?;
    let info = PageInfo {
        current_page: page.current_page(),
        last_page: page.last_page(),
        total: page.total(),
        per_page: page.per_page(),
    };
    let plans = AccessPlan::query()
        .order_by(AccessPlan::name)
        .order_by(AccessPlan::id)
        .get()
        .await?;
    let mut plan_names = HashMap::new();
    let mut assignable_plans = Vec::new();
    for plan in plans {
        plan_names.insert(plan.id, plan.name.clone());
        if access_control::can_assign_plan(&actor, &plan).await? {
            assignable_plans.push(AccessPlanSummary {
                id: plan.id,
                name: plan.name,
                is_admin: plan.is_admin,
            });
        }
    }
    let users = page
        .into_items()
        .into_iter()
        .map(|user| user_row(user, &plan_names))
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "Cadastros/Usuarios",
        props! {
            users => users,
            pagination => info,
            search => search.unwrap_or("").to_owned(),
            currentUserId => actor.id,
            accessPlans => assignable_plans,
        },
    ))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<StoreUser>,
) -> laravel::Result<Redirect> {
    let plan = AccessPlan::find(input.access_plan_id)
        .await?
        .ok_or_else(|| InvalidInput::new().with("access_plan_id", "Selecione um plano de acesso válido."))?;
    ensure_can_assign_plan(&actor, &plan).await?;

    create!(User {
        access_plan_id: plan.id,
        name: input.name,
        email: input.email,
        email_verified_at: laravel::now(),
        password: &input.password,
    })
    .await?;

    Ok(Redirect::to("/cadastros/usuarios").with("status", "Usuário cadastrado."))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    mut user: User,
    Valid(input): Valid<UpdateUser>,
) -> laravel::Result<Redirect> {
    let plan = AccessPlan::find(input.access_plan_id)
        .await?
        .ok_or_else(|| InvalidInput::new().with("access_plan_id", "Selecione um plano de acesso válido."))?;
    ensure_can_assign_plan(&actor, &plan).await?;
    ensure_admin_remains(&user, &plan).await?;

    if let Some(password) = &input.password {
        update!(user {
            name: input.name,
            email: input.email,
            access_plan_id: plan.id,
            password,
        })
        .await?;
    } else {
        update!(user {
            name: input.name,
            email: input.email,
            access_plan_id: plan.id,
        })
        .await?;
    }

    Ok(Redirect::to("/cadastros/usuarios").with("status", "Usuário atualizado."))
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, user: User) -> laravel::Result<Redirect> {
    if actor.id == user.id {
        return Err(InvalidInput::new()
            .with("user", "Você não pode excluir o próprio usuário.")
            .into());
    }

    let current_plan = AccessPlan::find_or_fail(user.access_plan_id).await?;
    if current_plan.is_admin && admin_user_count_except(user.id).await? == 0 {
        return Err(InvalidInput::new()
            .with("user", "Não é possível excluir o último usuário administrador.")
            .into());
    }

    user.delete().await?;

    Ok(Redirect::to("/cadastros/usuarios").with("status", "Usuário excluído."))
}

async fn ensure_can_assign_plan(actor: &User, plan: &AccessPlan) -> laravel::Result<()> {
    if !access_control::can_assign_plan(actor, plan).await? {
        return Err(InvalidInput::new()
            .with("access_plan_id", "Você não pode atribuir este plano de acesso.")
            .into());
    }

    Ok(())
}

async fn ensure_admin_remains(user: &User, next_plan: &AccessPlan) -> laravel::Result<()> {
    let current_plan = AccessPlan::find_or_fail(user.access_plan_id).await?;
    if current_plan.is_admin && !next_plan.is_admin && admin_user_count_except(user.id).await? == 0 {
        return Err(InvalidInput::new()
            .with(
                "access_plan_id",
                "Não é possível remover o acesso do último usuário administrador.",
            )
            .into());
    }

    Ok(())
}

async fn admin_user_count_except(user_id: u64) -> laravel::Result<u64> {
    let admin_plan_ids = AccessPlan::query()
        .filter(AccessPlan::is_admin.eq(true))
        .get()
        .await?
        .into_iter()
        .map(|plan| plan.id)
        .collect::<Vec<_>>();

    Ok(User::query()
        .filter(User::access_plan_id.is_in(&admin_plan_ids))
        .filter(User::id.ne(user_id))
        .count()
        .await?)
}

fn user_row(user: User, plan_names: &HashMap<u64, String>) -> UserRow {
    UserRow {
        id: user.id,
        name: user.name,
        email: user.email,
        access_plan_id: user.access_plan_id,
        access_plan_name: plan_names
            .get(&user.access_plan_id)
            .cloned()
            .unwrap_or_else(|| "Plano indisponível".to_owned()),
    }
}
