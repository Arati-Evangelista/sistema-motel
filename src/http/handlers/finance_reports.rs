use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::InvalidInput;
use serde::Serialize;

use crate::actions::finance::{ensure_company_id, ensure_default_categories};
use crate::models::{
    CashRegister, CashRegisterStatus, CashflowOrigin, CashflowTransaction, CashflowTransactionKind, FinancialCategory,
    FinancialInstallment, FinancialInstallmentStatus, FinancialTitle, FinancialTitleKind, PaymentMethod, SystemSetting,
    User,
};
use crate::support::local_time;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct EstablishmentHeader {
    name: String,
    legal_name: Option<String>,
    cnpj: Option<String>,
    phone: Option<String>,
    city: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CashflowReportRow {
    id: u64,
    date: String,
    kind: String,
    origin: String,
    category: String,
    description: String,
    payment_method: String,
    amount: String,
    running_balance: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CashflowReport {
    total_entries: String,
    total_exits: String,
    net_balance: String,
    rows: Vec<CashflowReportRow>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TitleReportRow {
    id: u64,
    counterparty: String,
    description: String,
    document_number: Option<String>,
    category: String,
    parcel: String,
    due_date: String,
    status: String,
    overdue: bool,
    original_amount: String,
    paid_amount: String,
    remaining_amount: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TitleReport {
    total_original: String,
    total_paid: String,
    total_open: String,
    total_overdue: String,
    rows: Vec<TitleReportRow>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CategoryReportRow {
    category: String,
    kind: String,
    count: usize,
    total: String,
    share_percent: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CategoryReport {
    total_entries: String,
    total_exits: String,
    rows: Vec<CategoryReportRow>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PaymentMethodReportRow {
    method_key: String,
    method: String,
    entries_count: usize,
    exits_count: usize,
    entries_total: String,
    exits_total: String,
    net_total: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PaymentMethodReport {
    total_entries: String,
    total_exits: String,
    net_total: String,
    rows: Vec<PaymentMethodReportRow>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CashRegisterReportRow {
    id: u64,
    status: String,
    opened_by: String,
    closed_by: Option<String>,
    opened_at: String,
    closed_at: Option<String>,
    initial_balance: String,
    total_entries: String,
    total_exits: String,
    expected_cash: String,
    counted_cash: Option<String>,
    difference: Option<String>,
    notes: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CashRegisterReport {
    total_opened: usize,
    total_closed: usize,
    total_entries: String,
    total_exits: String,
    total_difference: String,
    rows: Vec<CashRegisterReportRow>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CategoryOption {
    id: u64,
    name: String,
    kind: String,
}

#[laravel::query]
pub struct ReportFilters {
    tipo: Option<String>,
    inicio: Option<String>,
    fim: Option<String>,
    status: Option<String>,
    category_id: Option<u64>,
    forma_pagamento: Option<String>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<ReportFilters>,
) -> laravel::Result<Page> {
    let company_id = ensure_company_id(&user).await?;
    ensure_default_categories(company_id).await?;

    let today = laravel::time::today();
    let default_start = today.first_of_month();
    let inicio = parse_date(filters.inicio.as_deref(), default_start, "inicio")?;
    let fim = parse_date(filters.fim.as_deref(), today, "fim")?;
    if fim < inicio {
        return Err(InvalidInput::new()
            .with("fim", "A data final deve ser igual ou posterior à data inicial.")
            .into());
    }

    let report_type = match filters.tipo.as_deref() {
        Some(
            value @ ("fluxo_caixa" | "contas_pagar" | "contas_receber" | "categorias" | "formas_pagamento"
            | "fechamento_caixa" | "completo"),
        ) => value.to_owned(),
        _ => "fluxo_caixa".to_owned(),
    };

    let settings = SystemSetting::current().await?;
    let city = match (&settings.cidade, &settings.uf) {
        (Some(c), Some(u)) if !c.is_empty() && !u.is_empty() => Some(format!("{c} / {u}")),
        (Some(c), _) if !c.is_empty() => Some(c.clone()),
        _ => None,
    };
    let establishment = EstablishmentHeader {
        name: settings.nome,
        legal_name: settings.razao_social,
        cnpj: settings.cnpj,
        phone: settings.telefone,
        city,
    };

    let categories = FinancialCategory::query()
        .filter(FinancialCategory::company_id.eq(company_id))
        .order_by(FinancialCategory::tipo)
        .order_by(FinancialCategory::nome)
        .get()
        .await?;
    let category_names = categories
        .iter()
        .map(|cat| (cat.id, cat.nome.clone()))
        .collect::<HashMap<_, _>>();
    let category_options = categories
        .iter()
        .map(|cat| CategoryOption {
            id: cat.id,
            name: cat.nome.clone(),
            kind: match cat.tipo {
                crate::models::FinancialCategoryKind::Receita => "receita".to_owned(),
                crate::models::FinancialCategoryKind::Despesa => "despesa".to_owned(),
            },
        })
        .collect::<Vec<_>>();

    let payment_filter = filters
        .forma_pagamento
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let status_filter = filters
        .status
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());

    let transactions = CashflowTransaction::query()
        .filter(
            CashflowTransaction::company_id.eq(company_id)
                & CashflowTransaction::data_competencia.ge(inicio)
                & CashflowTransaction::data_competencia.le(fim),
        )
        .order_by(CashflowTransaction::data_competencia)
        .order_by(CashflowTransaction::id)
        .get()
        .await?;

    let filtered_tx = transactions
        .into_iter()
        .filter(|tx| {
            if let Some(cat_id) = filters.category_id
                && tx.financial_category_id != Some(cat_id)
            {
                return false;
            }
            if let Some(method) = payment_filter
                && payment_method_key(tx.forma_pagamento) != method
            {
                return false;
            }
            true
        })
        .collect::<Vec<_>>();

    let cashflow_report = build_cashflow_report(&filtered_tx, &category_names);
    let category_report = build_category_report(&filtered_tx, &category_names);
    let payment_report = build_payment_report(&filtered_tx);

    let titles = FinancialTitle::query()
        .filter(FinancialTitle::company_id.eq(company_id))
        .get()
        .await?;
    let titles_by_id = titles
        .into_iter()
        .map(|item| (item.id, item))
        .collect::<HashMap<_, _>>();
    let installments = FinancialInstallment::query()
        .filter(
            FinancialInstallment::company_id.eq(company_id)
                & FinancialInstallment::data_vencimento.ge(inicio)
                & FinancialInstallment::data_vencimento.le(fim),
        )
        .order_by(FinancialInstallment::data_vencimento)
        .order_by(FinancialInstallment::id)
        .get()
        .await?;

    let payables_report = build_title_report(
        &installments,
        &titles_by_id,
        &category_names,
        FinancialTitleKind::Pagar,
        &today,
        filters.category_id,
        status_filter,
    );
    let receivables_report = build_title_report(
        &installments,
        &titles_by_id,
        &category_names,
        FinancialTitleKind::Receber,
        &today,
        filters.category_id,
        status_filter,
    );

    let cash_register_report = build_cash_register_report(company_id, &inicio, &fim).await?;
    let generated_at = local_time::format_input(&laravel::now().timestamp());

    Ok(inertia::render(
        "Financeiro/Relatorios",
        props! {
            establishment => establishment,
            generatedAt => generated_at,
            generatedBy => user.name,
            categories => category_options,
            cashflowReport => cashflow_report,
            payablesReport => payables_report,
            receivablesReport => receivables_report,
            categoryReport => category_report,
            paymentReport => payment_report,
            cashRegisterReport => cash_register_report,
            filters => serde_json::json!({
                "tipo": report_type,
                "inicio": inicio.to_string(),
                "fim": fim.to_string(),
                "status": filters.status.unwrap_or_default(),
                "categoryId": filters.category_id.map(|id| id.to_string()).unwrap_or_default(),
                "formaPagamento": filters.forma_pagamento.unwrap_or_default(),
            }),
        },
    ))
}

fn build_cashflow_report(
    transactions: &[CashflowTransaction],
    category_names: &HashMap<u64, String>,
) -> CashflowReport {
    let mut total_entries = Decimal::from(0);
    let mut total_exits = Decimal::from(0);
    let mut running = Decimal::from(0);
    let mut rows = Vec::with_capacity(transactions.len());

    for tx in transactions {
        match tx.tipo {
            CashflowTransactionKind::Entrada => {
                total_entries = (total_entries + tx.valor.clone()).round(2);
                running = (running + tx.valor.clone()).round(2);
            }
            CashflowTransactionKind::Saida => {
                total_exits = (total_exits + tx.valor.clone()).round(2);
                running = (running - tx.valor.clone()).round(2);
            }
        }
        rows.push(CashflowReportRow {
            id: tx.id,
            date: tx.data_competencia.to_string(),
            kind: match tx.tipo {
                CashflowTransactionKind::Entrada => "entrada".to_owned(),
                CashflowTransactionKind::Saida => "saida".to_owned(),
            },
            origin: origin_label(tx.origem).to_owned(),
            category: tx
                .financial_category_id
                .and_then(|id| category_names.get(&id).cloned())
                .unwrap_or_else(|| "Sem categoria".to_owned()),
            description: tx.descricao.clone(),
            payment_method: payment_method_label(tx.forma_pagamento).to_owned(),
            amount: tx.valor.round(2).to_string(),
            running_balance: running.to_string(),
        });
    }

    let net_balance = (total_entries.clone() - total_exits.clone()).round(2);
    CashflowReport {
        total_entries: total_entries.to_string(),
        total_exits: total_exits.to_string(),
        net_balance: net_balance.to_string(),
        rows,
    }
}

fn build_category_report(
    transactions: &[CashflowTransaction],
    category_names: &HashMap<u64, String>,
) -> CategoryReport {
    let mut total_entries = Decimal::from(0);
    let mut total_exits = Decimal::from(0);
    let mut grouped: HashMap<(Option<u64>, CashflowTransactionKind), (Decimal, usize)> = HashMap::new();

    for tx in transactions {
        match tx.tipo {
            CashflowTransactionKind::Entrada => total_entries = (total_entries + tx.valor.clone()).round(2),
            CashflowTransactionKind::Saida => total_exits = (total_exits + tx.valor.clone()).round(2),
        }
        let entry = grouped
            .entry((tx.financial_category_id, tx.tipo))
            .or_insert_with(|| (Decimal::from(0), 0));
        entry.0 = (entry.0.clone() + tx.valor.clone()).round(2);
        entry.1 += 1;
    }

    let mut rows = grouped
        .into_iter()
        .map(|((cat_id, kind), (total, count))| {
            let base = match kind {
                CashflowTransactionKind::Entrada => &total_entries,
                CashflowTransactionKind::Saida => &total_exits,
            };
            let share = if *base > Decimal::from(0) {
                ((total.clone() * Decimal::from(100)) / base.clone()).round(1)
            } else {
                Decimal::from(0)
            };
            CategoryReportRow {
                category: cat_id
                    .and_then(|id| category_names.get(&id).cloned())
                    .unwrap_or_else(|| "Sem categoria".to_owned()),
                kind: match kind {
                    CashflowTransactionKind::Entrada => "entrada".to_owned(),
                    CashflowTransactionKind::Saida => "saida".to_owned(),
                },
                count,
                total: total.to_string(),
                share_percent: share.to_string(),
            }
        })
        .collect::<Vec<_>>();
    rows.sort_by(|a, b| a.kind.cmp(&b.kind).then_with(|| a.category.cmp(&b.category)));

    CategoryReport {
        total_entries: total_entries.to_string(),
        total_exits: total_exits.to_string(),
        rows,
    }
}

fn build_payment_report(transactions: &[CashflowTransaction]) -> PaymentMethodReport {
    let mut grouped: HashMap<PaymentMethod, (usize, usize, Decimal, Decimal)> = HashMap::new();
    let mut total_entries = Decimal::from(0);
    let mut total_exits = Decimal::from(0);

    for tx in transactions {
        let entry = grouped
            .entry(tx.forma_pagamento)
            .or_insert_with(|| (0, 0, Decimal::from(0), Decimal::from(0)));
        match tx.tipo {
            CashflowTransactionKind::Entrada => {
                entry.0 += 1;
                entry.2 = (entry.2.clone() + tx.valor.clone()).round(2);
                total_entries = (total_entries + tx.valor.clone()).round(2);
            }
            CashflowTransactionKind::Saida => {
                entry.1 += 1;
                entry.3 = (entry.3.clone() + tx.valor.clone()).round(2);
                total_exits = (total_exits + tx.valor.clone()).round(2);
            }
        }
    }

    let rows = [
        PaymentMethod::Dinheiro,
        PaymentMethod::Pix,
        PaymentMethod::Debito,
        PaymentMethod::Credito,
        PaymentMethod::Transferencia,
    ]
    .into_iter()
    .filter_map(|method| {
        let (ec, xc, et, xt) = grouped.get(&method)?;
        let net = (et.clone() - xt.clone()).round(2);
        Some(PaymentMethodReportRow {
            method_key: payment_method_key(method).to_owned(),
            method: payment_method_label(method).to_owned(),
            entries_count: *ec,
            exits_count: *xc,
            entries_total: et.to_string(),
            exits_total: xt.to_string(),
            net_total: net.to_string(),
        })
    })
    .collect::<Vec<_>>();

    let net_total = (total_entries.clone() - total_exits.clone()).round(2);
    PaymentMethodReport {
        total_entries: total_entries.to_string(),
        total_exits: total_exits.to_string(),
        net_total: net_total.to_string(),
        rows,
    }
}

fn build_title_report(
    installments: &[FinancialInstallment],
    titles_by_id: &HashMap<u64, FinancialTitle>,
    category_names: &HashMap<u64, String>,
    kind: FinancialTitleKind,
    today: &Date,
    category_filter: Option<u64>,
    status_filter: Option<&str>,
) -> TitleReport {
    let mut total_original = Decimal::from(0);
    let mut total_paid = Decimal::from(0);
    let mut total_open = Decimal::from(0);
    let mut total_overdue = Decimal::from(0);
    let mut rows = Vec::new();

    for inst in installments {
        let Some(title) = titles_by_id.get(&inst.financial_title_id) else {
            continue;
        };
        if title.tipo != kind {
            continue;
        }
        if let Some(cat_id) = category_filter
            && title.financial_category_id != cat_id
        {
            continue;
        }

        let is_open = matches!(
            inst.status,
            FinancialInstallmentStatus::Pendente | FinancialInstallmentStatus::Parcial
        );
        let overdue = is_open && inst.data_vencimento < *today;
        if let Some(status) = status_filter {
            let matches = match status {
                "pendente" => inst.status == FinancialInstallmentStatus::Pendente,
                "parcial" => inst.status == FinancialInstallmentStatus::Parcial,
                "pago" => inst.status == FinancialInstallmentStatus::Pago,
                "cancelado" => inst.status == FinancialInstallmentStatus::Cancelado,
                "em_aberto" => is_open,
                "vencido" => overdue,
                _ => true,
            };
            if !matches {
                continue;
            }
        }

        let remaining = (inst.valor_original.clone() - inst.valor_pago.clone()).round(2);
        if inst.status != FinancialInstallmentStatus::Cancelado {
            total_original = (total_original + inst.valor_original.clone()).round(2);
            total_paid = (total_paid + inst.valor_pago.clone()).round(2);
            if is_open {
                total_open = (total_open + remaining.clone()).round(2);
            }
            if overdue {
                total_overdue = (total_overdue + remaining.clone()).round(2);
            }
        }

        rows.push(TitleReportRow {
            id: inst.id,
            counterparty: title.contraparte.clone(),
            description: title.descricao.clone(),
            document_number: title.numero_documento.clone(),
            category: category_names
                .get(&title.financial_category_id)
                .cloned()
                .unwrap_or_else(|| "Categoria".to_owned()),
            parcel: format!("{}/{}", inst.numero_parcela, inst.total_parcelas),
            due_date: inst.data_vencimento.to_string(),
            status: installment_status_key(inst.status).to_owned(),
            overdue,
            original_amount: inst.valor_original.round(2).to_string(),
            paid_amount: inst.valor_pago.round(2).to_string(),
            remaining_amount: remaining.to_string(),
        });
    }

    TitleReport {
        total_original: total_original.to_string(),
        total_paid: total_paid.to_string(),
        total_open: total_open.to_string(),
        total_overdue: total_overdue.to_string(),
        rows,
    }
}

async fn build_cash_register_report(company_id: u64, inicio: &Date, fim: &Date) -> laravel::Result<CashRegisterReport> {
    let registers = CashRegister::query()
        .filter(CashRegister::company_id.eq(company_id))
        .order_by(CashRegister::aberto_em.desc())
        .order_by(CashRegister::id.desc())
        .get()
        .await?;
    let users = User::query().get().await?;
    let user_names = users
        .into_iter()
        .map(|item| (item.id, item.name))
        .collect::<HashMap<_, _>>();

    let mut total_opened = 0usize;
    let mut total_closed = 0usize;
    let mut total_entries = Decimal::from(0);
    let mut total_exits = Decimal::from(0);
    let mut total_difference = Decimal::from(0);
    let mut rows = Vec::new();

    for reg in registers {
        let opened_str = local_time::format_input(&reg.aberto_em);
        if let Ok(opened_date) = opened_str[..10].parse::<Date>()
            && (opened_date < *inicio || opened_date > *fim)
        {
            continue;
        }
        match reg.status {
            CashRegisterStatus::Aberto => total_opened += 1,
            CashRegisterStatus::Fechado => total_closed += 1,
        }
        total_entries = (total_entries + reg.total_entradas_sistema.clone()).round(2);
        total_exits = (total_exits + reg.total_saidas_sistema.clone()).round(2);
        if let Some(ref diff) = reg.diferenca_caixa {
            total_difference = (total_difference + diff.clone()).round(2);
        }

        rows.push(CashRegisterReportRow {
            id: reg.id,
            status: match reg.status {
                CashRegisterStatus::Aberto => "aberto".to_owned(),
                CashRegisterStatus::Fechado => "fechado".to_owned(),
            },
            opened_by: user_names
                .get(&reg.opened_by)
                .cloned()
                .unwrap_or_else(|| "Usuário".to_owned()),
            closed_by: reg.closed_by.and_then(|id| user_names.get(&id).cloned()),
            opened_at: opened_str,
            closed_at: reg.fechado_em.as_ref().map(local_time::format_input),
            initial_balance: reg.saldo_inicial.round(2).to_string(),
            total_entries: reg.total_entradas_sistema.round(2).to_string(),
            total_exits: reg.total_saidas_sistema.round(2).to_string(),
            expected_cash: reg.saldo_esperado_dinheiro.round(2).to_string(),
            counted_cash: reg.saldo_informado_dinheiro.map(|value| value.round(2).to_string()),
            difference: reg.diferenca_caixa.map(|value| value.round(2).to_string()),
            notes: reg.observacoes_fechamento,
        });
    }

    Ok(CashRegisterReport {
        total_opened,
        total_closed,
        total_entries: total_entries.to_string(),
        total_exits: total_exits.to_string(),
        total_difference: total_difference.to_string(),
        rows,
    })
}

fn parse_date(value: Option<&str>, default: Date, field: &str) -> laravel::Result<Date> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(default);
    };
    value
        .parse()
        .map_err(|_| InvalidInput::new().with(field, "Informe uma data válida.").into())
}

fn installment_status_key(status: FinancialInstallmentStatus) -> &'static str {
    match status {
        FinancialInstallmentStatus::Pendente => "pendente",
        FinancialInstallmentStatus::Parcial => "parcial",
        FinancialInstallmentStatus::Pago => "pago",
        FinancialInstallmentStatus::Cancelado => "cancelado",
    }
}

fn origin_label(origin: CashflowOrigin) -> &'static str {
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
