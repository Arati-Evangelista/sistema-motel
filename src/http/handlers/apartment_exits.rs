use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::InvalidInput;
use serde::Deserialize;

use crate::actions::finance::{
    CreateTitleInput, create_title_with_installments, ensure_company_id, find_or_create_category,
};
use crate::actions::governance as governance_actions;
use crate::domain::{CashRegisterTotals, apply_cashflow_movement};
use crate::models::{
    Apartment, ApartmentCharge, ApartmentMovement, ApartmentMovementKind, ApartmentStatus, ApartmentStay,
    ApartmentStayStatus, CashRegister, CashRegisterStatus, CashflowOrigin, CashflowTransaction,
    CashflowTransactionKind, FinancialCategoryKind, FinancialTitleKind, GovernanceLogKind, PaymentMethod, User,
};
use crate::support::{local_time, statement};

#[derive(Deserialize)]
struct PaymentPartInput {
    forma_pagamento: String,
    valor: Decimal,
    modalidade_credito: Option<String>,
    parcelas: Option<u8>,
}

struct ResolvedPaymentPart {
    method: PaymentMethod,
    amount: Decimal,
    credit_note: Option<String>,
    credit_installments: Option<i32>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreExit {
    #[validate(
        required.message("Informe a data e hora de saída."),
        date_format("%Y-%m-%dT%H:%M").message("Informe uma data e hora de saída válidas."),
    )]
    pub data_saida: String,
    #[validate(required.message("Informe a forma de pagamento."))]
    pub forma_pagamento: String,
    pub valor_pago: Option<Decimal>,
    pub pagamentos_json: Option<String>,
    pub diferenca_acao: Option<String>,
    #[validate(max_length(255).message("Informe no máximo 255 caracteres."))]
    pub diferenca_motivo: Option<String>,
    pub vencimento_restante: Option<Date>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    mut apartment: Apartment,
    Valid(form): Valid<StoreExit>,
) -> laravel::Result<Redirect> {
    if apartment.status != ApartmentStatus::Ocupado {
        return Err(InvalidInput::new()
            .with("saida", "A saída só é permitida com o apartamento ocupado.")
            .into());
    }

    let mut stay = active_stay(apartment.id).await?;
    if stay.extrato_impresso_em.is_none() {
        return Err(InvalidInput::new()
            .with("saida", "Imprima o extrato antes de registrar a saída.")
            .into());
    }
    let data_saida = local_time::parse_input(&form.data_saida, "data_saida")?;
    if data_saida <= stay.data_entrada {
        return Err(InvalidInput::new()
            .with("data_saida", "A saída precisa ser depois da entrada.")
            .into());
    }
    let charges = ApartmentCharge::query()
        .filter(ApartmentCharge::apartment_stay_id.eq(stay.id))
        .get()
        .await?;
    if !statement::is_current(&stay, &charges, &data_saida) {
        return Err(InvalidInput::new()
            .with(
                "saida",
                "Reimprima o extrato. A diária, os lançamentos ou a saída mudaram depois da impressão.",
            )
            .into());
    }

    let valor_hospedagem = statement::lodging_amount(&stay, &data_saida);
    let valor_consumo = stay.valor_lancamentos.clone().round(2);
    let valor_total = (valor_hospedagem.clone() + valor_consumo.clone()).round(2);
    let apartment_id = apartment.id;
    let stay_id = stay.id;

    let mut raw_payments = parse_payments(&form, &valor_total)?;
    let total_informado = raw_payments
        .iter()
        .fold(Decimal::from(0), |acc, part| (acc + part.amount.clone()).round(2));

    let mut pending_receivable = Decimal::from(0);
    let mut discount_amount = Decimal::from(0);
    let mut receivable_counterparty: Option<String> = None;
    let mut discount_note: Option<String> = None;

    if total_informado > valor_total {
        let change = (total_informado.clone() - valor_total.clone()).round(2);
        let cash_paid = raw_payments
            .iter()
            .filter(|part| part.method == PaymentMethod::Dinheiro)
            .fold(Decimal::from(0), |acc, part| (acc + part.amount.clone()).round(2));
        if cash_paid < change {
            return Err(InvalidInput::new()
                .with(
                    "valor_pago",
                    "O valor informado excede o total. Troco só é permitido para pagamentos em dinheiro.",
                )
                .into());
        }
        let mut remaining_change = change;
        for part in &mut raw_payments {
            if part.method != PaymentMethod::Dinheiro || remaining_change <= Decimal::from(0) {
                continue;
            }
            let deduct = if part.amount >= remaining_change {
                remaining_change.clone()
            } else {
                part.amount.clone()
            };
            part.amount = (part.amount.clone() - deduct.clone()).round(2);
            remaining_change = (remaining_change - deduct).round(2);
        }
        raw_payments.retain(|part| part.amount > Decimal::from(0));
    } else if total_informado < valor_total {
        let diff = (valor_total.clone() - total_informado.clone()).round(2);
        match form.diferenca_acao.as_deref() {
            Some("desconto") => {
                discount_amount = diff;
                let reason = form
                    .diferenca_motivo
                    .as_deref()
                    .map(str::trim)
                    .filter(|value| !value.is_empty());
                discount_note = Some(match reason {
                    Some(reason) => format!("Desconto de R$ {discount_amount}: {reason}"),
                    None => format!("Desconto concedido de R$ {discount_amount}"),
                });
            }
            Some("conta_receber") => {
                pending_receivable = diff;
                let payer = form
                    .diferenca_motivo
                    .as_deref()
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .map(str::to_owned)
                    .or_else(|| {
                        let name = stay.nome.trim();
                        if name.is_empty() { None } else { Some(name.to_owned()) }
                    })
                    .ok_or_else(|| {
                        InvalidInput::new().with(
                            "diferenca_motivo",
                            "Informe o nome do cliente/pagador para lançar o saldo restante em Contas a Receber.",
                        )
                    })?;
                receivable_counterparty = Some(payer);
            }
            _ => {
                return Err(InvalidInput::new()
                    .with(
                        "valor_pago",
                        "O valor informado é menor que o total. Adicione outra forma de pagamento, aplique desconto ou lance o restante em Contas a Receber.",
                    )
                    .into());
            }
        }
    }

    let forma_pagamento = if raw_payments.len() > 1 {
        "misto".to_owned()
    } else {
        form.forma_pagamento
    };
    let effective_stay_total = if discount_amount > Decimal::from(0) {
        (valor_total.clone() - discount_amount.clone()).round(2)
    } else {
        valor_total.clone()
    };
    let company_id = ensure_company_id(&user).await?;
    let data_competencia: Date = form.data_saida[..10]
        .parse()
        .map_err(|_| InvalidInput::new().with("data_saida", "Informe uma data de saída válida."))?;
    let guest_name = stay.nome.trim().to_owned();
    let apartment_number = apartment.numero.clone();
    let description = if guest_name.is_empty() {
        format!("Hospedagem Apto {apartment_number}")
    } else {
        format!("Hospedagem de {guest_name}")
    };
    let due_date_remaining = form.vencimento_restante.unwrap_or_else(laravel::time::today);
    let user_id = user.id;

    laravel::db::transaction(async move |_| {
        update!(stay {
            status: ApartmentStayStatus::Finalizada,
            data_saida: Some(data_saida),
            forma_pagamento: Some(forma_pagamento),
            valor_hospedagem: valor_hospedagem.clone(),
            valor_total: effective_stay_total,
        })
        .await?;
        create!(ApartmentMovement {
            apartment_id,
            apartment_stay_id: stay_id,
            tipo: ApartmentMovementKind::Diaria,
            valor: valor_hospedagem,
            data_movimento: data_saida,
        })
        .await?;
        create!(ApartmentMovement {
            apartment_id,
            apartment_stay_id: stay_id,
            tipo: ApartmentMovementKind::Consumo,
            valor: valor_consumo,
            data_movimento: data_saida,
        })
        .await?;
        update!(apartment {
            status: ApartmentStatus::Limpeza
        })
        .await?;
        governance_actions::open_log(apartment_id, GovernanceLogKind::Limpeza, Some(user_id), None).await?;
        let category = find_or_create_category(company_id, "Hospedagem", FinancialCategoryKind::Receita).await?;
        let mut cash_register = CashRegister::query()
            .filter(CashRegister::company_id.eq(company_id) & CashRegister::status.eq(CashRegisterStatus::Aberto))
            .lock_for_update()
            .first()
            .await?;
        let cash_register_id = cash_register.as_ref().map(|register| register.id);
        for part in raw_payments {
            if part.amount <= Decimal::from(0) {
                continue;
            }
            if part.method == PaymentMethod::Credito {
                let installments = part.credit_installments.unwrap_or(1);
                let counterparty = if guest_name.is_empty() {
                    "Cartão de Crédito".to_owned()
                } else {
                    format!("Cartão de Crédito — {guest_name}")
                };
                let label = match part.credit_note {
                    Some(ref credit) => format!("{description} ({credit})"),
                    None => description.clone(),
                };
                create_title_with_installments(CreateTitleInput {
                    company_id,
                    user_id,
                    financial_category_id: category.id,
                    supplier_id: None,
                    stock_movement_id: None,
                    tipo: FinancialTitleKind::Receber,
                    contraparte: counterparty,
                    descricao: label,
                    numero_documento: Some(format!("CREDITO-{stay_id}")),
                    valor_total: part.amount,
                    quantidade_parcelas: installments,
                    primeiro_vencimento: data_competencia.plus(1.months()),
                    observacoes: discount_note.clone(),
                })
                .await?;
                continue;
            }
            if let Some(register) = cash_register.as_mut() {
                let totals = apply_cashflow_movement(
                    &CashRegisterTotals {
                        entradas: register.total_entradas_sistema.clone(),
                        saidas: register.total_saidas_sistema.clone(),
                        dinheiro_esperado: register.saldo_esperado_dinheiro.clone(),
                    },
                    CashflowTransactionKind::Entrada,
                    part.method,
                    part.amount.clone(),
                );
                update!(register {
                    total_entradas_sistema: totals.entradas,
                    total_saidas_sistema: totals.saidas,
                    saldo_esperado_dinheiro: totals.dinheiro_esperado,
                })
                .await?;
            }
            let note = match (part.credit_note, discount_note.as_deref()) {
                (Some(credit), Some(discount)) => Some(format!("{credit} · {discount}")),
                (Some(credit), None) => Some(credit),
                (None, Some(discount)) => Some(discount.to_owned()),
                (None, None) => None,
            };
            create!(CashflowTransaction {
                company_id,
                cash_register_id,
                financial_category_id: Some(category.id),
                stay_id: Some(stay_id),
                user_id,
                tipo: CashflowTransactionKind::Entrada,
                origem: CashflowOrigin::Estadia,
                descricao: description.clone(),
                valor: part.amount,
                forma_pagamento: part.method,
                data_competencia,
                pago_em: Some(laravel::now().timestamp()),
                observacoes: note,
            })
            .await?;
        }

        if pending_receivable > Decimal::from(0)
            && let Some(counterparty) = receivable_counterparty
        {
            create_title_with_installments(CreateTitleInput {
                company_id,
                user_id,
                financial_category_id: category.id,
                supplier_id: None,
                stock_movement_id: None,
                tipo: FinancialTitleKind::Receber,
                contraparte: counterparty,
                descricao: format!("Saldo restante — {description}"),
                numero_documento: Some(format!("ESTADIA-{stay_id}")),
                valor_total: pending_receivable,
                quantidade_parcelas: 1,
                primeiro_vencimento: due_date_remaining,
                observacoes: Some(format!("Saldo pendente da hospedagem #{stay_id}")),
            })
            .await?;
        }

        Ok(())
    })
    .await?;

    Ok(Redirect::to("/apartamentos").with("status", "Saída registrada. Apartamento em limpeza."))
}

fn parse_payment_method(value: &str) -> laravel::Result<PaymentMethod> {
    match value {
        "pix" => Ok(PaymentMethod::Pix),
        "credito" | "cartao_credito" => Ok(PaymentMethod::Credito),
        "debito" | "cartao_debito" => Ok(PaymentMethod::Debito),
        "dinheiro" => Ok(PaymentMethod::Dinheiro),
        "transferencia" => Ok(PaymentMethod::Transferencia),
        _ => Err(InvalidInput::new()
            .with("forma_pagamento", "Escolha uma forma de pagamento válida.")
            .into()),
    }
}

fn parse_payments(form: &StoreExit, valor_total: &Decimal) -> laravel::Result<Vec<ResolvedPaymentPart>> {
    if let Some(raw_json) = form
        .pagamentos_json
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        let parsed: Vec<PaymentPartInput> = serde_json::from_str(raw_json)
            .map_err(|_| InvalidInput::new().with("valor_pago", "Informe valores válidos para o pagamento."))?;
        if parsed.is_empty() {
            return Err(InvalidInput::new()
                .with("valor_pago", "Informe ao menos uma forma de pagamento.")
                .into());
        }
        let mut items = Vec::with_capacity(parsed.len());
        for part in parsed {
            let method = parse_payment_method(&part.forma_pagamento)?;
            let amount = part.valor.round(2);
            if amount < Decimal::from(0) {
                return Err(InvalidInput::new()
                    .with("valor_pago", "O valor pago não pode ser negativo.")
                    .into());
            }
            let (credit_note, credit_installments) = if method == PaymentMethod::Credito {
                match part.modalidade_credito.as_deref() {
                    Some("parcelado") => {
                        let parcels = part.parcelas.unwrap_or(0);
                        if !(2..=12).contains(&parcels) {
                            return Err(InvalidInput::new()
                                .with(
                                    "forma_pagamento",
                                    "Informe a quantidade de parcelas do cartão de crédito (de 2x a 12x).",
                                )
                                .into());
                        }
                        (
                            Some(format!("Cartão de crédito parcelado em {parcels}x")),
                            Some(i32::from(parcels)),
                        )
                    }
                    Some("a_vista") | None => (Some("Cartão de crédito à vista".to_owned()), Some(1)),
                    Some(_) => {
                        return Err(InvalidInput::new()
                            .with(
                                "forma_pagamento",
                                "Selecione se o cartão de crédito é à vista ou parcelado.",
                            )
                            .into());
                    }
                }
            } else {
                (None, None)
            };
            if amount > Decimal::from(0) {
                items.push(ResolvedPaymentPart {
                    method,
                    amount,
                    credit_note,
                    credit_installments,
                });
            }
        }
        return Ok(items);
    }

    let method = parse_payment_method(&form.forma_pagamento)?;
    let amount = form.valor_pago.clone().unwrap_or_else(|| valor_total.clone()).round(2);
    if amount < Decimal::from(0) {
        return Err(InvalidInput::new()
            .with("valor_pago", "O valor pago não pode ser negativo.")
            .into());
    }
    if amount == Decimal::from(0) {
        return Ok(Vec::new());
    }
    let (credit_note, credit_installments) = if method == PaymentMethod::Credito {
        (Some("Cartão de crédito à vista".to_owned()), Some(1))
    } else {
        (None, None)
    };
    Ok(vec![ResolvedPaymentPart {
        method,
        amount,
        credit_note,
        credit_installments,
    }])
}

pub(crate) async fn active_stay(apartment_id: u64) -> laravel::Result<ApartmentStay> {
    ApartmentStay::query()
        .filter(ApartmentStay::apartment_id.eq(apartment_id))
        .filter(ApartmentStay::status.eq(ApartmentStayStatus::Ativa))
        .first()
        .await?
        .ok_or_else(|| {
            InvalidInput::new()
                .with("saida", "Não há entrada em aberto neste apartamento.")
                .into()
        })
}
