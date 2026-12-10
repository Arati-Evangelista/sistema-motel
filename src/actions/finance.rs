use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::time::civil::Date;
use laravel::validation::InvalidInput;

use crate::domain::{
    CashRegisterTotals, CompanyId, apply_cashflow_movement, apply_installment_settlement, reverse_cashflow_movement,
    split_installments,
};
use crate::models::{
    CashRegister, CashRegisterStatus, CashflowOrigin, CashflowTransaction, CashflowTransactionKind, Company,
    FinancialCategory, FinancialCategoryKind, FinancialInstallment, FinancialInstallmentStatus, FinancialTitle,
    FinancialTitleKind, PaymentMethod, User,
};

const DEFAULT_CATEGORIES: &[(&str, FinancialCategoryKind)] = &[
    ("Hospedagem", FinancialCategoryKind::Receita),
    ("Consumo e Serviços", FinancialCategoryKind::Receita),
    ("Suprimentos", FinancialCategoryKind::Receita),
    ("Outras receitas", FinancialCategoryKind::Receita),
    ("Compra de estoque", FinancialCategoryKind::Despesa),
    ("Sangrias", FinancialCategoryKind::Despesa),
    ("Energia e Água", FinancialCategoryKind::Despesa),
    ("Fornecedores", FinancialCategoryKind::Despesa),
    ("Manutenção", FinancialCategoryKind::Despesa),
    ("Outras despesas", FinancialCategoryKind::Despesa),
];

pub struct CreateTitleInput {
    pub company_id: u64,
    pub user_id: u64,
    pub financial_category_id: u64,
    pub supplier_id: Option<u64>,
    pub stock_movement_id: Option<u64>,
    pub tipo: FinancialTitleKind,
    pub contraparte: String,
    pub descricao: String,
    pub numero_documento: Option<String>,
    pub valor_total: Decimal,
    pub quantidade_parcelas: i32,
    pub primeiro_vencimento: Date,
    pub observacoes: Option<String>,
}

pub struct SettleInstallmentInput {
    pub company_id: u64,
    pub user_id: u64,
    pub installment_id: u64,
    pub expected_kind: FinancialTitleKind,
    pub valor: Decimal,
    pub forma_pagamento: PaymentMethod,
    pub data_pagamento: Date,
    pub movimentar_caixa_aberto: bool,
    pub observacoes: Option<String>,
}

pub async fn ensure_company_id(user: &User) -> laravel::Result<u64> {
    if let Some(company_id) = user.company_id
        && CompanyId::new(company_id).is_ok()
    {
        return Ok(company_id);
    }

    let company = match Company::query().order_by(Company::id).first().await? {
        Some(company) => company,
        None => create!(Company { nome: "Motel" }).await?,
    };

    if let Some(mut db_user) = User::find(user.id).await? {
        update!(db_user {
            company_id: Some(company.id),
        })
        .await?;
    }

    ensure_default_categories(company.id).await?;
    Ok(company.id)
}

pub async fn ensure_default_categories(company_id: u64) -> laravel::Result<()> {
    let has_any = FinancialCategory::query()
        .filter(FinancialCategory::company_id.eq(company_id))
        .exists()
        .await?;
    if has_any {
        return Ok(());
    }

    for (name, kind) in DEFAULT_CATEGORIES {
        let exists = FinancialCategory::query()
            .filter(
                FinancialCategory::company_id.eq(company_id)
                    & FinancialCategory::tipo.eq(*kind)
                    & FinancialCategory::nome.eq(*name),
            )
            .exists()
            .await?;
        if !exists {
            create!(FinancialCategory {
                company_id,
                nome: *name,
                tipo: *kind,
                ativo: true,
            })
            .await?;
        }
    }

    Ok(())
}

pub async fn find_or_create_category(
    company_id: u64,
    nome: &str,
    tipo: FinancialCategoryKind,
) -> laravel::Result<FinancialCategory> {
    if let Some(category) = FinancialCategory::query()
        .filter(
            FinancialCategory::company_id.eq(company_id)
                & FinancialCategory::tipo.eq(tipo)
                & FinancialCategory::nome.eq(nome),
        )
        .first()
        .await?
    {
        return Ok(category);
    }

    create!(FinancialCategory {
        company_id,
        nome,
        tipo,
        ativo: true,
    })
    .await
}

pub async fn validate_category(
    category_id: Option<u64>,
    company_id: u64,
    required_kind: FinancialCategoryKind,
) -> laravel::Result<Option<u64>> {
    let Some(category_id) = category_id else {
        return Ok(None);
    };
    let category = FinancialCategory::query()
        .filter(
            FinancialCategory::id.eq(category_id)
                & FinancialCategory::company_id.eq(company_id)
                & FinancialCategory::ativo.eq(true),
        )
        .first()
        .await?
        .ok_or_else(|| InvalidInput::new().with("financial_category_id", "Categoria não encontrada."))?;
    if category.tipo != required_kind {
        return Err(InvalidInput::new()
            .with(
                "financial_category_id",
                "A categoria não corresponde ao tipo de movimentação.",
            )
            .into());
    }

    Ok(Some(category.id))
}

pub async fn open_register_for_update(company_id: u64) -> laravel::Result<Option<CashRegister>> {
    CashRegister::query()
        .filter(CashRegister::company_id.eq(company_id) & CashRegister::status.eq(CashRegisterStatus::Aberto))
        .lock_for_update()
        .first()
        .await
}

pub async fn apply_register_totals(
    register: &mut CashRegister,
    kind: CashflowTransactionKind,
    payment_method: PaymentMethod,
    amount: Decimal,
) -> laravel::Result<()> {
    let totals = apply_cashflow_movement(
        &CashRegisterTotals {
            entradas: register.total_entradas_sistema.clone(),
            saidas: register.total_saidas_sistema.clone(),
            dinheiro_esperado: register.saldo_esperado_dinheiro.clone(),
        },
        kind,
        payment_method,
        amount,
    );
    update!(register {
        total_entradas_sistema: totals.entradas,
        total_saidas_sistema: totals.saidas,
        saldo_esperado_dinheiro: totals.dinheiro_esperado,
    })
    .await?;
    Ok(())
}

pub async fn reverse_register_totals(
    register: &mut CashRegister,
    kind: CashflowTransactionKind,
    payment_method: PaymentMethod,
    amount: Decimal,
) -> laravel::Result<()> {
    let totals = reverse_cashflow_movement(
        &CashRegisterTotals {
            entradas: register.total_entradas_sistema.clone(),
            saidas: register.total_saidas_sistema.clone(),
            dinheiro_esperado: register.saldo_esperado_dinheiro.clone(),
        },
        kind,
        payment_method,
        amount,
    );
    update!(register {
        total_entradas_sistema: totals.entradas,
        total_saidas_sistema: totals.saidas,
        saldo_esperado_dinheiro: totals.dinheiro_esperado,
    })
    .await?;
    Ok(())
}

pub async fn create_title_with_installments(input: CreateTitleInput) -> laravel::Result<FinancialTitle> {
    if input.valor_total <= Decimal::from(0) {
        return Err(InvalidInput::new()
            .with("valor_total", "O valor deve ser maior que zero.")
            .into());
    }
    if !(1..=120).contains(&input.quantidade_parcelas) {
        return Err(InvalidInput::new()
            .with("quantidade_parcelas", "Informe entre 1 e 120 parcelas.")
            .into());
    }

    let plan = split_installments(
        input.valor_total.clone(),
        input.quantidade_parcelas,
        input.primeiro_vencimento,
    );

    let title = create!(FinancialTitle {
        company_id: input.company_id,
        financial_category_id: input.financial_category_id,
        supplier_id: input.supplier_id,
        stock_movement_id: input.stock_movement_id,
        user_id: input.user_id,
        tipo: input.tipo,
        contraparte: input.contraparte,
        descricao: input.descricao,
        numero_documento: input.numero_documento,
        valor_total: input.valor_total.round(2),
        quantidade_parcelas: input.quantidade_parcelas,
        observacoes: input.observacoes,
    })
    .await?;

    for item in plan {
        create!(FinancialInstallment {
            company_id: input.company_id,
            financial_title_id: title.id,
            numero_parcela: item.number,
            total_parcelas: input.quantidade_parcelas,
            valor_original: item.amount,
            valor_pago: Decimal::from(0),
            data_vencimento: item.due_date,
            status: FinancialInstallmentStatus::Pendente,
        })
        .await?;
    }

    Ok(title)
}

pub async fn settle_installment(input: SettleInstallmentInput) -> laravel::Result<FinancialInstallment> {
    let mut installment = FinancialInstallment::query()
        .filter(
            FinancialInstallment::id.eq(input.installment_id) & FinancialInstallment::company_id.eq(input.company_id),
        )
        .lock_for_update()
        .first()
        .await?
        .ok_or_else(|| InvalidInput::new().with("parcela", "Parcela não encontrada."))?;

    if installment.status == FinancialInstallmentStatus::Cancelado {
        return Err(InvalidInput::new()
            .with("parcela", "Não é possível baixar uma parcela cancelada.")
            .into());
    }

    let title = FinancialTitle::query()
        .filter(
            FinancialTitle::id.eq(installment.financial_title_id)
                & FinancialTitle::company_id.eq(input.company_id)
                & FinancialTitle::tipo.eq(input.expected_kind),
        )
        .first()
        .await?
        .ok_or_else(|| InvalidInput::new().with("parcela", "Título financeiro não encontrado."))?;

    let result = apply_installment_settlement(
        installment.valor_original.clone(),
        installment.valor_pago.clone(),
        input.valor.clone(),
    )
    .map_err(|message| InvalidInput::new().with("valor", message))?;

    let (tx_kind, tx_origin, prefix) = match title.tipo {
        FinancialTitleKind::Pagar => (CashflowTransactionKind::Saida, CashflowOrigin::ContaPagar, "Pagamento"),
        FinancialTitleKind::Receber => (
            CashflowTransactionKind::Entrada,
            CashflowOrigin::ContaReceber,
            "Recebimento",
        ),
    };

    let mut register = if input.movimentar_caixa_aberto {
        open_register_for_update(input.company_id).await?
    } else {
        None
    };
    let register_id = register.as_ref().map(|item| item.id);
    if let Some(cash_register) = register.as_mut() {
        apply_register_totals(
            cash_register,
            tx_kind,
            input.forma_pagamento,
            input.valor.clone().round(2),
        )
        .await?;
    }

    let quitado_em = if result.status == FinancialInstallmentStatus::Pago {
        Some(laravel::now().timestamp())
    } else {
        None
    };
    update!(installment {
        valor_pago: result.new_paid_amount,
        status: result.status,
        quitado_em,
    })
    .await?;

    let parcel_label = if installment.total_parcelas > 1 {
        format!(
            "{}: {} ({}/{})",
            prefix, title.descricao, installment.numero_parcela, installment.total_parcelas
        )
    } else {
        format!("{}: {}", prefix, title.descricao)
    };

    create!(CashflowTransaction {
        company_id: input.company_id,
        cash_register_id: register_id,
        financial_category_id: Some(title.financial_category_id),
        financial_installment_id: Some(installment.id),
        user_id: input.user_id,
        tipo: tx_kind,
        origem: tx_origin,
        descricao: parcel_label,
        forma_pagamento: input.forma_pagamento,
        valor: input.valor.round(2),
        data_competencia: input.data_pagamento,
        pago_em: Some(laravel::now().timestamp()),
        observacoes: input.observacoes,
    })
    .await?;

    Ok(installment)
}

pub async fn record_stock_purchase_payable(
    user: &User,
    product_name: &str,
    supplier_id: Option<u64>,
    supplier_name: Option<String>,
    stock_movement_id: u64,
    total: Decimal,
    note: Option<String>,
) -> laravel::Result<()> {
    let total = total.round(2);
    if total <= Decimal::from(0) {
        return Ok(());
    }

    let company_id = ensure_company_id(user).await?;
    let category = find_or_create_category(company_id, "Compra de estoque", FinancialCategoryKind::Despesa).await?;

    create_title_with_installments(CreateTitleInput {
        company_id,
        user_id: user.id,
        financial_category_id: category.id,
        supplier_id,
        stock_movement_id: Some(stock_movement_id),
        tipo: FinancialTitleKind::Pagar,
        contraparte: supplier_name.unwrap_or_else(|| "Fornecedor não informado".to_owned()),
        descricao: format!("Compra de {product_name}"),
        numero_documento: Some(format!("EST-{stock_movement_id}")),
        valor_total: total,
        quantidade_parcelas: 1,
        primeiro_vencimento: laravel::time::today(),
        observacoes: note,
    })
    .await?;

    Ok(())
}
