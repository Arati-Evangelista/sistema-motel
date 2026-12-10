use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use serde::Serialize;

use crate::actions::finance::{ensure_company_id, ensure_default_categories};
use crate::models::{
    AccessPlan, Apartment, ApartmentSituation, ApartmentStatus, ApartmentStay, ApartmentStayStatus, CashRegister,
    CashRegisterStatus, CashflowTransaction, CashflowTransactionKind, FinancialCategory, FinancialInstallment,
    FinancialInstallmentStatus, FinancialTitle, FinancialTitleKind, PaymentMethod, Product, RoomType, StockMovement,
    StockMovementKind, Supplier, SystemSetting, User,
};
use crate::support::{local_time, statement};

#[laravel::query]
pub struct DashboardFilters {
    pub periodo: Option<String>,
    pub ano: Option<i16>,
    pub mes: Option<i8>,
    pub dia: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ChartSeriesPoint {
    label: String,
    entries: String,
    exits: String,
    balance: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ChartSlice {
    label: String,
    kind: String,
    amount: String,
    percent: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DashboardCharts {
    period: String,
    period_label: String,
    start_date: String,
    end_date: String,
    selected_year: i16,
    selected_month: i8,
    selected_day: String,
    available_years: Vec<i16>,
    series: Vec<ChartSeriesPoint>,
    by_payment: Vec<ChartSlice>,
    by_category: Vec<ChartSlice>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ActiveStayItem {
    apartment_number: String,
    room_type: String,
    guest_name: String,
    entered_at: String,
    charges_total: String,
    estimated_total: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MotelSummary {
    total_apartments: usize,
    active_apartments: usize,
    available: usize,
    occupied: usize,
    cleaning: usize,
    maintenance: usize,
    occupancy_rate: u32,
    room_types_count: usize,
    checkins_today: usize,
    checkouts_today: usize,
    active_stays: Vec<ActiveStayItem>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RegisterSnapshot {
    id: u64,
    operator: String,
    initial_balance: String,
    expected_cash: String,
    total_entries: String,
    total_exits: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UpcomingInstallment {
    id: u64,
    kind: String,
    counterparty: String,
    description: String,
    due_date: String,
    remaining_amount: String,
    overdue: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RecentMovement {
    id: u64,
    date: String,
    kind: String,
    description: String,
    category: String,
    amount: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FinanceSummary {
    month_entries: String,
    month_exits: String,
    month_balance: String,
    payable_open: String,
    payable_overdue: String,
    payable_overdue_count: usize,
    receivable_open: String,
    receivable_overdue: String,
    receivable_overdue_count: usize,
    open_register: Option<RegisterSnapshot>,
    upcoming: Vec<UpcomingInstallment>,
    recent_movements: Vec<RecentMovement>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LowStockProduct {
    id: u64,
    name: String,
    stock: String,
    minimum: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RecentStockMovement {
    id: u64,
    product_name: String,
    kind: String,
    quantity: String,
    created_at: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StockSummary {
    total_products: usize,
    active_products: usize,
    suppliers_count: usize,
    low_stock_count: usize,
    inventory_value: String,
    low_stock_products: Vec<LowStockProduct>,
    recent_movements: Vec<RecentStockMovement>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SystemSummary {
    establishment_name: String,
    users_count: usize,
    access_plans_count: usize,
    reference_date: String,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<DashboardFilters>,
) -> laravel::Result<Page> {
    let company_id = ensure_company_id(&user).await?;
    ensure_default_categories(company_id).await?;

    let today = laravel::time::today();
    let selected_year = filters
        .ano
        .filter(|year| (2000..=2100).contains(year))
        .unwrap_or_else(|| today.year());
    let selected_month = filters
        .mes
        .filter(|month| (1..=12).contains(month))
        .unwrap_or_else(|| today.month());
    let selected_day = filters
        .dia
        .as_deref()
        .and_then(|raw| raw.parse::<laravel::time::civil::Date>().ok())
        .unwrap_or(today);

    let (period_key, period_label, start_date, end_date) = resolve_period(
        filters.periodo.as_deref(),
        today,
        selected_year,
        selected_month,
        selected_day,
    );
    let now = laravel::now().timestamp();

    let motel = load_motel_summary(&today, &now).await?;
    let (finance, charts) = load_finance_summary(
        company_id,
        period_key,
        period_label,
        &start_date,
        &end_date,
        &today,
        selected_year,
        selected_month,
        &selected_day,
    )
    .await?;
    let stock = load_stock_summary().await?;

    let settings = SystemSetting::current().await?;
    let users_count = User::query().count().await? as usize;
    let access_plans_count = AccessPlan::query().count().await? as usize;

    let system = SystemSummary {
        establishment_name: settings.nome,
        users_count,
        access_plans_count,
        reference_date: today.to_string(),
    };

    Ok(inertia::render(
        "Dashboard",
        props! {
            motel => motel,
            finance => finance,
            charts => charts,
            stock => stock,
            system => system,
        },
    ))
}

fn resolve_period(
    raw: Option<&str>,
    today: laravel::time::civil::Date,
    year: i16,
    month: i8,
    day: laravel::time::civil::Date,
) -> (
    &'static str,
    String,
    laravel::time::civil::Date,
    laravel::time::civil::Date,
) {
    const MONTH_NAMES: [&str; 12] = [
        "Janeiro",
        "Fevereiro",
        "Março",
        "Abril",
        "Maio",
        "Junho",
        "Julho",
        "Agosto",
        "Setembro",
        "Outubro",
        "Novembro",
        "Dezembro",
    ];
    match raw {
        Some("dia") => (
            "dia",
            format!("Dia {:02}/{:02}/{:04}", day.day(), day.month(), day.year()),
            day,
            day,
        ),
        Some("semana") => ("semana", "Últimos 7 dias".to_owned(), today.minus(6.days()), today),
        Some("ano") => (
            "ano",
            format!("Ano {year}"),
            laravel::time::civil::date(year, 1, 1),
            laravel::time::civil::date(year, 12, 31),
        ),
        _ => {
            let first = laravel::time::civil::date(year, month, 1);
            let last = first.last_of_month();
            let month_name = MONTH_NAMES[(month - 1) as usize];
            ("mes", format!("{month_name}/{year}"), first, last)
        }
    }
}

async fn load_motel_summary(
    today: &laravel::time::civil::Date,
    now: &laravel::time::Timestamp,
) -> laravel::Result<MotelSummary> {
    let apartments = Apartment::query()
        .order_by(Apartment::numero)
        .order_by(Apartment::id)
        .get()
        .await?;
    let room_types = RoomType::query().get().await?;
    let type_names = room_types
        .iter()
        .map(|rt| (rt.id, rt.nome.clone()))
        .collect::<HashMap<_, _>>();
    let apartments_by_id = apartments.iter().map(|ap| (ap.id, ap)).collect::<HashMap<_, _>>();

    let mut available = 0usize;
    let mut occupied = 0usize;
    let mut cleaning = 0usize;
    let mut maintenance = 0usize;
    let mut active_apartments = 0usize;

    for ap in &apartments {
        if ap.situacao == ApartmentSituation::Ativo {
            active_apartments += 1;
        }
        match ap.status {
            ApartmentStatus::Disponivel => available += 1,
            ApartmentStatus::Ocupado => occupied += 1,
            ApartmentStatus::Limpeza => cleaning += 1,
            ApartmentStatus::Manutencao => maintenance += 1,
        }
    }

    let occupancy_rate = if active_apartments > 0 {
        ((occupied * 100) / active_apartments) as u32
    } else {
        0
    };

    let stays = ApartmentStay::query()
        .order_by(ApartmentStay::id.desc())
        .limit(200)
        .get()
        .await?;
    let today_prefix = today.to_string();
    let mut checkins_today = 0usize;
    let mut checkouts_today = 0usize;
    let mut active_stays = Vec::new();

    for stay in stays {
        let entered_input = local_time::format_input(&stay.data_entrada);
        if entered_input.starts_with(&today_prefix) {
            checkins_today += 1;
        }
        if let Some(ref exited) = stay.data_saida
            && local_time::format_input(exited).starts_with(&today_prefix)
        {
            checkouts_today += 1;
        }
        if stay.status == ApartmentStayStatus::Ativa
            && let Some(ap) = apartments_by_id.get(&stay.apartment_id)
        {
            let lodging = statement::lodging_amount(&stay, now);
            let estimated_total = (lodging + stay.valor_lancamentos.clone()).round(2);
            active_stays.push(ActiveStayItem {
                apartment_number: ap.numero.clone(),
                room_type: type_names
                    .get(&ap.room_type_id)
                    .cloned()
                    .unwrap_or_else(|| "Quarto".to_owned()),
                guest_name: if stay.nome.trim().is_empty() {
                    "Não informado".to_owned()
                } else {
                    stay.nome.clone()
                },
                entered_at: entered_input.replace('T', " "),
                charges_total: stay.valor_lancamentos.round(2).to_string(),
                estimated_total: estimated_total.to_string(),
            });
        }
    }

    Ok(MotelSummary {
        total_apartments: apartments.len(),
        active_apartments,
        available,
        occupied,
        cleaning,
        maintenance,
        occupancy_rate,
        room_types_count: room_types.len(),
        checkins_today,
        checkouts_today,
        active_stays,
    })
}

#[allow(clippy::too_many_arguments)]
async fn load_finance_summary(
    company_id: u64,
    period_key: &'static str,
    period_label: String,
    start_date: &laravel::time::civil::Date,
    end_date: &laravel::time::civil::Date,
    today: &laravel::time::civil::Date,
    selected_year: i16,
    selected_month: i8,
    selected_day: &laravel::time::civil::Date,
) -> laravel::Result<(FinanceSummary, DashboardCharts)> {
    let categories = FinancialCategory::query()
        .filter(FinancialCategory::company_id.eq(company_id))
        .get()
        .await?;
    let category_names = categories
        .into_iter()
        .map(|cat| (cat.id, cat.nome))
        .collect::<HashMap<_, _>>();

    let open_register = match CashRegister::query()
        .filter(CashRegister::company_id.eq(company_id) & CashRegister::status.eq(CashRegisterStatus::Aberto))
        .first()
        .await?
    {
        Some(reg) => {
            let operator = User::find(reg.opened_by).await?.map(|u| u.name).unwrap_or_default();
            Some(RegisterSnapshot {
                id: reg.id,
                operator,
                initial_balance: reg.saldo_inicial.round(2).to_string(),
                expected_cash: reg.saldo_esperado_dinheiro.round(2).to_string(),
                total_entries: reg.total_entradas_sistema.round(2).to_string(),
                total_exits: reg.total_saidas_sistema.round(2).to_string(),
            })
        }
        None => None,
    };

    let all_tx_dates = CashflowTransaction::query()
        .filter(CashflowTransaction::company_id.eq(company_id))
        .get()
        .await?;
    let mut year_set = std::collections::BTreeSet::new();
    for offset in 0..=5i16 {
        year_set.insert(today.year() - offset);
    }
    year_set.insert(selected_year);
    for tx in &all_tx_dates {
        year_set.insert(tx.data_competencia.year());
    }
    let available_years = year_set.into_iter().rev().collect::<Vec<_>>();

    let period_txs = CashflowTransaction::query()
        .filter(
            CashflowTransaction::company_id.eq(company_id)
                & CashflowTransaction::data_competencia.ge(*start_date)
                & CashflowTransaction::data_competencia.le(*end_date),
        )
        .order_by(CashflowTransaction::data_competencia.desc())
        .order_by(CashflowTransaction::id.desc())
        .get()
        .await?;

    let mut period_entries = Decimal::from(0);
    let mut period_exits = Decimal::from(0);
    let mut recent_movements = Vec::new();
    let mut bucket_totals: HashMap<String, (Decimal, Decimal)> = HashMap::new();
    let mut payment_totals: HashMap<PaymentMethod, Decimal> = HashMap::new();
    let mut category_totals: HashMap<(String, CashflowTransactionKind), Decimal> = HashMap::new();

    for tx in period_txs {
        let bucket_key = if period_key == "ano" {
            format!("{:04}-{:02}", tx.data_competencia.year(), tx.data_competencia.month())
        } else {
            tx.data_competencia.to_string()
        };
        let bucket = bucket_totals
            .entry(bucket_key)
            .or_insert_with(|| (Decimal::from(0), Decimal::from(0)));

        let category_name = tx
            .financial_category_id
            .and_then(|id| category_names.get(&id).cloned())
            .unwrap_or_else(|| "Sem categoria".to_owned());

        match tx.tipo {
            CashflowTransactionKind::Entrada => {
                period_entries = (period_entries + tx.valor.clone()).round(2);
                bucket.0 = (bucket.0.clone() + tx.valor.clone()).round(2);
                let pay = payment_totals
                    .entry(tx.forma_pagamento)
                    .or_insert_with(|| Decimal::from(0));
                *pay = (pay.clone() + tx.valor.clone()).round(2);
            }
            CashflowTransactionKind::Saida => {
                period_exits = (period_exits + tx.valor.clone()).round(2);
                bucket.1 = (bucket.1.clone() + tx.valor.clone()).round(2);
            }
        }

        let cat_entry = category_totals
            .entry((category_name.clone(), tx.tipo))
            .or_insert_with(|| Decimal::from(0));
        *cat_entry = (cat_entry.clone() + tx.valor.clone()).round(2);

        if recent_movements.len() < 6 {
            recent_movements.push(RecentMovement {
                id: tx.id,
                date: tx.data_competencia.to_string(),
                kind: match tx.tipo {
                    CashflowTransactionKind::Entrada => "entrada".to_owned(),
                    CashflowTransactionKind::Saida => "saida".to_owned(),
                },
                description: tx.descricao,
                category: category_name,
                amount: tx.valor.round(2).to_string(),
            });
        }
    }

    let series = build_series(period_key, *start_date, *end_date, &bucket_totals);
    let by_payment = build_payment_slices(&payment_totals, &period_entries);
    let by_category = build_category_slices(&category_totals);

    let titles = FinancialTitle::query()
        .filter(FinancialTitle::company_id.eq(company_id))
        .get()
        .await?;
    let titles_by_id = titles.into_iter().map(|t| (t.id, t)).collect::<HashMap<_, _>>();
    let installments = FinancialInstallment::query()
        .filter(FinancialInstallment::company_id.eq(company_id))
        .order_by(FinancialInstallment::data_vencimento)
        .order_by(FinancialInstallment::id)
        .get()
        .await?;

    let mut payable_open = Decimal::from(0);
    let mut payable_overdue = Decimal::from(0);
    let mut payable_overdue_count = 0usize;
    let mut receivable_open = Decimal::from(0);
    let mut receivable_overdue = Decimal::from(0);
    let mut receivable_overdue_count = 0usize;
    let mut upcoming = Vec::new();

    for inst in installments {
        if !matches!(
            inst.status,
            FinancialInstallmentStatus::Pendente | FinancialInstallmentStatus::Parcial
        ) {
            continue;
        }
        let Some(title) = titles_by_id.get(&inst.financial_title_id) else {
            continue;
        };
        let remaining = (inst.valor_original - inst.valor_pago).round(2);
        let overdue = inst.data_vencimento < *today;
        match title.tipo {
            FinancialTitleKind::Pagar => {
                payable_open = (payable_open + remaining.clone()).round(2);
                if overdue {
                    payable_overdue = (payable_overdue + remaining.clone()).round(2);
                    payable_overdue_count += 1;
                }
            }
            FinancialTitleKind::Receber => {
                receivable_open = (receivable_open + remaining.clone()).round(2);
                if overdue {
                    receivable_overdue = (receivable_overdue + remaining.clone()).round(2);
                    receivable_overdue_count += 1;
                }
            }
        }
        if upcoming.len() < 6 {
            upcoming.push(UpcomingInstallment {
                id: inst.id,
                kind: match title.tipo {
                    FinancialTitleKind::Pagar => "pagar".to_owned(),
                    FinancialTitleKind::Receber => "receber".to_owned(),
                },
                counterparty: title.contraparte.clone(),
                description: title.descricao.clone(),
                due_date: inst.data_vencimento.to_string(),
                remaining_amount: remaining.to_string(),
                overdue,
            });
        }
    }

    let period_balance = (period_entries.clone() - period_exits.clone()).round(2);

    let summary = FinanceSummary {
        month_entries: period_entries.to_string(),
        month_exits: period_exits.to_string(),
        month_balance: period_balance.to_string(),
        payable_open: payable_open.to_string(),
        payable_overdue: payable_overdue.to_string(),
        payable_overdue_count,
        receivable_open: receivable_open.to_string(),
        receivable_overdue: receivable_overdue.to_string(),
        receivable_overdue_count,
        open_register,
        upcoming,
        recent_movements,
    };

    let charts = DashboardCharts {
        period: period_key.to_owned(),
        period_label,
        start_date: start_date.to_string(),
        end_date: end_date.to_string(),
        selected_year,
        selected_month,
        selected_day: selected_day.to_string(),
        available_years,
        series,
        by_payment,
        by_category,
    };

    Ok((summary, charts))
}

fn build_series(
    period_key: &str,
    start_date: laravel::time::civil::Date,
    end_date: laravel::time::civil::Date,
    buckets: &HashMap<String, (Decimal, Decimal)>,
) -> Vec<ChartSeriesPoint> {
    const MONTHS: [&str; 12] = [
        "Jan", "Fev", "Mar", "Abr", "Mai", "Jun", "Jul", "Ago", "Set", "Out", "Nov", "Dez",
    ];
    let mut points = Vec::new();

    if period_key == "ano" {
        for month in 1..=12i8 {
            let key = format!("{:04}-{:02}", start_date.year(), month);
            let (entries, exits) = buckets
                .get(&key)
                .cloned()
                .unwrap_or_else(|| (Decimal::from(0), Decimal::from(0)));
            let balance = (entries.clone() - exits.clone()).round(2);
            points.push(ChartSeriesPoint {
                label: MONTHS[(month - 1) as usize].to_owned(),
                entries: entries.to_string(),
                exits: exits.to_string(),
                balance: balance.to_string(),
            });
        }
        return points;
    }

    let mut cursor = start_date;
    while cursor <= end_date {
        let key = cursor.to_string();
        let (entries, exits) = buckets
            .get(&key)
            .cloned()
            .unwrap_or_else(|| (Decimal::from(0), Decimal::from(0)));
        let balance = (entries.clone() - exits.clone()).round(2);
        let label = format!("{:02}/{:02}", cursor.day(), cursor.month());
        points.push(ChartSeriesPoint {
            label,
            entries: entries.to_string(),
            exits: exits.to_string(),
            balance: balance.to_string(),
        });
        cursor = cursor.plus(1.days());
    }

    points
}

fn build_payment_slices(totals: &HashMap<PaymentMethod, Decimal>, total_entries: &Decimal) -> Vec<ChartSlice> {
    let methods = [
        (PaymentMethod::Dinheiro, "Dinheiro"),
        (PaymentMethod::Pix, "Pix"),
        (PaymentMethod::Debito, "Débito"),
        (PaymentMethod::Credito, "Crédito"),
        (PaymentMethod::Transferencia, "Transferência"),
    ];
    let mut slices = Vec::new();
    for (method, label) in methods {
        if let Some(amount) = totals.get(&method)
            && *amount > Decimal::from(0)
        {
            let pct = percent_of(amount, total_entries);
            slices.push(ChartSlice {
                label: label.to_owned(),
                kind: "entrada".to_owned(),
                amount: amount.round(2).to_string(),
                percent: pct,
            });
        }
    }
    slices.sort_by(|a, b| b.percent.cmp(&a.percent));
    slices
}

fn build_category_slices(totals: &HashMap<(String, CashflowTransactionKind), Decimal>) -> Vec<ChartSlice> {
    let max_total = totals
        .values()
        .fold(Decimal::from(0), |acc, val| if *val > acc { val.clone() } else { acc });
    let mut items = totals
        .iter()
        .map(|((name, kind), amount)| ChartSlice {
            label: name.clone(),
            kind: match kind {
                CashflowTransactionKind::Entrada => "entrada".to_owned(),
                CashflowTransactionKind::Saida => "saida".to_owned(),
            },
            amount: amount.round(2).to_string(),
            percent: percent_of(amount, &max_total),
        })
        .collect::<Vec<_>>();
    items.sort_by(|a, b| b.percent.cmp(&a.percent).then_with(|| a.label.cmp(&b.label)));
    items.truncate(6);
    items
}

fn percent_of(part: &Decimal, whole: &Decimal) -> u32 {
    if *whole <= Decimal::from(0) {
        return 0;
    }
    let ratio = ((part.clone() * Decimal::from(100)) / whole.clone()).round(0);
    ratio.to_string().parse::<u32>().unwrap_or(0).min(100)
}

async fn load_stock_summary() -> laravel::Result<StockSummary> {
    let products = Product::query().order_by(Product::nome).get().await?;
    let suppliers_count = Supplier::query().filter(Supplier::ativo.eq(true)).count().await? as usize;

    let product_names = products
        .iter()
        .map(|p| (p.id, p.nome.clone()))
        .collect::<HashMap<_, _>>();
    let mut active_products = 0usize;
    let mut inventory_value = Decimal::from(0);
    let mut low_stock_products = Vec::new();

    for product in &products {
        if product.ativo {
            active_products += 1;
            inventory_value = (inventory_value + (product.preco.clone() * product.estoque_atual.clone())).round(2);
            if product.estoque_atual <= product.estoque_minimo {
                low_stock_products.push(LowStockProduct {
                    id: product.id,
                    name: product.nome.clone(),
                    stock: product.estoque_atual.to_string(),
                    minimum: product.estoque_minimo.to_string(),
                });
            }
        }
    }
    let low_stock_count = low_stock_products.len();
    low_stock_products.truncate(6);

    let movements = StockMovement::query()
        .order_by(StockMovement::created_at.desc())
        .order_by(StockMovement::id.desc())
        .limit(6)
        .get()
        .await?;
    let recent_movements = movements
        .into_iter()
        .map(|mv| RecentStockMovement {
            id: mv.id,
            product_name: product_names
                .get(&mv.product_id)
                .cloned()
                .unwrap_or_else(|| "Produto".to_owned()),
            kind: match mv.tipo {
                StockMovementKind::Entrada => "Entrada".to_owned(),
                StockMovementKind::Saida => "Saída".to_owned(),
                StockMovementKind::Ajuste => "Ajuste".to_owned(),
                StockMovementKind::Consumo => "Consumo".to_owned(),
            },
            quantity: mv.quantidade.to_string(),
            created_at: local_time::format_input(&mv.created_at).replace('T', " "),
        })
        .collect::<Vec<_>>();

    Ok(StockSummary {
        total_products: products.len(),
        active_products,
        suppliers_count,
        low_stock_count,
        inventory_value: inventory_value.to_string(),
        low_stock_products,
        recent_movements,
    })
}
