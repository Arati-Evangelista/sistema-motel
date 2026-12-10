use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{Apartment, ApartmentCharge, ApartmentStay, ApartmentStayStatus, Product, RoomType, User};
use crate::support::lodging;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ChargeRow {
    id: u64,
    product_name: String,
    quantity: String,
    unit_price: String,
    total: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StayRow {
    id: u64,
    entered_at: String,
    entered_at_input: String,
    entered_at_epoch: i64,
    exited_at: Option<String>,
    status: String,
    daily_rate: String,
    minutes: i32,
    minutes_to_next_daily: i64,
    daily_alert: bool,
    charges_total: String,
    lodging_amount: String,
    total: String,
    guest_name: String,
    document: String,
    phone: String,
    plate: Option<String>,
    people: i32,
    notes: Option<String>,
    payment_method: Option<String>,
    statement_printed_at: Option<String>,
    printed_exit_at: Option<String>,
    statement_current: bool,
    charges: Vec<ChargeRow>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ApartmentCard {
    id: u64,
    number: String,
    type_name: String,
    type_description: Option<String>,
    status: String,
    situation: String,
    daily_rate: String,
    minutes: i32,
    stay: Option<StayRow>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProductOption {
    id: u64,
    name: String,
    price: String,
    stock: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StatusBar {
    available: usize,
    occupied: usize,
    cleaning: usize,
    maintenance: usize,
    active: usize,
    available_numbers: Vec<String>,
    occupied_numbers: Vec<String>,
    cleaning_numbers: Vec<String>,
    maintenance_numbers: Vec<String>,
    active_numbers: Vec<String>,
}

#[laravel::auth::page(home)]
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let now = laravel::now().timestamp();
    let alert_minutes = user.daily_alert_minutes;
    let apartments = Apartment::query()
        .order_by(Apartment::numero)
        .order_by(Apartment::id)
        .get()
        .await?;
    let room_types = RoomType::query().get().await?;
    let types = room_types
        .into_iter()
        .map(|room_type| (room_type.id, room_type))
        .collect::<HashMap<_, _>>();
    let products = Product::query()
        .filter(Product::ativo.eq(true))
        .order_by(Product::nome)
        .get()
        .await?;
    let product_names = products
        .iter()
        .map(|product| (product.id, product.nome.clone()))
        .collect::<HashMap<_, _>>();
    let stays = ApartmentStay::query().order_by(ApartmentStay::id.desc()).get().await?;
    let stay_ids = stays.iter().map(|stay| stay.id).collect::<Vec<_>>();
    let charges = if stay_ids.is_empty() {
        Vec::new()
    } else {
        ApartmentCharge::query()
            .filter(ApartmentCharge::apartment_stay_id.is_in(&stay_ids))
            .order_by(ApartmentCharge::id)
            .get()
            .await?
    };
    let charges_by_stay = charges
        .into_iter()
        .fold(HashMap::<u64, Vec<_>>::new(), |mut grouped, charge| {
            grouped.entry(charge.apartment_stay_id).or_default().push(charge);
            grouped
        });
    let mut chosen = HashMap::<u64, ApartmentStay>::new();
    for stay in stays {
        let replace = stay.status == ApartmentStayStatus::Ativa
            || chosen
                .get(&stay.apartment_id)
                .is_none_or(|current| current.status != ApartmentStayStatus::Ativa);
        if replace && (stay.status == ApartmentStayStatus::Ativa || !chosen.contains_key(&stay.apartment_id)) {
            chosen.insert(stay.apartment_id, stay);
        }
    }

    let cards = apartments
        .iter()
        .map(|apartment| {
            card(
                apartment,
                &types,
                &chosen,
                &charges_by_stay,
                &product_names,
                &now,
                alert_minutes,
            )
        })
        .collect::<Vec<_>>();
    let bar = status_bar(&cards);
    let product_options = products
        .into_iter()
        .map(|product| ProductOption {
            id: product.id,
            name: product.nome,
            price: product.preco.to_string(),
            stock: product.estoque_atual.to_string(),
        })
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "Operacao/Apartamentos",
        props! {
            apartments => cards,
            products => product_options,
            statusBar => bar,
            clock => crate::support::local_time::format_input(&now),
            serverNowEpoch => now.as_second(),
            dailyAlertMinutes => alert_minutes,
        },
    ))
}

fn card(
    apartment: &Apartment,
    types: &HashMap<u64, RoomType>,
    stays: &HashMap<u64, ApartmentStay>,
    charges: &HashMap<u64, Vec<ApartmentCharge>>,
    product_names: &HashMap<u64, String>,
    now: &Timestamp,
    alert_minutes: i32,
) -> ApartmentCard {
    let room_type = types.get(&apartment.room_type_id);
    ApartmentCard {
        id: apartment.id,
        number: apartment.numero.clone(),
        type_name: room_type.map(|room_type| room_type.nome.clone()).unwrap_or_default(),
        type_description: room_type.and_then(|room_type| room_type.descricao.clone()),
        status: status_value(apartment.status).to_owned(),
        situation: match apartment.situacao {
            crate::models::ApartmentSituation::Ativo => "ativo",
            crate::models::ApartmentSituation::Inativo => "inativo",
        }
        .to_owned(),
        daily_rate: apartment.valor_diaria.to_string(),
        minutes: apartment.minutos,
        stay: if apartment.status == crate::models::ApartmentStatus::Ocupado {
            stays
                .get(&apartment.id)
                .filter(|stay| stay.status == ApartmentStayStatus::Ativa)
                .map(|stay| stay_row(stay, charges, product_names, now, alert_minutes))
        } else {
            None
        },
    }
}

fn stay_row(
    stay: &ApartmentStay,
    charges: &HashMap<u64, Vec<ApartmentCharge>>,
    product_names: &HashMap<u64, String>,
    now: &Timestamp,
    alert_minutes: i32,
) -> StayRow {
    let rows = charges.get(&stay.id).cloned().unwrap_or_default();
    let statement_current = stay
        .data_saida_impressa
        .as_ref()
        .is_some_and(|exit_at| crate::support::statement::is_current(stay, &rows, exit_at));
    let elapsed_minutes = (now.as_second() - stay.data_entrada.as_second()).div_euclid(60);
    let minutes_to_next_daily = lodging::minutes_until_next_daily(stay.minutos, elapsed_minutes);
    let daily_alert = alert_minutes > 0 && minutes_to_next_daily <= i64::from(alert_minutes);
    StayRow {
        id: stay.id,
        entered_at: format_when(&stay.data_entrada),
        entered_at_input: crate::support::local_time::format_input(&stay.data_entrada),
        entered_at_epoch: stay.data_entrada.as_second(),
        exited_at: stay.data_saida.as_ref().map(format_when),
        status: match stay.status {
            ApartmentStayStatus::Ativa => "ativa",
            ApartmentStayStatus::Finalizada => "finalizada",
        }
        .to_owned(),
        daily_rate: stay.valor_diaria.to_string(),
        minutes: stay.minutos,
        minutes_to_next_daily,
        daily_alert,
        charges_total: stay.valor_lancamentos.to_string(),
        lodging_amount: stay.valor_hospedagem.to_string(),
        total: stay.valor_total.to_string(),
        guest_name: stay.nome.clone(),
        document: stay.documento.clone(),
        phone: stay.telefone.clone(),
        plate: stay.placa.clone(),
        people: stay.pessoas,
        notes: stay.observacoes.clone(),
        payment_method: stay.forma_pagamento.clone(),
        statement_printed_at: stay.extrato_impresso_em.as_ref().map(format_when),
        printed_exit_at: stay
            .data_saida_impressa
            .as_ref()
            .map(crate::support::local_time::format_input),
        statement_current,
        charges: rows
            .into_iter()
            .map(|charge| ChargeRow {
                id: charge.id,
                product_name: product_names
                    .get(&charge.product_id)
                    .cloned()
                    .unwrap_or_else(|| "Produto".to_owned()),
                quantity: charge.quantidade.to_string(),
                unit_price: charge.valor_unitario.to_string(),
                total: charge.valor_total.to_string(),
            })
            .collect(),
    }
}

fn status_bar(cards: &[ApartmentCard]) -> StatusBar {
    let numbers = |status: &str| {
        cards
            .iter()
            .filter(|card| card.status == status)
            .map(|card| card.number.clone())
            .collect::<Vec<_>>()
    };
    let available_numbers = numbers("disponivel");
    let occupied_numbers = numbers("ocupado");
    let cleaning_numbers = numbers("limpeza");
    let maintenance_numbers = numbers("manutencao");
    let active_numbers = cards
        .iter()
        .filter(|card| card.situation == "ativo")
        .map(|card| card.number.clone())
        .collect::<Vec<_>>();

    StatusBar {
        available: available_numbers.len(),
        occupied: occupied_numbers.len(),
        cleaning: cleaning_numbers.len(),
        maintenance: maintenance_numbers.len(),
        active: active_numbers.len(),
        available_numbers,
        occupied_numbers,
        cleaning_numbers,
        maintenance_numbers,
        active_numbers,
    }
}

fn status_value(status: crate::models::ApartmentStatus) -> &'static str {
    match status {
        crate::models::ApartmentStatus::Disponivel => "disponivel",
        crate::models::ApartmentStatus::Ocupado => "ocupado",
        crate::models::ApartmentStatus::Limpeza => "limpeza",
        crate::models::ApartmentStatus::Manutencao => "manutencao",
    }
}

fn format_when(timestamp: &Timestamp) -> String {
    timestamp
        .in_tz("America/Sao_Paulo")
        .expect("fuso de Brasília")
        .format("%d/%m/%Y %H:%M")
        .to_string()
}
