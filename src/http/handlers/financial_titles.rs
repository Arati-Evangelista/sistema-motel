use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};

use crate::actions::finance::{
    CreateTitleInput, SettleInstallmentInput, create_title_with_installments, ensure_company_id,
    ensure_default_categories, settle_installment, validate_category,
};
use crate::models::{
    CashRegister, CashRegisterStatus, CashflowTransaction, FinancialCategory, FinancialCategoryKind,
    FinancialInstallment, FinancialInstallmentStatus, FinancialTitle, FinancialTitleKind, PaymentMethod, Supplier,
    User,
};
use crate::support::local_time;

const PER_PAGE: u64 = 10;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SettlementRow {
    id: u64,
    amount: String,
    payment_method: String,
    date: String,
    paid_at: String,
    notes: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct InstallmentRow {
    id: u64,
    title_id: u64,
    number: i32,
    total_installments: i32,
    counterparty: String,
    description: String,
    document_number: Option<String>,
    category_id: u64,
    category_name: String,
    supplier_id: Option<u64>,
    original_amount: String,
    paid_amount: String,
    remaining_amount: String,
    due_date: String,
    status: String,
    overdue: bool,
    notes: Option<String>,
    settlements: Vec<SettlementRow>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TitleSummary {
    total_original: String,
    total_paid: String,
    total_open: String,
    total_overdue: String,
    count_open: usize,
    count_overdue: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CategoryOption {
    id: u64,
    name: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SupplierOption {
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
pub struct TitleFilters {
    pub search: Option<String>,
    pub status: Option<String>,
    pub category_id: Option<u64>,
    pub inicio: Option<String>,
    pub fim: Option<String>,
    #[default = 1]
    #[validate(min_value(1))]
    pub page: u32,
}

#[derive(Deserialize)]
pub struct TitleIdParam {
    pub id: u64,
}

#[derive(Deserialize)]
pub struct InstallmentIdParam {
    pub id: u64,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreFinancialTitle {
    #[validate(
        required.message("Selecione uma categoria."),
        min_value(1).message("Selecione uma categoria válida.")
    )]
    pub financial_category_id: u64,
    pub supplier_id: Option<u64>,
    #[validate(
        required.message("Informe o fornecedor ou cliente."),
        max_length(255).message("Máximo de 255 caracteres.")
    )]
    pub contraparte: String,
    #[validate(
        required.message("Informe a descrição."),
        max_length(255).message("A descrição deve ter no máximo 255 caracteres.")
    )]
    pub descricao: String,
    #[validate(max_length(80).message("O número do documento deve ter no máximo 80 caracteres."))]
    pub numero_documento: Option<String>,
    #[validate(
        required.message("Informe o valor total."),
        min_value(0).message("O valor não pode ser negativo.")
    )]
    pub valor_total: Decimal,
    #[serde(default = "default_installments")]
    #[validate(
        min_value(1).message("Informe ao menos 1 parcela."),
        max_value(120).message("O máximo permitido é 120 parcelas.")
    )]
    pub quantidade_parcelas: i32,
    #[validate(required.message("Informe a data do primeiro vencimento."))]
    pub primeiro_vencimento: Date,
    pub observacoes: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateFinancialTitle {
    #[validate(
        required.message("Selecione uma categoria."),
        min_value(1).message("Selecione uma categoria válida.")
    )]
    pub financial_category_id: u64,
    pub supplier_id: Option<u64>,
    #[validate(
        required.message("Informe o fornecedor ou cliente."),
        max_length(255).message("Máximo de 255 caracteres.")
    )]
    pub contraparte: String,
    #[validate(
        required.message("Informe a descrição."),
        max_length(255).message("A descrição deve ter no máximo 255 caracteres.")
    )]
    pub descricao: String,
    #[validate(max_length(80).message("O número do documento deve ter no máximo 80 caracteres."))]
    pub numero_documento: Option<String>,
    pub data_vencimento: Option<Date>,
    pub valor_original: Option<Decimal>,
    pub status: Option<FinancialInstallmentStatus>,
    pub observacoes: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SettleInstallmentForm {
    #[validate(
        required.message("Informe o valor da baixa."),
        min_value(0).message("O valor não pode ser negativo.")
    )]
    pub valor: Decimal,
    #[validate(required.message("Selecione a forma de pagamento."))]
    pub forma_pagamento: PaymentMethod,
    #[validate(required.message("Informe a data da baixa."))]
    pub data_pagamento: Date,
    #[serde(default)]
    pub movimentar_caixa_aberto: bool,
    pub observacoes: Option<String>,
}

pub async fn render_index(
    user: &User,
    filters: TitleFilters,
    kind: FinancialTitleKind,
    component: &'static str,
) -> laravel::Result<Page> {
    let company_id = ensure_company_id(user).await?;
    ensure_default_categories(company_id).await?;

    let category_kind = required_category_kind(kind);
    let categories = FinancialCategory::query()
        .filter(
            FinancialCategory::company_id.eq(company_id)
                & FinancialCategory::tipo.eq(category_kind)
                & FinancialCategory::ativo.eq(true),
        )
        .order_by(FinancialCategory::nome)
        .get()
        .await?;
    let all_categories = FinancialCategory::query()
        .filter(FinancialCategory::company_id.eq(company_id))
        .get()
        .await?;
    let category_names = all_categories
        .into_iter()
        .map(|item| (item.id, item.nome))
        .collect::<HashMap<_, _>>();

    let suppliers = if kind == FinancialTitleKind::Pagar {
        Supplier::query()
            .filter(Supplier::ativo.eq(true))
            .order_by(Supplier::nome)
            .get()
            .await?
            .into_iter()
            .map(|item| SupplierOption {
                id: item.id,
                name: item.nome,
            })
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };

    let titles = FinancialTitle::query()
        .filter(FinancialTitle::company_id.eq(company_id) & FinancialTitle::tipo.eq(kind))
        .get()
        .await?;
    let titles_by_id = titles
        .into_iter()
        .map(|title| (title.id, title))
        .collect::<HashMap<_, _>>();

    let installments = FinancialInstallment::query()
        .filter(FinancialInstallment::company_id.eq(company_id))
        .order_by(FinancialInstallment::data_vencimento)
        .order_by(FinancialInstallment::id)
        .get()
        .await?;

    let transactions = CashflowTransaction::query()
        .filter(
            CashflowTransaction::company_id.eq(company_id)
                & CashflowTransaction::financial_installment_id.is_not_null(),
        )
        .order_by(CashflowTransaction::data_competencia.desc())
        .order_by(CashflowTransaction::id.desc())
        .get()
        .await?;
    let mut settlements_by_installment: HashMap<u64, Vec<SettlementRow>> = HashMap::new();
    for tx in transactions {
        if let Some(inst_id) = tx.financial_installment_id {
            settlements_by_installment
                .entry(inst_id)
                .or_default()
                .push(SettlementRow {
                    id: tx.id,
                    amount: tx.valor.round(2).to_string(),
                    payment_method: payment_method_label(tx.forma_pagamento).to_owned(),
                    date: tx.data_competencia.to_string(),
                    paid_at: tx
                        .pago_em
                        .as_ref()
                        .map(local_time::format_input)
                        .unwrap_or_else(|| tx.data_competencia.to_string()),
                    notes: tx.observacoes,
                });
        }
    }

    let today = laravel::time::today();
    let search_term = filters
        .search
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_lowercase);
    let status_filter = filters
        .status
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let start_date = parse_optional_date(filters.inicio.as_deref())?;
    let end_date = parse_optional_date(filters.fim.as_deref())?;

    let mut filtered_rows = Vec::new();
    let mut total_original = Decimal::from(0);
    let mut total_paid = Decimal::from(0);
    let mut total_open = Decimal::from(0);
    let mut total_overdue = Decimal::from(0);
    let mut count_open = 0usize;
    let mut count_overdue = 0usize;

    for inst in installments {
        let Some(title) = titles_by_id.get(&inst.financial_title_id) else {
            continue;
        };

        let remaining = (inst.valor_original.clone() - inst.valor_pago.clone()).round(2);
        let is_open = matches!(
            inst.status,
            FinancialInstallmentStatus::Pendente | FinancialInstallmentStatus::Parcial
        );
        let overdue = is_open && inst.data_vencimento < today;

        if let Some(category_id) = filters.category_id
            && title.financial_category_id != category_id
        {
            continue;
        }
        if let Some(ref start) = start_date
            && inst.data_vencimento < *start
        {
            continue;
        }
        if let Some(ref end) = end_date
            && inst.data_vencimento > *end
        {
            continue;
        }
        if let Some(status) = status_filter {
            let matches_status = match status {
                "pendente" => inst.status == FinancialInstallmentStatus::Pendente,
                "parcial" => inst.status == FinancialInstallmentStatus::Parcial,
                "pago" => inst.status == FinancialInstallmentStatus::Pago,
                "cancelado" => inst.status == FinancialInstallmentStatus::Cancelado,
                "em_aberto" => is_open,
                "vencido" => overdue,
                _ => true,
            };
            if !matches_status {
                continue;
            }
        }
        let category_name = category_names
            .get(&title.financial_category_id)
            .cloned()
            .unwrap_or_else(|| "Categoria".to_owned());

        if let Some(ref term) = search_term {
            let doc = title.numero_documento.as_deref().unwrap_or("");
            let matches_text = title.contraparte.to_lowercase().contains(term)
                || title.descricao.to_lowercase().contains(term)
                || category_name.to_lowercase().contains(term)
                || doc.to_lowercase().contains(term);
            if !matches_text {
                continue;
            }
        }

        if inst.status != FinancialInstallmentStatus::Cancelado {
            total_original = (total_original + inst.valor_original.clone()).round(2);
            total_paid = (total_paid + inst.valor_pago.clone()).round(2);
            if is_open {
                total_open = (total_open + remaining.clone()).round(2);
                count_open += 1;
            }
            if overdue {
                total_overdue = (total_overdue + remaining.clone()).round(2);
                count_overdue += 1;
            }
        }

        filtered_rows.push(InstallmentRow {
            id: inst.id,
            title_id: title.id,
            number: inst.numero_parcela,
            total_installments: inst.total_parcelas,
            counterparty: title.contraparte.clone(),
            description: title.descricao.clone(),
            document_number: title.numero_documento.clone(),
            category_id: title.financial_category_id,
            category_name,
            supplier_id: title.supplier_id,
            original_amount: inst.valor_original.round(2).to_string(),
            paid_amount: inst.valor_pago.round(2).to_string(),
            remaining_amount: remaining.to_string(),
            due_date: inst.data_vencimento.to_string(),
            status: status_key(inst.status).to_owned(),
            overdue,
            notes: title.observacoes.clone(),
            settlements: settlements_by_installment.remove(&inst.id).unwrap_or_default(),
        });
    }

    let total_rows = filtered_rows.len() as u64;
    let last_page = (total_rows.div_ceil(PER_PAGE)).max(1);
    let current_page = u64::from(filters.page).min(last_page);
    let offset = ((current_page - 1) * PER_PAGE) as usize;
    let items = filtered_rows
        .into_iter()
        .skip(offset)
        .take(PER_PAGE as usize)
        .collect::<Vec<_>>();

    let has_open_register = CashRegister::query()
        .filter(CashRegister::company_id.eq(company_id) & CashRegister::status.eq(CashRegisterStatus::Aberto))
        .exists()
        .await?;

    let category_options = categories
        .into_iter()
        .map(|item| CategoryOption {
            id: item.id,
            name: item.nome,
        })
        .collect::<Vec<_>>();

    Ok(inertia::render(
        component,
        props! {
            installments => items,
            pagination => PageInfo {
                current_page,
                last_page,
                total: total_rows,
                per_page: PER_PAGE,
            },
            summary => TitleSummary {
                total_original: total_original.to_string(),
                total_paid: total_paid.to_string(),
                total_open: total_open.to_string(),
                total_overdue: total_overdue.to_string(),
                count_open,
                count_overdue,
            },
            categories => category_options,
            suppliers => suppliers,
            hasOpenRegister => has_open_register,
            today => today.to_string(),
            filters => serde_json::json!({
                "search": filters.search.unwrap_or_default(),
                "status": filters.status.unwrap_or_default(),
                "categoryId": filters.category_id.map(|id| id.to_string()).unwrap_or_default(),
                "inicio": filters.inicio.unwrap_or_default(),
                "fim": filters.fim.unwrap_or_default(),
            }),
        },
    ))
}

pub async fn store_title(
    user: &User,
    input: StoreFinancialTitle,
    kind: FinancialTitleKind,
    redirect_to: &'static str,
    success_message: &'static str,
) -> laravel::Result<Redirect> {
    let company_id = ensure_company_id(user).await?;
    let category_id = validate_category(
        Some(input.financial_category_id),
        company_id,
        required_category_kind(kind),
    )
    .await?
    .ok_or_else(|| InvalidInput::new().with("financial_category_id", "Selecione uma categoria válida."))?;

    let user_id = user.id;
    laravel::db::transaction(async move |_| {
        create_title_with_installments(CreateTitleInput {
            company_id,
            user_id,
            financial_category_id: category_id,
            supplier_id: input.supplier_id,
            stock_movement_id: None,
            tipo: kind,
            contraparte: input.contraparte,
            descricao: input.descricao,
            numero_documento: input.numero_documento,
            valor_total: input.valor_total,
            quantidade_parcelas: input.quantidade_parcelas,
            primeiro_vencimento: input.primeiro_vencimento,
            observacoes: input.observacoes,
        })
        .await?;
        Ok(())
    })
    .await?;

    Ok(Redirect::to(redirect_to).with("status", success_message))
}

pub async fn update_installment(
    user: &User,
    installment_id: u64,
    input: UpdateFinancialTitle,
    kind: FinancialTitleKind,
    redirect_to: &'static str,
    success_message: &'static str,
) -> laravel::Result<Redirect> {
    let company_id = ensure_company_id(user).await?;
    let category_id = validate_category(
        Some(input.financial_category_id),
        company_id,
        required_category_kind(kind),
    )
    .await?
    .ok_or_else(|| InvalidInput::new().with("financial_category_id", "Selecione uma categoria válida."))?;

    laravel::db::transaction(async move |_| {
        let mut installment = FinancialInstallment::query()
            .filter(FinancialInstallment::id.eq(installment_id) & FinancialInstallment::company_id.eq(company_id))
            .lock_for_update()
            .first()
            .await?
            .ok_or_else(|| InvalidInput::new().with("parcela", "Parcela não encontrada."))?;

        let mut title = FinancialTitle::query()
            .filter(
                FinancialTitle::id.eq(installment.financial_title_id)
                    & FinancialTitle::company_id.eq(company_id)
                    & FinancialTitle::tipo.eq(kind),
            )
            .lock_for_update()
            .first()
            .await?
            .ok_or_else(|| InvalidInput::new().with("parcela", "Título financeiro não encontrado."))?;

        if let Some(new_amount) = input.valor_original.clone() {
            let new_amount = new_amount.round(2);
            if new_amount <= Decimal::from(0) {
                return Err(InvalidInput::new()
                    .with("valor_original", "O valor deve ser maior que zero.")
                    .into());
            }
            if new_amount < installment.valor_pago {
                return Err(InvalidInput::new()
                    .with(
                        "valor_original",
                        "O valor da parcela não pode ser menor que o valor já baixado.",
                    )
                    .into());
            }
            let next_status = if installment.status == FinancialInstallmentStatus::Cancelado {
                FinancialInstallmentStatus::Cancelado
            } else if installment.valor_pago >= new_amount {
                FinancialInstallmentStatus::Pago
            } else if installment.valor_pago > Decimal::from(0) {
                FinancialInstallmentStatus::Parcial
            } else {
                FinancialInstallmentStatus::Pendente
            };
            update!(installment {
                valor_original: new_amount,
                status: next_status,
            })
            .await?;
        }

        if let Some(due_date) = input.data_vencimento {
            update!(installment {
                data_vencimento: due_date,
            })
            .await?;
        }

        if let Some(status) = input.status {
            if status == FinancialInstallmentStatus::Cancelado && installment.valor_pago > Decimal::from(0) {
                return Err(InvalidInput::new()
                    .with("status", "Não é possível cancelar uma parcela que já possui baixa.")
                    .into());
            }
            if status == FinancialInstallmentStatus::Cancelado
                || (status == FinancialInstallmentStatus::Pendente
                    && installment.status == FinancialInstallmentStatus::Cancelado)
            {
                update!(installment { status }).await?;
            }
        }

        update!(title {
            financial_category_id: category_id,
            supplier_id: input.supplier_id,
            contraparte: input.contraparte,
            descricao: input.descricao,
            numero_documento: input.numero_documento,
            observacoes: input.observacoes,
        })
        .await?;

        Ok(())
    })
    .await?;

    Ok(Redirect::to(redirect_to).with("status", success_message))
}

pub async fn destroy_installment(
    user: &User,
    installment_id: u64,
    kind: FinancialTitleKind,
    redirect_to: &'static str,
    success_message: &'static str,
) -> laravel::Result<Redirect> {
    let company_id = ensure_company_id(user).await?;

    laravel::db::transaction(async move |_| {
        let installment = FinancialInstallment::query()
            .filter(FinancialInstallment::id.eq(installment_id) & FinancialInstallment::company_id.eq(company_id))
            .lock_for_update()
            .first()
            .await?
            .ok_or_else(|| InvalidInput::new().with("parcela", "Parcela não encontrada."))?;

        let title = FinancialTitle::query()
            .filter(
                FinancialTitle::id.eq(installment.financial_title_id)
                    & FinancialTitle::company_id.eq(company_id)
                    & FinancialTitle::tipo.eq(kind),
            )
            .first()
            .await?
            .ok_or_else(|| InvalidInput::new().with("parcela", "Título financeiro não encontrado."))?;

        if installment.valor_pago > Decimal::from(0) {
            return Err(InvalidInput::new()
                .with(
                    "parcela",
                    "Não é possível excluir uma parcela que já possui pagamentos/recebimentos registrados.",
                )
                .into());
        }

        let sibling_count = FinancialInstallment::query()
            .filter(FinancialInstallment::financial_title_id.eq(title.id))
            .count()
            .await?;

        installment.delete().await?;
        if sibling_count <= 1 {
            title.delete().await?;
        }

        Ok(())
    })
    .await?;

    Ok(Redirect::to(redirect_to).with("status", success_message))
}

pub async fn settle(
    user: &User,
    installment_id: u64,
    input: SettleInstallmentForm,
    kind: FinancialTitleKind,
    redirect_to: &'static str,
    success_message: &'static str,
) -> laravel::Result<Redirect> {
    let company_id = ensure_company_id(user).await?;
    let user_id = user.id;

    laravel::db::transaction(async move |_| {
        settle_installment(SettleInstallmentInput {
            company_id,
            user_id,
            installment_id,
            expected_kind: kind,
            valor: input.valor,
            forma_pagamento: input.forma_pagamento,
            data_pagamento: input.data_pagamento,
            movimentar_caixa_aberto: input.movimentar_caixa_aberto,
            observacoes: input.observacoes,
        })
        .await?;
        Ok(())
    })
    .await?;

    Ok(Redirect::to(redirect_to).with("status", success_message))
}

fn required_category_kind(kind: FinancialTitleKind) -> FinancialCategoryKind {
    match kind {
        FinancialTitleKind::Pagar => FinancialCategoryKind::Despesa,
        FinancialTitleKind::Receber => FinancialCategoryKind::Receita,
    }
}

fn status_key(status: FinancialInstallmentStatus) -> &'static str {
    match status {
        FinancialInstallmentStatus::Pendente => "pendente",
        FinancialInstallmentStatus::Parcial => "parcial",
        FinancialInstallmentStatus::Pago => "pago",
        FinancialInstallmentStatus::Cancelado => "cancelado",
    }
}

fn payment_method_label(method: PaymentMethod) -> &'static str {
    match method {
        PaymentMethod::Pix => "Pix",
        PaymentMethod::Credito => "Crédito",
        PaymentMethod::Debito => "Débito",
        PaymentMethod::Dinheiro => "Dinheiro",
        PaymentMethod::Transferencia => "Transferência",
    }
}

fn parse_optional_date(value: Option<&str>) -> laravel::Result<Option<Date>> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    value
        .parse()
        .map(Some)
        .map_err(|_| InvalidInput::new().with("data", "Informe uma data válida.").into())
}

fn default_installments() -> i32 {
    1
}
