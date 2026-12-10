use app::models::{
    CashRegister, CashRegisterStatus, CashflowOrigin, CashflowTransaction, CashflowTransactionKind, Company,
    FinancialCategory, FinancialCategoryKind, FinancialInstallment, FinancialInstallmentStatus, FinancialTitle,
    FinancialTitleKind, PaymentMethod, User,
};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

async fn company_user(_app: &Application) -> laravel::Result<(Company, User)> {
    let company = create!(Company {
        nome: "Empresa financeira",
    })
    .await?;
    let mut user = User::factory().create().await?;
    update!(user {
        company_id: Some(company.id),
    })
    .await?;
    Ok((company, user))
}

#[laravel::test]
async fn guests_cannot_access_finance_pages(app: Application) {
    for path in [
        "/financeiro",
        "/financeiro/contas-pagar",
        "/financeiro/contas-receber",
        "/financeiro/categorias",
        "/financeiro/relatorios",
    ] {
        app.get(path).await.assert_redirect_to("/");
    }
}

#[laravel::test]
async fn users_can_open_move_delete_and_close_cash_register(app: Application) -> laravel::Result<()> {
    let (company, user) = company_user(&app).await?;
    let category = create!(FinancialCategory {
        company_id: company.id,
        nome: "Sangrias",
        tipo: FinancialCategoryKind::Despesa,
        ativo: true,
    })
    .await?;
    let category_id = category.id.to_string();
    let today = laravel::time::today().to_string();

    app.post("/financeiro/caixa/abrir")
        .acting_as(&user)
        .form([("saldo_inicial", "100.00")])
        .await
        .assert_redirect_to("/financeiro");

    app.post("/financeiro/lancamentos")
        .acting_as(&user)
        .form([
            ("tipo", "sangria"),
            ("financial_category_id", category_id.as_str()),
            ("descricao", "Retirada para troco"),
            ("valor", "20.00"),
            ("forma_pagamento", "dinheiro"),
            ("data_competencia", today.as_str()),
            ("movimentar_caixa_aberto", "1"),
        ])
        .await
        .assert_redirect_to("/financeiro");

    let register = CashRegister::query()
        .filter(CashRegister::company_id.eq(company.id))
        .first()
        .await?
        .expect("caixa aberto");
    assert_eq!(register.total_saidas_sistema.to_string(), "20.00");
    assert_eq!(register.saldo_esperado_dinheiro.to_string(), "80.00");

    let movement = CashflowTransaction::query()
        .filter(CashflowTransaction::company_id.eq(company.id))
        .first()
        .await?
        .expect("sangria");
    app.delete(format!("/financeiro/lancamentos/{}", movement.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/financeiro");

    let register = CashRegister::find(register.id).await?.expect("caixa atualizado");
    assert_eq!(register.total_saidas_sistema.to_string(), "0.00");
    assert_eq!(register.saldo_esperado_dinheiro.to_string(), "100.00");

    app.post(format!("/financeiro/caixa/{}/fechar", register.id))
        .acting_as(&user)
        .form([
            ("saldo_informado_dinheiro", "98.00"),
            ("observacoes_fechamento", "Diferença de dois reais"),
        ])
        .await
        .assert_redirect_to("/financeiro");

    let register = CashRegister::find(register.id).await?.expect("caixa fechado");
    assert_eq!(register.status, CashRegisterStatus::Fechado);
    assert_eq!(register.diferenca_caixa.expect("diferença").to_string(), "-2.00");

    app.get("/financeiro")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Financeiro/FluxoCaixa")
        .has("kpis")
        .has("categorySummary")
        .has("paymentSummary")
        .has("movements")
        .has("pagination");
    Ok(())
}

#[laravel::test]
async fn accounts_payable_supports_monthly_installments_and_partial_settlements(
    app: Application,
) -> laravel::Result<()> {
    let (company, user) = company_user(&app).await?;
    let category = create!(FinancialCategory {
        company_id: company.id,
        nome: "Energia",
        tipo: FinancialCategoryKind::Despesa,
        ativo: true,
    })
    .await?;
    let category_id = category.id.to_string();
    let today = laravel::time::today().to_string();

    app.post("/financeiro/caixa/abrir")
        .acting_as(&user)
        .form([("saldo_inicial", "200.00")])
        .await
        .assert_redirect_to("/financeiro");

    app.post("/financeiro/contas-pagar")
        .acting_as(&user)
        .form([
            ("financial_category_id", category_id.as_str()),
            ("contraparte", "Companhia elétrica"),
            ("descricao", "Parcelamento fatura"),
            ("valor_total", "100.00"),
            ("quantidade_parcelas", "3"),
            ("primeiro_vencimento", "2026-01-31"),
        ])
        .await
        .assert_redirect_to("/financeiro/contas-pagar");

    let installments = FinancialInstallment::query()
        .filter(FinancialInstallment::company_id.eq(company.id))
        .order_by(FinancialInstallment::numero_parcela)
        .get()
        .await?;
    assert_eq!(installments.len(), 3);
    assert_eq!(installments[0].valor_original.to_string(), "33.33");
    assert_eq!(installments[1].data_vencimento.to_string(), "2026-02-28");
    assert_eq!(installments[2].valor_original.to_string(), "33.34");

    let first_id = installments[0].id;
    app.post(format!("/financeiro/contas-pagar/parcelas/{first_id}/baixar"))
        .acting_as(&user)
        .form([
            ("valor", "10.00"),
            ("forma_pagamento", "dinheiro"),
            ("data_pagamento", today.as_str()),
            ("movimentar_caixa_aberto", "1"),
        ])
        .await
        .assert_redirect_to("/financeiro/contas-pagar");

    let first = FinancialInstallment::find(first_id).await?.expect("parcela parcial");
    assert_eq!(first.status, FinancialInstallmentStatus::Parcial);
    assert_eq!(first.valor_pago.to_string(), "10.00");

    app.post(format!("/financeiro/contas-pagar/parcelas/{first_id}/baixar"))
        .acting_as(&user)
        .form([
            ("valor", "23.33"),
            ("forma_pagamento", "pix"),
            ("data_pagamento", today.as_str()),
            ("movimentar_caixa_aberto", "1"),
        ])
        .await
        .assert_redirect_to("/financeiro/contas-pagar");

    let first = FinancialInstallment::find(first_id).await?.expect("parcela quitada");
    assert_eq!(first.status, FinancialInstallmentStatus::Pago);
    assert_eq!(first.valor_pago.to_string(), "33.33");

    let txs = CashflowTransaction::query()
        .filter(CashflowTransaction::financial_installment_id.eq(Some(first_id)))
        .get()
        .await?;
    assert_eq!(txs.len(), 2);
    assert!(txs.iter().all(|tx| tx.tipo == CashflowTransactionKind::Saida));
    assert!(txs.iter().all(|tx| tx.origem == CashflowOrigin::ContaPagar));

    let register = CashRegister::query()
        .filter(CashRegister::company_id.eq(company.id))
        .first()
        .await?
        .expect("caixa");
    assert_eq!(register.total_saidas_sistema.to_string(), "33.33");
    assert_eq!(register.saldo_esperado_dinheiro.to_string(), "190.00");

    app.get("/financeiro/contas-pagar")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Financeiro/ContasPagar")
        .has("installments")
        .has("summary")
        .has("pagination");
    Ok(())
}

#[laravel::test]
async fn accounts_receivable_works_without_open_cash_register_and_supports_crud(
    app: Application,
) -> laravel::Result<()> {
    let (company, user) = company_user(&app).await?;
    let category = create!(FinancialCategory {
        company_id: company.id,
        nome: "Convênios",
        tipo: FinancialCategoryKind::Receita,
        ativo: true,
    })
    .await?;
    let category_id = category.id.to_string();
    let today = laravel::time::today().to_string();

    app.post("/financeiro/contas-receber")
        .acting_as(&user)
        .form([
            ("financial_category_id", category_id.as_str()),
            ("contraparte", "Empresa Parceira"),
            ("descricao", "Faturamento mensal"),
            ("valor_total", "250.00"),
            ("quantidade_parcelas", "2"),
            ("primeiro_vencimento", today.as_str()),
        ])
        .await
        .assert_redirect_to("/financeiro/contas-receber");

    let installments = FinancialInstallment::query()
        .filter(FinancialInstallment::company_id.eq(company.id))
        .order_by(FinancialInstallment::numero_parcela)
        .get()
        .await?;
    assert_eq!(installments.len(), 2);

    let first_id = installments[0].id;
    let second_id = installments[1].id;

    app.post(format!("/financeiro/contas-receber/parcelas/{first_id}/baixar"))
        .acting_as(&user)
        .form([
            ("valor", "50.00"),
            ("forma_pagamento", "transferencia"),
            ("data_pagamento", today.as_str()),
            ("movimentar_caixa_aberto", "1"),
        ])
        .await
        .assert_redirect_to("/financeiro/contas-receber");

    let tx = CashflowTransaction::query()
        .filter(CashflowTransaction::financial_installment_id.eq(Some(first_id)))
        .first()
        .await?
        .expect("recebimento no fluxo sem caixa aberto");
    assert_eq!(tx.cash_register_id, None);
    assert_eq!(tx.tipo, CashflowTransactionKind::Entrada);
    assert_eq!(tx.origem, CashflowOrigin::ContaReceber);
    assert_eq!(tx.forma_pagamento, PaymentMethod::Transferencia);

    app.delete(format!("/financeiro/contas-receber/{second_id}"))
        .acting_as(&user)
        .await
        .assert_redirect_to("/financeiro/contas-receber");
    assert!(FinancialInstallment::find(second_id).await?.is_none());

    app.get("/financeiro/contas-receber")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Financeiro/ContasReceber")
        .has("installments")
        .has("summary");
    Ok(())
}

#[laravel::test]
async fn financial_categories_are_scoped_to_the_authenticated_company(app: Application) -> laravel::Result<()> {
    let (company, user) = company_user(&app).await?;

    app.post("/financeiro/categorias")
        .acting_as(&user)
        .form([("nome", "Marketing"), ("tipo", "despesa"), ("ativo", "1")])
        .await
        .assert_redirect_to("/financeiro/categorias");

    app.assert_database_has(
        "financial_categories",
        json!({
            "company_id": company.id,
            "nome": "Marketing",
            "tipo": "despesa",
            "ativo": true,
        }),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn stock_purchase_creates_a_pending_account_payable(app: Application) -> laravel::Result<()> {
    let (company, user) = company_user(&app).await?;
    let product = app::models::Product::factory().create().await?;
    let product_id = product.id.to_string();

    app.post("/estoque/movimentacoes")
        .acting_as(&user)
        .form([
            ("product_id", product_id.as_str()),
            ("tipo", "entrada"),
            ("quantidade", "4"),
            ("valor_unitario", "12.50"),
            ("observacao", "Compra integrada"),
        ])
        .await
        .assert_redirect_to("/estoque/movimentacoes");

    let title = FinancialTitle::query()
        .filter(FinancialTitle::company_id.eq(company.id) & FinancialTitle::tipo.eq(FinancialTitleKind::Pagar))
        .first()
        .await?
        .expect("conta a pagar criada pela entrada de estoque");
    assert_eq!(title.valor_total.to_string(), "50.00");

    let installment = FinancialInstallment::query()
        .filter(FinancialInstallment::financial_title_id.eq(title.id))
        .first()
        .await?
        .expect("parcela pendente");
    assert_eq!(installment.status, FinancialInstallmentStatus::Pendente);
    assert_eq!(installment.valor_original.to_string(), "50.00");
    Ok(())
}

#[laravel::test]
async fn reports_page_renders_all_six_report_sections(app: Application) -> laravel::Result<()> {
    let (_company, user) = company_user(&app).await?;

    app.get("/financeiro/relatorios?tipo=completo")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Financeiro/Relatorios")
        .has("establishment")
        .has("cashflowReport")
        .has("payablesReport")
        .has("receivablesReport")
        .has("categoryReport")
        .has("paymentReport")
        .has("cashRegisterReport");
    Ok(())
}
