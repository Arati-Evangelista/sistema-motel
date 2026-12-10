use serde::Serialize;

use crate::models::{AccessPlan, AccessPlanOption, User};

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionOption {
    pub key: &'static str,
    pub label: &'static str,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionModule {
    pub key: &'static str,
    pub label: &'static str,
    pub options: &'static [PermissionOption],
}

const MOTEL_OPTIONS: &[PermissionOption] = &[
    PermissionOption {
        key: "apartments",
        label: "Mapa de Apartamentos",
    },
    PermissionOption {
        key: "governance",
        label: "Governança",
    },
    PermissionOption {
        key: "room_types",
        label: "Tipos de quartos",
    },
    PermissionOption {
        key: "apartment_catalog",
        label: "Apartamentos",
    },
];

const SETTINGS_OPTIONS: &[PermissionOption] = &[
    PermissionOption {
        key: "users",
        label: "Usuários",
    },
    PermissionOption {
        key: "access_plans",
        label: "Planos de acesso",
    },
    PermissionOption {
        key: "system",
        label: "Dados da empresa",
    },
];

const STOCK_OPTIONS: &[PermissionOption] = &[
    PermissionOption {
        key: "dashboard",
        label: "Painel de estoque",
    },
    PermissionOption {
        key: "products",
        label: "Produtos",
    },
    PermissionOption {
        key: "categories",
        label: "Categorias",
    },
    PermissionOption {
        key: "movements",
        label: "Movimentações",
    },
    PermissionOption {
        key: "suppliers",
        label: "Fornecedores",
    },
];

const FINANCE_OPTIONS: &[PermissionOption] = &[
    PermissionOption {
        key: "cashflow",
        label: "Fluxo de caixa",
    },
    PermissionOption {
        key: "expenses",
        label: "Contas a pagar",
    },
    PermissionOption {
        key: "receivables",
        label: "Contas a receber",
    },
    PermissionOption {
        key: "categories",
        label: "Categorias",
    },
    PermissionOption {
        key: "reports",
        label: "Relatórios",
    },
];

pub const MODULES: &[PermissionModule] = &[
    PermissionModule {
        key: "motel",
        label: "Motel",
        options: MOTEL_OPTIONS,
    },
    PermissionModule {
        key: "stock",
        label: "Estoque",
        options: STOCK_OPTIONS,
    },
    PermissionModule {
        key: "finance",
        label: "Financeiro",
        options: FINANCE_OPTIONS,
    },
    PermissionModule {
        key: "settings",
        label: "Configurações",
        options: SETTINGS_OPTIONS,
    },
];

pub fn is_valid_option(key: &str) -> bool {
    MODULES.iter().any(|module| {
        module
            .options
            .iter()
            .any(|option| permission_key(module.key, option.key) == key)
    })
}

pub async fn can_access(user: &User, module_key: &str, option_key: &str) -> laravel::Result<bool> {
    let plan = AccessPlan::find_or_fail(user.access_plan_id).await?;
    if plan.is_admin {
        return Ok(true);
    }

    AccessPlanOption::query()
        .filter(
            AccessPlanOption::access_plan_id.eq(plan.id)
                & AccessPlanOption::module_key.eq(module_key)
                & AccessPlanOption::option_key.eq(option_key),
        )
        .exists()
        .await
}

pub async fn allowed_options(user: &User) -> laravel::Result<Vec<String>> {
    let plan = AccessPlan::find_or_fail(user.access_plan_id).await?;
    if plan.is_admin {
        return Ok(all_option_keys());
    }

    let options = AccessPlanOption::query()
        .filter(AccessPlanOption::access_plan_id.eq(plan.id))
        .get()
        .await?;

    Ok(options
        .into_iter()
        .map(|option| permission_key(&option.module_key, &option.option_key))
        .filter(|key| is_valid_option(key))
        .collect())
}

pub async fn can_assign_plan(actor: &User, target: &AccessPlan) -> laravel::Result<bool> {
    let actor_plan = AccessPlan::find_or_fail(actor.access_plan_id).await?;
    if actor_plan.is_admin {
        return Ok(true);
    }
    if target.is_admin {
        return Ok(false);
    }

    let actor_options = allowed_options(actor).await?;
    let target_options = AccessPlanOption::query()
        .filter(AccessPlanOption::access_plan_id.eq(target.id))
        .get()
        .await?;

    Ok(target_options
        .into_iter()
        .all(|option| actor_options.contains(&permission_key(&option.module_key, &option.option_key))))
}

pub fn all_option_keys() -> Vec<String> {
    MODULES
        .iter()
        .flat_map(|module| {
            module
                .options
                .iter()
                .map(|option| permission_key(module.key, option.key))
        })
        .collect()
}

pub fn permission_key(module_key: &str, option_key: &str) -> String {
    format!("{module_key}.{option_key}")
}
