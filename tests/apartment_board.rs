use app::models::{
    Apartment, ApartmentMovement, ApartmentMovementKind, ApartmentStatus, ApartmentStay, Company, Product,
};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_open_the_apartment_board(app: Application) {
    app.get("/apartamentos").await.assert_redirect_to("/");
}

async fn company_user(_app: &Application) -> laravel::Result<(Company, app::models::User)> {
    let company = create!(Company {
        nome: "Empresa do motel",
    })
    .await?;
    let mut user = app::models::User::factory().create().await?;
    update!(user {
        company_id: Some(company.id),
    })
    .await?;
    Ok((company, user))
}

#[laravel::test]
async fn operators_can_check_in_post_charges_and_check_out(app: Application) -> laravel::Result<()> {
    let (company, user) = company_user(&app).await?;
    app.post("/financeiro/caixa/abrir")
        .acting_as(&user)
        .form([("saldo_inicial", "0.00")])
        .await
        .assert_redirect_to("/financeiro");
    let mut apartment = Apartment::factory().create().await?;
    update!(apartment {
        valor_diaria: "100.00".parse::<Decimal>()?,
        minutos: 120,
    })
    .await?;
    let mut product = Product::factory().create().await?;
    let stock: Decimal = "8".parse()?;
    update!(product {
        estoque_atual: stock.clone(),
        ativo: true
    })
    .await?;
    let product_id = product.id.to_string();

    app.post(&format!("/apartamentos/{}/entradas", apartment.id))
        .acting_as(&user)
        .form([
            ("nome", "Maria Silva"),
            ("documento", "12345678900"),
            ("telefone", "11999998888"),
            ("placa", "ABC1D23"),
            ("pessoas", "2"),
            ("data_entrada", "2026-12-08T10:00"),
        ])
        .await
        .assert_redirect_to("/apartamentos");

    app.assert_database_has(
        "apartment_stays",
        json!({
            "apartment_id": apartment.id,
            "nome": "Maria Silva",
            "documento": "12345678900",
            "status": "ativa",
        }),
    )
    .await;

    let occupied = Apartment::find_or_fail(apartment.id).await?;
    assert_eq!(occupied.status, ApartmentStatus::Ocupado);

    app.post(&format!("/apartamentos/{}/lancamentos", apartment.id))
        .acting_as(&user)
        .form([("product_id", product_id.as_str()), ("quantidade", "2")])
        .await
        .assert_redirect_to("/apartamentos");

    let product = Product::find_or_fail(product.id).await?;
    assert_eq!(product.estoque_atual, (stock - Decimal::from(2)).round(3));

    app.get("/apartamentos")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Operacao/Apartamentos")
        .equals("apartments.0.status", "ocupado")
        .equals("statusBar.occupied", 1)
        .has("apartments.0.stay.charges");

    app.post(&format!("/apartamentos/{}/saidas", apartment.id))
        .acting_as(&user)
        .from("/apartamentos")
        .form([("data_saida", "2026-12-08T12:00"), ("forma_pagamento", "pix")])
        .await
        .assert_invalid(&["saida"]);

    app.post(&format!("/apartamentos/{}/extratos", apartment.id))
        .acting_as(&user)
        .form([("data_saida", "2026-12-08T12:00")])
        .await
        .assert_redirect_to("/apartamentos");

    app.post(&format!("/apartamentos/{}/saidas", apartment.id))
        .acting_as(&user)
        .form([("data_saida", "2026-12-08T12:00"), ("forma_pagamento", "pix")])
        .await
        .assert_redirect_to("/apartamentos");

    let cleaning = Apartment::find_or_fail(apartment.id).await?;
    assert_eq!(cleaning.status, ApartmentStatus::Limpeza);
    app.assert_database_has(
        "financial_transactions",
        json!({
            "company_id": company.id,
            "tipo": "entrada",
            "origem": "estadia",
            "forma_pagamento": "pix",
        }),
    )
    .await;

    let stay = ApartmentStay::query()
        .filter(ApartmentStay::apartment_id.eq(apartment.id))
        .first()
        .await?
        .expect("estadia");
    assert_eq!(stay.forma_pagamento.as_deref(), Some("pix"));
    assert!(stay.extrato_impresso_em.is_some());
    assert_eq!(stay.valor_hospedagem, "100.00".parse::<Decimal>()?);
    assert_eq!(
        stay.valor_total,
        (stay.valor_hospedagem.clone() + stay.valor_lancamentos.clone()).round(2)
    );
    let movements = ApartmentMovement::query()
        .filter(ApartmentMovement::apartment_stay_id.eq(stay.id))
        .get()
        .await?;
    assert!(
        movements.iter().any(|movement| {
            movement.tipo == ApartmentMovementKind::Diaria && movement.valor == stay.valor_hospedagem
        })
    );
    assert!(movements.iter().any(|movement| {
        movement.tipo == ApartmentMovementKind::Consumo && movement.valor == stay.valor_lancamentos
    }));
    let register = app::models::CashRegister::query()
        .filter(app::models::CashRegister::company_id.eq(company.id))
        .first()
        .await?
        .expect("caixa");
    assert_eq!(register.saldo_esperado_dinheiro.to_string(), "0.00");
    assert_eq!(
        register.total_entradas_sistema.to_string(),
        stay.valor_total.to_string()
    );

    Ok(())
}

#[laravel::test]
async fn checkout_stays_blocked_until_the_printed_statement_matches(app: Application) -> laravel::Result<()> {
    let (_company, user) = company_user(&app).await?;
    let mut apartment = Apartment::factory().create().await?;
    update!(apartment {
        valor_diaria: "100.00".parse::<Decimal>()?,
        minutos: 120,
    })
    .await?;
    let mut product = Product::factory().create().await?;
    update!(product {
        ativo: true,
        estoque_atual: "5".parse::<Decimal>()?
    })
    .await?;

    app.post(&format!("/apartamentos/{}/entradas", apartment.id))
        .acting_as(&user)
        .form([
            ("nome", "João Souza"),
            ("documento", "98765432100"),
            ("telefone", "11988887777"),
            ("placa", "XYZ9A87"),
            ("pessoas", "1"),
            ("data_entrada", "2026-12-08T10:00"),
        ])
        .await
        .assert_redirect_to("/apartamentos");

    app.post(&format!("/apartamentos/{}/extratos", apartment.id))
        .acting_as(&user)
        .form([("data_saida", "2026-12-08T12:00")])
        .await
        .assert_redirect_to("/apartamentos");

    app.post(&format!("/apartamentos/{}/lancamentos", apartment.id))
        .acting_as(&user)
        .form([("product_id", product.id.to_string().as_str()), ("quantidade", "1")])
        .await
        .assert_redirect_to("/apartamentos");

    app.post(&format!("/apartamentos/{}/saidas", apartment.id))
        .acting_as(&user)
        .form([("data_saida", "2026-12-08T12:00"), ("forma_pagamento", "dinheiro")])
        .await
        .assert_invalid(&["saida"]);

    app.post(&format!("/apartamentos/{}/extratos", apartment.id))
        .acting_as(&user)
        .form([("data_saida", "2026-12-08T12:00")])
        .await
        .assert_redirect_to("/apartamentos");

    let mut stay = ApartmentStay::query()
        .filter(ApartmentStay::apartment_id.eq(apartment.id))
        .first()
        .await?
        .expect("estadia");
    update!(stay {
        valor_diaria: "150.00".parse::<Decimal>()?
    })
    .await?;

    app.post(&format!("/apartamentos/{}/saidas", apartment.id))
        .acting_as(&user)
        .form([("data_saida", "2026-12-08T12:00"), ("forma_pagamento", "pix")])
        .await
        .assert_invalid(&["saida"]);

    app.post(&format!("/apartamentos/{}/extratos", apartment.id))
        .acting_as(&user)
        .form([("data_saida", "2026-12-08T12:00")])
        .await
        .assert_redirect_to("/apartamentos");

    app.post(&format!("/apartamentos/{}/saidas", apartment.id))
        .acting_as(&user)
        .form([("data_saida", "2026-12-08T12:00"), ("forma_pagamento", "pix")])
        .await
        .assert_redirect_to("/apartamentos");

    Ok(())
}

#[laravel::test]
async fn operators_can_check_in_without_guest_identification(app: Application) -> laravel::Result<()> {
    let (_company, user) = company_user(&app).await?;
    let apartment = Apartment::factory()
        .state(|builder, _| builder.status(ApartmentStatus::Disponivel))
        .create()
        .await?;

    app.post(format!("/apartamentos/{}/entradas", apartment.id))
        .acting_as(&user)
        .form([("data_entrada", "2026-12-09T21:00"), ("pessoas", "2")])
        .await
        .assert_redirect_to("/apartamentos");

    let stay = ApartmentStay::query()
        .filter(ApartmentStay::apartment_id.eq(apartment.id))
        .first()
        .await?
        .expect("estadia anônima criada");
    assert!(stay.nome.is_empty());
    assert!(stay.documento.is_empty());
    assert!(stay.telefone.is_empty());
    assert!(stay.placa.is_none());

    app.post(format!("/apartamentos/{}/extratos", apartment.id))
        .acting_as(&user)
        .form([("data_saida", "2026-12-09T23:00")])
        .await
        .assert_redirect_to("/apartamentos");

    app.post(format!("/apartamentos/{}/saidas", apartment.id))
        .acting_as(&user)
        .form([("data_saida", "2026-12-09T23:00"), ("forma_pagamento", "dinheiro")])
        .await
        .assert_redirect_to("/apartamentos");

    Ok(())
}

#[laravel::test]
async fn checkout_handles_mixed_payments_change_and_remaining_receivable(app: Application) -> laravel::Result<()> {
    let (company, user) = company_user(&app).await?;
    let apartment = Apartment::factory()
        .state(|builder, _| {
            builder
                .status(ApartmentStatus::Disponivel)
                .valor_diaria("100.00".parse::<Decimal>().expect("decimal"))
                .minutos(180)
        })
        .create()
        .await?;

    app.post("/financeiro/caixa/abrir")
        .acting_as(&user)
        .form([("saldo_inicial", "50.00")])
        .await
        .assert_redirect_to("/financeiro");

    app.post(format!("/apartamentos/{}/entradas", apartment.id))
        .acting_as(&user)
        .form([("data_entrada", "2026-12-09T20:00"), ("pessoas", "2")])
        .await
        .assert_redirect_to("/apartamentos");

    app.post(format!("/apartamentos/{}/extratos", apartment.id))
        .acting_as(&user)
        .form([("data_saida", "2026-12-09T22:00")])
        .await
        .assert_redirect_to("/apartamentos");

    // Valor menor sem tratamento deve ser bloqueado
    app.post(format!("/apartamentos/{}/saidas", apartment.id))
        .acting_as(&user)
        .form([
            ("data_saida", "2026-12-09T22:00"),
            ("forma_pagamento", "pix"),
            ("valor_pago", "60.00"),
        ])
        .await
        .assert_invalid(&["valor_pago"]);

    // Valor maior em Pix (sem dinheiro para troco) deve ser bloqueado
    app.post(format!("/apartamentos/{}/saidas", apartment.id))
        .acting_as(&user)
        .form([
            ("data_saida", "2026-12-09T22:00"),
            ("forma_pagamento", "pix"),
            ("valor_pago", "120.00"),
        ])
        .await
        .assert_invalid(&["valor_pago"]);

    // Pagamento misto (Pix R$ 40 + Dinheiro R$ 30) + R$ 30 em Contas a Receber
    let mixed = r#"[{"forma_pagamento":"pix","valor":"40.00"},{"forma_pagamento":"dinheiro","valor":"30.00"}]"#;
    app.post(format!("/apartamentos/{}/saidas", apartment.id))
        .acting_as(&user)
        .form([
            ("data_saida", "2026-12-09T22:00"),
            ("forma_pagamento", "pix"),
            ("pagamentos_json", mixed),
            ("diferenca_acao", "conta_receber"),
            ("diferenca_motivo", "João Conveniado"),
            ("vencimento_restante", "2026-12-20"),
        ])
        .await
        .assert_redirect_to("/apartamentos");

    let register = app::models::CashRegister::query()
        .filter(app::models::CashRegister::company_id.eq(company.id))
        .first()
        .await?
        .expect("caixa");
    assert_eq!(register.total_entradas_sistema.to_string(), "70.00");
    assert_eq!(register.saldo_esperado_dinheiro.to_string(), "80.00");

    let receivable = app::models::FinancialTitle::query()
        .filter(
            app::models::FinancialTitle::company_id.eq(company.id)
                & app::models::FinancialTitle::tipo.eq(app::models::FinancialTitleKind::Receber),
        )
        .first()
        .await?
        .expect("conta a receber criada para o saldo restante");
    assert_eq!(receivable.valor_total.to_string(), "30.00");
    assert_eq!(receivable.contraparte, "João Conveniado");

    Ok(())
}

#[laravel::test]
async fn checkout_records_credit_card_installment_modality(app: Application) -> laravel::Result<()> {
    let (company, user) = company_user(&app).await?;
    let apartment = Apartment::factory()
        .state(|builder, _| {
            builder
                .status(ApartmentStatus::Disponivel)
                .valor_diaria("150.00".parse::<Decimal>().expect("decimal"))
                .minutos(180)
        })
        .create()
        .await?;

    app.post(format!("/apartamentos/{}/entradas", apartment.id))
        .acting_as(&user)
        .form([("data_entrada", "2026-12-09T20:00"), ("pessoas", "2")])
        .await
        .assert_redirect_to("/apartamentos");

    app.post(format!("/apartamentos/{}/extratos", apartment.id))
        .acting_as(&user)
        .form([("data_saida", "2026-12-09T22:00")])
        .await
        .assert_redirect_to("/apartamentos");

    let credit_3x = r#"[{"forma_pagamento":"credito","valor":"150.00","modalidade_credito":"parcelado","parcelas":3}]"#;
    app.post(format!("/apartamentos/{}/saidas", apartment.id))
        .acting_as(&user)
        .form([
            ("data_saida", "2026-12-09T22:00"),
            ("forma_pagamento", "credito"),
            ("pagamentos_json", credit_3x),
        ])
        .await
        .assert_redirect_to("/apartamentos");

    let title = app::models::FinancialTitle::query()
        .filter(
            app::models::FinancialTitle::company_id.eq(company.id)
                & app::models::FinancialTitle::tipo.eq(app::models::FinancialTitleKind::Receber),
        )
        .first()
        .await?
        .expect("conta a receber criada para cartão de crédito");
    assert_eq!(title.quantidade_parcelas, 3);
    assert_eq!(title.valor_total.to_string(), "150.00");
    assert!(title.descricao.contains("Cartão de crédito parcelado em 3x"));

    let installments = app::models::FinancialInstallment::query()
        .filter(app::models::FinancialInstallment::financial_title_id.eq(title.id))
        .order_by(app::models::FinancialInstallment::numero_parcela)
        .get()
        .await?;
    assert_eq!(installments.len(), 3);
    assert_eq!(installments[0].valor_original.to_string(), "50.00");
    assert_eq!(installments[0].data_vencimento.to_string(), "2027-01-09");
    assert_eq!(installments[1].data_vencimento.to_string(), "2027-02-09");
    assert_eq!(installments[2].data_vencimento.to_string(), "2027-03-09");

    Ok(())
}

#[laravel::test]
async fn apartment_board_flags_occupied_apartments_nearing_next_daily_rate(app: Application) -> laravel::Result<()> {
    let (_company, mut user) = company_user(&app).await?;
    let apartment = Apartment::factory()
        .state(|builder, _| {
            builder
                .status(ApartmentStatus::Disponivel)
                .valor_diaria("100.00".parse::<Decimal>().expect("decimal"))
                .minutos(120)
        })
        .create()
        .await?;

    let entered_at = laravel::now() - 105.minutes();
    let entered_at_input = app::support::local_time::format_input(&entered_at.timestamp());

    app.post(format!("/apartamentos/{}/entradas", apartment.id))
        .acting_as(&user)
        .form([("data_entrada", entered_at_input.as_str()), ("pessoas", "2")])
        .await
        .assert_redirect_to("/apartamentos");

    update!(user {
        daily_alert_minutes: 20,
    })
    .await?;

    app.get("/apartamentos")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("dailyAlertMinutes", 20)
        .equals("apartments.0.stay.minutesToNextDaily", 15)
        .equals("apartments.0.stay.dailyAlert", true);

    update!(user {
        daily_alert_minutes: 10,
    })
    .await?;

    app.get("/apartamentos")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("dailyAlertMinutes", 10)
        .equals("apartments.0.stay.dailyAlert", false);

    update!(user { daily_alert_minutes: 0 }).await?;

    app.get("/apartamentos")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("dailyAlertMinutes", 0)
        .equals("apartments.0.stay.dailyAlert", false);

    Ok(())
}
