use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};

use crate::actions::finance::{
    apply_register_totals, ensure_company_id, ensure_default_categories, open_register_for_update,
    reverse_register_totals, validate_category,
};
use crate::models::{
    CashRegister, CashRegisterStatus, CashflowOrigin, CashflowTransaction, CashflowTransactionKind, Company,
    FinancialCategory, FinancialCategoryKind, FinancialInstallment, FinancialInstallmentStatus, FinancialTitle,
    FinancialTitleKind, PaymentMethod, User,
};
use crate::support::local_time;

const PER_PAGE: u64 = 12;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CashRegisterView {
    id: u64,
    operator: String,
    opened_at: String,
    initial_balance: String,
    expected_cash: String,
    total_entries: String,
    total_exits: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Kpis {
    total_receitas: String,
    total_despesas: String,
    saldo_liquido: String,
    a_receber_periodo: String,
    a_pagar_periodo: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PaymentSummaryRow {
    forma_pagamento: String,
    label: String,
    entradas: String,
    saidas: String,
    saldo: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CategorySummaryRow {
    category_id: Option<u64>,
    category_name: String,
    kind: String,
    total: String,
    count: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CategoryOption {
    id: u64,
    nome: String,
    tipo: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MovementRow {
    id: u64,
    kind: String,
    origin: String,
    origin_key: String,
    description: String,
    category: String,
    payment_method: String,
    payment_method_key: String,
    amount: String,
    occurred_at: String,
    notes: Option<String>,
    can_delete: bool,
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
pub struct CashflowFilters {
    search: Option<String>,
    kind: Option<String>,
    category_id: Option<u64>,
    forma_pagamento: Option<String>,
    inicio: Option<String>,
    fim: Option<String>,
    #[default = 1]
    #[validate(min_value(1))]
    page: u32,
}

#[derive(Deserialize)]
pub struct IdParam {
    id: u64,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, Enum)]
#[serde(rename_all = "snake_case")]
enum ManualMovementKind {
    Sangria,
    Suprimento,
    ReceitaAvulsa,
    DespesaAvulsa,
}

#[laravel::input]
#[validate(authenticated)]
pub struct OpenCashRegister {
    #[validate(
        required.message("Informe o saldo inicial."),
        min_value(0).message("O saldo não pode ser negativo.")
    )]
    saldo_inicial: Decimal,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CloseCashRegister {
    #[validate(
        required.message("Informe o valor contado."),
        min_value(0).message("O saldo contado não pode ser negativo.")
    )]
    saldo_informado_dinheiro: Decimal,
    observacoes_fechamento: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreCashMovement {
    #[validate(required.message("Selecione o tipo de movimentação."))]
    tipo: ManualMovementKind,
    financial_category_id: Option<u64>,
    #[validate(
        required.message("Informe a descrição."),
        max_length(255).message("A descrição deve ter no máximo 255 caracteres.")
    )]
    descricao: String,
    #[validate(
        required.message("Informe o valor."),
        min_value(0).message("O valor não pode ser negativo.")
    )]
    valor: Decimal,
    #[validate(required.message("Selecione a forma de pagamento."))]
    forma_pagamento: PaymentMethod,
    #[validate(required.message("Informe a data de competência."))]
    data_competencia: Date,
    #[serde(default = "default_true")]
    movimentar_caixa_aberto: bool,
    observacoes: Option<String>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<CashflowFilters>,
) -> laravel::Result<Page> {
    let company_id = ensure_company_id(&user).await?;
    ensure_default_categories(company_id).await?;

    let today = laravel::time::today();
    let default_start = today.first_of_month();
    let inicio = parse_filter_date(filters.inicio.as_deref(), default_start, "inicio")?;
    let fim = parse_filter_date(filters.fim.as_deref(), today, "fim")?;
    if fim < inicio {
        return Err(InvalidInput::new()
            .with("fim", "A data final deve ser igual ou posterior à data inicial.")
            .into());
    }

    let cash_register = CashRegister::query()
        .filter(CashRegister::company_id.eq(company_id) & CashRegister::status.eq(CashRegisterStatus::Aberto))
        .first()
        .await?;
    let cash_register = if let Some(register) = cash_register {
        let operator = User::find(register.opened_by).await?;
        Some(CashRegisterView {
            id: register.id,
            operator: operator.map(|operator| operator.name).unwrap_or_default(),
            opened_at: local_time::format_input(&register.aberto_em),
            initial_balance: register.saldo_inicial.round(2).to_string(),
            expected_cash: register.saldo_esperado_dinheiro.round(2).to_string(),
            total_entries: register.total_entradas_sistema.round(2).to_string(),
            total_exits: register.total_saidas_sistema.round(2).to_string(),
        })
    } else {
        None
    };

    let categories = FinancialCategory::query()
        .filter(FinancialCategory::company_id.eq(company_id))
        .order_by(FinancialCategory::tipo)
        .order_by(FinancialCategory::nome)
        .get()
        .await?;
    let category_names = categories
        .iter()
        .map(|category| (category.id, category.nome.clone()))
        .collect::<HashMap<_, _>>();
    let category_options = categories
        .iter()
        .filter(|category| category.ativo)
        .map(|category| CategoryOption {
            id: category.id,
            nome: category.nome.clone(),
            tipo: category_kind_label(category.tipo).to_owned(),
        })
        .collect::<Vec<_>>();

    let period_transactions = CashflowTransaction::query()
        .filter(
            CashflowTransaction::company_id.eq(company_id)
                & CashflowTransaction::data_competencia.ge(inicio)
                & CashflowTransaction::data_competencia.le(fim),
        )
        .order_by(CashflowTransaction::data_competencia.desc())
        .order_by(CashflowTransaction::id.desc())
        .get()
        .await?;

    let search_term = filters
        .search
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_lowercase);
    let kind_filter = filters.kind.as_deref().map(str::trim).filter(|value| !value.is_empty());
    let payment_filter = filters
        .forma_pagamento
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());

    let mut total_receitas = Decimal::from(0);
    let mut total_despesas = Decimal::from(0);
    let mut by_payment: HashMap<PaymentMethod, (Decimal, Decimal)> = HashMap::new();
    let mut by_category: HashMap<(Option<u64>, CashflowTransactionKind), (Decimal, usize)> = HashMap::new();
    let mut filtered_rows = Vec::new();

    for tx in period_transactions {
        match tx.tipo {
            CashflowTransactionKind::Entrada => {
                total_receitas = (total_receitas + tx.valor.clone()).round(2);
                let entry = by_payment
                    .entry(tx.forma_pagamento)
                    .or_insert_with(|| (Decimal::from(0), Decimal::from(0)));
                entry.0 = (entry.0.clone() + tx.valor.clone()).round(2);
            }
            CashflowTransactionKind::Saida => {
                total_despesas = (total_despesas + tx.valor.clone()).round(2);
                let entry = by_payment
                    .entry(tx.forma_pagamento)
                    .or_insert_with(|| (Decimal::from(0), Decimal::from(0)));
                entry.1 = (entry.1.clone() + tx.valor.clone()).round(2);
            }
        }

        let cat_entry = by_category
            .entry((tx.financial_category_id, tx.tipo))
            .or_insert_with(|| (Decimal::from(0), 0));
        cat_entry.0 = (cat_entry.0.clone() + tx.valor.clone()).round(2);
        cat_entry.1 += 1;

        if let Some(kind) = kind_filter {
            let expected = match kind {
                "entrada" => Some(CashflowTransactionKind::Entrada),
                "saida" => Some(CashflowTransactionKind::Saida),
                _ => None,
            };
            if let Some(expected) = expected
                && tx.tipo != expected
            {
                continue;
            }
        }
        if let Some(cat_id) = filters.category_id
            && tx.financial_category_id != Some(cat_id)
        {
            continue;
        }
        if let Some(method) = payment_filter
            && payment_method_key(tx.forma_pagamento) != method
        {
            continue;
        }
        let category_name = tx
            .financial_category_id
            .and_then(|id| category_names.get(&id).cloned())
            .unwrap_or_else(|| "Sem categoria".to_owned());
        if let Some(ref term) = search_term {
            let matches = tx.descricao.to_lowercase().contains(term)
                || category_name.to_lowercase().contains(term)
                || transaction_origin_label(tx.origem).to_lowercase().contains(term);
            if !matches {
                continue;
            }
        }

        let can_delete = matches!(
            tx.origem,
            CashflowOrigin::Sangria
                | CashflowOrigin::Suprimento
                | CashflowOrigin::ReceitaAvulsa
                | CashflowOrigin::DespesaAvulsa
        );
        filtered_rows.push(MovementRow {
            id: tx.id,
            kind: transaction_kind_key(tx.tipo).to_owned(),
            origin: transaction_origin_label(tx.origem).to_owned(),
            origin_key: transaction_origin_key(tx.origem).to_owned(),
            description: tx.descricao,
            category: category_name,
            payment_method: payment_method_label(tx.forma_pagamento).to_owned(),
            payment_method_key: payment_method_key(tx.forma_pagamento).to_owned(),
            amount: tx.valor.round(2).to_string(),
            occurred_at: tx.data_competencia.to_string(),
            notes: tx.observacoes,
            can_delete,
        });
    }

    let (a_receber_periodo, a_pagar_periodo) = open_titles_in_period(company_id, &inicio, &fim).await?;
    let saldo_liquido = (total_receitas.clone() - total_despesas.clone()).round(2);

    let mut payment_summary = [
        PaymentMethod::Dinheiro,
        PaymentMethod::Pix,
        PaymentMethod::Debito,
        PaymentMethod::Credito,
        PaymentMethod::Transferencia,
    ]
    .into_iter()
    .filter_map(|method| {
        let (entradas, saidas) = by_payment.get(&method)?;
        let saldo = (entradas.clone() - saidas.clone()).round(2);
        Some(PaymentSummaryRow {
            forma_pagamento: payment_method_key(method).to_owned(),
            label: payment_method_label(method).to_owned(),
            entradas: entradas.to_string(),
            saidas: saidas.to_string(),
            saldo: saldo.to_string(),
        })
    })
    .collect::<Vec<_>>();
    payment_summary.sort_by(|a, b| a.label.cmp(&b.label));

    let mut category_summary = by_category
        .into_iter()
        .map(|((cat_id, kind), (total, count))| CategorySummaryRow {
            category_id: cat_id,
            category_name: cat_id
                .and_then(|id| category_names.get(&id).cloned())
                .unwrap_or_else(|| "Sem categoria".to_owned()),
            kind: transaction_kind_key(kind).to_owned(),
            total: total.to_string(),
            count,
        })
        .collect::<Vec<_>>();
    category_summary.sort_by(|a, b| a.kind.cmp(&b.kind).then_with(|| a.category_name.cmp(&b.category_name)));

    let total_rows = filtered_rows.len() as u64;
    let last_page = (total_rows.div_ceil(PER_PAGE)).max(1);
    let current_page = u64::from(filters.page).min(last_page);
    let offset = ((current_page - 1) * PER_PAGE) as usize;
    let movements = filtered_rows
        .into_iter()
        .skip(offset)
        .take(PER_PAGE as usize)
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "Financeiro/FluxoCaixa",
        props! {
            cashRegister => cash_register,
            kpis => Kpis {
                total_receitas: total_receitas.to_string(),
                total_despesas: total_despesas.to_string(),
                saldo_liquido: saldo_liquido.to_string(),
                a_receber_periodo: a_receber_periodo.to_string(),
                a_pagar_periodo: a_pagar_periodo.to_string(),
            },
            paymentSummary => payment_summary,
            categorySummary => category_summary,
            movements => movements,
            pagination => PageInfo {
                current_page,
                last_page,
                total: total_rows,
                per_page: PER_PAGE,
            },
            categories => category_options,
            today => today.to_string(),
            filters => serde_json::json!({
                "search": filters.search.unwrap_or_default(),
                "kind": filters.kind.unwrap_or_default(),
                "categoryId": filters.category_id.map(|id| id.to_string()).unwrap_or_default(),
                "formaPagamento": filters.forma_pagamento.unwrap_or_default(),
                "inicio": inicio.to_string(),
                "fim": fim.to_string(),
            }),
        },
    ))
}

pub async fn open(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<OpenCashRegister>,
) -> laravel::Result<Redirect> {
    let company_id = ensure_company_id(&user).await?;

    laravel::db::transaction(async move |_| {
        Company::query()
            .lock_for_update()
            .find(company_id)
            .await?
            .ok_or_else(|| InvalidInput::new().with("company_id", "Empresa não encontrada."))?;
        if CashRegister::query()
            .filter(CashRegister::company_id.eq(company_id) & CashRegister::status.eq(CashRegisterStatus::Aberto))
            .exists()
            .await?
        {
            return Err(InvalidInput::new()
                .with("caixa", "Já existe um turno de caixa aberto para esta empresa.")
                .into());
        }

        create!(CashRegister {
            company_id,
            opened_by: user.id,
            status: CashRegisterStatus::Aberto,
            aberto_em: laravel::now(),
            saldo_inicial: input.saldo_inicial.clone().round(2),
            saldo_esperado_dinheiro: input.saldo_inicial.round(2),
        })
        .await?;
        Ok(())
    })
    .await?;

    Ok(Redirect::to("/financeiro").with("status", "Turno de caixa aberto."))
}

pub async fn close(
    Authenticated(user): Authenticated<User>,
    Params(params): Params<IdParam>,
    Valid(input): Valid<CloseCashRegister>,
) -> laravel::Result<Redirect> {
    let company_id = ensure_company_id(&user).await?;

    laravel::db::transaction(async move |_| {
        let mut register = CashRegister::query()
            .filter(
                CashRegister::id.eq(params.id)
                    & CashRegister::company_id.eq(company_id)
                    & CashRegister::status.eq(CashRegisterStatus::Aberto),
            )
            .lock_for_update()
            .first()
            .await?
            .ok_or_else(|| InvalidInput::new().with("caixa", "Turno aberto não encontrado."))?;
        let counted = input.saldo_informado_dinheiro.round(2);
        let difference = (counted.clone() - register.saldo_esperado_dinheiro.clone()).round(2);
        update!(register {
            status: CashRegisterStatus::Fechado,
            closed_by: Some(user.id),
            fechado_em: Some(laravel::now()),
            saldo_informado_dinheiro: Some(counted),
            diferenca_caixa: Some(difference),
            observacoes_fechamento: input.observacoes_fechamento,
        })
        .await?;
        Ok(())
    })
    .await?;

    Ok(Redirect::to("/financeiro").with("status", "Caixa fechado."))
}

pub async fn store_movement(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreCashMovement>,
) -> laravel::Result<Redirect> {
    let company_id = ensure_company_id(&user).await?;
    if input.valor <= Decimal::from(0) {
        return Err(InvalidInput::new()
            .with("valor", "O valor deve ser maior que zero.")
            .into());
    }

    let (kind, origin, required_category_kind) = match input.tipo {
        ManualMovementKind::Sangria => (
            CashflowTransactionKind::Saida,
            CashflowOrigin::Sangria,
            FinancialCategoryKind::Despesa,
        ),
        ManualMovementKind::Suprimento => (
            CashflowTransactionKind::Entrada,
            CashflowOrigin::Suprimento,
            FinancialCategoryKind::Receita,
        ),
        ManualMovementKind::ReceitaAvulsa => (
            CashflowTransactionKind::Entrada,
            CashflowOrigin::ReceitaAvulsa,
            FinancialCategoryKind::Receita,
        ),
        ManualMovementKind::DespesaAvulsa => (
            CashflowTransactionKind::Saida,
            CashflowOrigin::DespesaAvulsa,
            FinancialCategoryKind::Despesa,
        ),
    };
    let category_id = validate_category(input.financial_category_id, company_id, required_category_kind).await?;

    laravel::db::transaction(async move |_| {
        let mut register = if input.movimentar_caixa_aberto {
            open_register_for_update(company_id).await?
        } else {
            None
        };
        let register_id = register.as_ref().map(|cash_register| cash_register.id);
        if let Some(cash_register) = register.as_mut() {
            apply_register_totals(cash_register, kind, input.forma_pagamento, input.valor.clone().round(2)).await?;
        }
        create!(CashflowTransaction {
            company_id,
            cash_register_id: register_id,
            financial_category_id: category_id,
            user_id: user.id,
            tipo: kind,
            origem: origin,
            descricao: input.descricao,
            forma_pagamento: input.forma_pagamento,
            valor: input.valor.round(2),
            data_competencia: input.data_competencia,
            pago_em: Some(laravel::now()),
            observacoes: input.observacoes,
        })
        .await?;
        Ok(())
    })
    .await?;

    Ok(Redirect::to("/financeiro").with("status", "Movimentação registrada no fluxo de caixa."))
}

pub async fn destroy_movement(
    Authenticated(user): Authenticated<User>,
    Params(params): Params<IdParam>,
) -> laravel::Result<Redirect> {
    let company_id = ensure_company_id(&user).await?;

    laravel::db::transaction(async move |_| {
        let tx = CashflowTransaction::query()
            .filter(CashflowTransaction::id.eq(params.id) & CashflowTransaction::company_id.eq(company_id))
            .lock_for_update()
            .first()
            .await?
            .ok_or_else(|| InvalidInput::new().with("lancamento", "Lançamento não encontrado."))?;

        let is_manual = matches!(
            tx.origem,
            CashflowOrigin::Sangria
                | CashflowOrigin::Suprimento
                | CashflowOrigin::ReceitaAvulsa
                | CashflowOrigin::DespesaAvulsa
        );
        if !is_manual {
            return Err(InvalidInput::new()
                .with(
                    "lancamento",
                    "Apenas lançamentos avulsos, sangrias e suprimentos podem ser excluídos diretamente.",
                )
                .into());
        }

        if let Some(register_id) = tx.cash_register_id
            && let Some(mut register) = CashRegister::query()
                .filter(
                    CashRegister::id.eq(register_id)
                        & CashRegister::company_id.eq(company_id)
                        & CashRegister::status.eq(CashRegisterStatus::Aberto),
                )
                .lock_for_update()
                .first()
                .await?
        {
            reverse_register_totals(&mut register, tx.tipo, tx.forma_pagamento, tx.valor.clone()).await?;
        }

        tx.delete().await?;
        Ok(())
    })
    .await?;

    Ok(Redirect::to("/financeiro").with("status", "Lançamento excluído."))
}

async fn open_titles_in_period(company_id: u64, inicio: &Date, fim: &Date) -> laravel::Result<(Decimal, Decimal)> {
    let titles = FinancialTitle::query()
        .filter(FinancialTitle::company_id.eq(company_id))
        .get()
        .await?;
    let kinds_by_title = titles
        .into_iter()
        .map(|item| (item.id, item.tipo))
        .collect::<HashMap<_, _>>();

    let installments = FinancialInstallment::query()
        .filter(
            FinancialInstallment::company_id.eq(company_id)
                & FinancialInstallment::data_vencimento.ge(*inicio)
                & FinancialInstallment::data_vencimento.le(*fim),
        )
        .get()
        .await?;

    let mut receivable = Decimal::from(0);
    let mut payable = Decimal::from(0);
    for inst in installments {
        if !matches!(
            inst.status,
            FinancialInstallmentStatus::Pendente | FinancialInstallmentStatus::Parcial
        ) {
            continue;
        }
        let remaining = (inst.valor_original - inst.valor_pago).round(2);
        match kinds_by_title.get(&inst.financial_title_id) {
            Some(FinancialTitleKind::Receber) => receivable = (receivable + remaining).round(2),
            Some(FinancialTitleKind::Pagar) => payable = (payable + remaining).round(2),
            None => {}
        }
    }

    Ok((receivable, payable))
}

fn parse_filter_date(value: Option<&str>, default: Date, field: &str) -> laravel::Result<Date> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(default);
    };
    value
        .parse()
        .map_err(|_| InvalidInput::new().with(field, "Informe uma data válida.").into())
}

fn category_kind_label(kind: FinancialCategoryKind) -> &'static str {
    match kind {
        FinancialCategoryKind::Receita => "receita",
        FinancialCategoryKind::Despesa => "despesa",
    }
}

fn transaction_kind_key(kind: CashflowTransactionKind) -> &'static str {
    match kind {
        CashflowTransactionKind::Entrada => "entrada",
        CashflowTransactionKind::Saida => "saida",
    }
}

fn transaction_origin_key(origin: CashflowOrigin) -> &'static str {
    match origin {
        CashflowOrigin::Estadia => "estadia",
        CashflowOrigin::ContaPagar => "conta_pagar",
        CashflowOrigin::ContaReceber => "conta_receber",
        CashflowOrigin::Sangria => "sangria",
        CashflowOrigin::Suprimento => "suprimento",
        CashflowOrigin::ReceitaAvulsa => "receita_avulsa",
        CashflowOrigin::DespesaAvulsa => "despesa_avulsa",
    }
}

fn transaction_origin_label(origin: CashflowOrigin) -> &'static str {
    match origin {
        CashflowOrigin::Estadia => "Hospedagem",
        CashflowOrigin::ContaPagar => "Conta a pagar",
        CashflowOrigin::ContaReceber => "Conta a receber",
        CashflowOrigin::Sangria => "Sangria",
        CashflowOrigin::Suprimento => "Suprimento",
        CashflowOrigin::ReceitaAvulsa => "Receita avulsa",
        CashflowOrigin::DespesaAvulsa => "Despesa avulsa",
    }
}

fn payment_method_key(method: PaymentMethod) -> &'static str {
    match method {
        PaymentMethod::Pix => "pix",
        PaymentMethod::Credito => "credito",
        PaymentMethod::Debito => "debito",
        PaymentMethod::Dinheiro => "dinheiro",
        PaymentMethod::Transferencia => "transferencia",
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

fn default_true() -> bool {
    true
}
