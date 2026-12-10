use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::Serialize;

use crate::actions::finance::record_stock_purchase_payable;
use crate::models::{Product, StockMovement, StockMovementKind, Supplier, User};

const PER_PAGE: u64 = 8;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StockProductRow {
    id: u64,
    name: String,
    category: String,
    price: String,
    stock: String,
    minimum: String,
    low_stock: bool,
    active: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SupplierRow {
    id: u64,
    name: String,
    cpf_cnpj: Option<String>,
    phone: Option<String>,
    email: Option<String>,
    notes: Option<String>,
    active: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MovementRow {
    id: u64,
    product_name: String,
    kind: String,
    quantity: String,
    previous_balance: String,
    new_balance: String,
    supplier_name: Option<String>,
    note: Option<String>,
    created_at: String,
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
pub struct StockPageFilters {
    #[default = 1]
    #[validate(min_value(1))]
    page: u32,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreStockMovement {
    #[validate(required.message("Selecione o produto."), exists(Product::id).message("Selecione um produto válido."))]
    product_id: u64,
    supplier_id: Option<u64>,
    tipo: StockMovementKind,
    #[validate(required.message("Informe a quantidade."))]
    quantidade: Decimal,
    observacao: Option<String>,
    valor_unitario: Option<Decimal>,
}

#[laravel::input(fills = Supplier)]
#[validate(authenticated)]
pub struct StoreSupplier {
    #[validate(required.message("Informe o nome."), max_length(255).message("O nome deve ter no máximo 255 caracteres."), unique(Supplier::nome).message("Já existe um fornecedor com este nome."))]
    nome: String,
    #[validate(
        required.message("Informe o CPF ou CNPJ."),
        regex(r"\A(?:\d{11}|\d{3}\.\d{3}\.\d{3}-\d{2}|\d{14}|\d{2}\.\d{3}\.\d{3}/\d{4}-\d{2})\z").message("Informe um CPF ou CNPJ válido."),
        max_length(18).message("O CPF ou CNPJ deve ter no máximo 18 caracteres."),
    )]
    cpf_cnpj: Option<String>,
    #[validate(
        max_length(20).message("O telefone deve ter no máximo 20 caracteres."),
        regex(r"\A(?:\(\d{2}\) \d{4,5}-\d{4}|\d{10,11})\z").message("Informe um telefone válido."),
    )]
    telefone: Option<String>,
    #[transform(lowercase)]
    #[validate(
        required.message("Informe o e-mail."),
        regex(r"\A[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}\z").message("Informe um e-mail válido."),
        max_length(255).message("O e-mail deve ter no máximo 255 caracteres."),
    )]
    email: Option<String>,
    observacoes: Option<String>,
    #[serde(default = "default_active")]
    ativo: bool,
}

#[laravel::input(fills = Supplier)]
#[validate(authenticated)]
pub struct UpdateSupplier {
    #[validate(required.message("Informe o nome."), max_length(255).message("O nome deve ter no máximo 255 caracteres."), unique(Supplier::nome, ignore = route("supplier")).message("Já existe um fornecedor com este nome."))]
    nome: String,
    #[validate(
        required.message("Informe o CPF ou CNPJ."),
        regex(r"\A(?:\d{11}|\d{3}\.\d{3}\.\d{3}-\d{2}|\d{14}|\d{2}\.\d{3}\.\d{3}/\d{4}-\d{2})\z").message("Informe um CPF ou CNPJ válido."),
        max_length(18).message("O CPF ou CNPJ deve ter no máximo 18 caracteres."),
    )]
    cpf_cnpj: Option<String>,
    #[validate(
        max_length(20).message("O telefone deve ter no máximo 20 caracteres."),
        regex(r"\A(?:\(\d{2}\) \d{4,5}-\d{4}|\d{10,11})\z").message("Informe um telefone válido."),
    )]
    telefone: Option<String>,
    #[transform(lowercase)]
    #[validate(
        required.message("Informe o e-mail."),
        regex(r"\A[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}\z").message("Informe um e-mail válido."),
        max_length(255).message("O e-mail deve ter no máximo 255 caracteres."),
    )]
    email: Option<String>,
    observacoes: Option<String>,
    #[serde(default = "default_active")]
    ativo: bool,
}

pub async fn index(
    Authenticated(_actor): Authenticated<User>,
    Query(filters): Query<StockPageFilters>,
) -> laravel::Result<Page> {
    let all_products = Product::query()
        .order_by(Product::nome)
        .order_by(Product::id)
        .get()
        .await?;
    let product_page = Product::query()
        .order_by(Product::nome)
        .order_by(Product::id)
        .paginate(PER_PAGE)
        .page(u64::from(filters.page))
        .await?;
    let info = PageInfo {
        current_page: product_page.current_page(),
        last_page: product_page.last_page(),
        total: product_page.total(),
        per_page: product_page.per_page(),
    };
    let products = product_page.into_items();
    let suppliers = Supplier::query()
        .order_by(Supplier::nome)
        .order_by(Supplier::id)
        .get()
        .await?;
    let supplier_names = suppliers
        .iter()
        .map(|supplier| (supplier.id, supplier.nome.clone()))
        .collect::<HashMap<_, _>>();
    let product_names = products
        .iter()
        .map(|product| (product.id, product.nome.clone()))
        .collect::<HashMap<_, _>>();
    let movements = StockMovement::query()
        .order_by(StockMovement::created_at.desc())
        .order_by(StockMovement::id.desc())
        .get()
        .await?;

    let product_rows = products
        .iter()
        .map(|product| StockProductRow {
            id: product.id,
            name: product.nome.clone(),
            category: format!("{:?}", product.categoria).to_lowercase(),
            price: product.preco.to_string(),
            stock: product.estoque_atual.to_string(),
            minimum: product.estoque_minimo.to_string(),
            low_stock: product.estoque_atual <= product.estoque_minimo,
            active: product.ativo,
        })
        .collect::<Vec<_>>();
    let supplier_rows = suppliers
        .iter()
        .map(|supplier| SupplierRow {
            id: supplier.id,
            name: supplier.nome.clone(),
            cpf_cnpj: supplier.cpf_cnpj.clone(),
            phone: supplier.telefone.clone(),
            email: supplier.email.clone(),
            notes: supplier.observacoes.clone(),
            active: supplier.ativo,
        })
        .collect::<Vec<_>>();
    let movement_rows = movements
        .into_iter()
        .map(|movement| MovementRow {
            id: movement.id,
            product_name: product_names
                .get(&movement.product_id)
                .cloned()
                .unwrap_or_else(|| "Produto excluído".to_owned()),
            kind: match movement.tipo {
                StockMovementKind::Entrada => "entrada",
                StockMovementKind::Saida => "saida",
                StockMovementKind::Ajuste => "ajuste",
                StockMovementKind::Consumo => "consumo",
            }
            .to_owned(),
            quantity: movement.quantidade.to_string(),
            previous_balance: movement.saldo_anterior.to_string(),
            new_balance: movement.saldo_posterior.to_string(),
            supplier_name: movement.supplier_id.and_then(|id| supplier_names.get(&id).cloned()),
            note: movement.observacao,
            created_at: movement.created_at.to_string(),
        })
        .collect::<Vec<_>>();
    let low_stock_count = all_products
        .iter()
        .filter(|product| product.estoque_atual <= product.estoque_minimo)
        .count();

    Ok(inertia::render(
        "Estoque/Index",
        props! {
            products => product_rows,
            suppliers => supplier_rows,
            movements => movement_rows,
            lowStockCount => low_stock_count,
            pagination => info,
        },
    ))
}

pub async fn movements_index(
    Authenticated(_actor): Authenticated<User>,
    Query(filters): Query<StockPageFilters>,
) -> laravel::Result<Page> {
    let products = Product::query()
        .order_by(Product::nome)
        .order_by(Product::id)
        .get()
        .await?;
    let suppliers = Supplier::query()
        .order_by(Supplier::nome)
        .order_by(Supplier::id)
        .get()
        .await?;
    let supplier_names = suppliers
        .iter()
        .map(|supplier| (supplier.id, supplier.nome.clone()))
        .collect::<HashMap<_, _>>();
    let product_names = products
        .iter()
        .map(|product| (product.id, product.nome.clone()))
        .collect::<HashMap<_, _>>();
    let movement_page = StockMovement::query()
        .order_by(StockMovement::created_at.desc())
        .order_by(StockMovement::id.desc())
        .paginate(PER_PAGE)
        .page(u64::from(filters.page))
        .await?;
    let info = PageInfo {
        current_page: movement_page.current_page(),
        last_page: movement_page.last_page(),
        total: movement_page.total(),
        per_page: movement_page.per_page(),
    };
    let movements = movement_page.into_items();

    let movement_rows = movements
        .into_iter()
        .map(|movement| MovementRow {
            id: movement.id,
            product_name: product_names
                .get(&movement.product_id)
                .cloned()
                .unwrap_or_else(|| "Produto excluído".to_owned()),
            kind: match movement.tipo {
                StockMovementKind::Entrada => "entrada",
                StockMovementKind::Saida => "saida",
                StockMovementKind::Ajuste => "ajuste",
                StockMovementKind::Consumo => "consumo",
            }
            .to_owned(),
            quantity: movement.quantidade.to_string(),
            previous_balance: movement.saldo_anterior.to_string(),
            new_balance: movement.saldo_posterior.to_string(),
            supplier_name: movement.supplier_id.and_then(|id| supplier_names.get(&id).cloned()),
            note: movement.observacao,
            created_at: movement.created_at.to_string(),
        })
        .collect::<Vec<_>>();
    let product_rows = products
        .iter()
        .map(|product| StockProductRow {
            id: product.id,
            name: product.nome.clone(),
            category: format!("{:?}", product.categoria).to_lowercase(),
            price: product.preco.to_string(),
            stock: product.estoque_atual.to_string(),
            minimum: product.estoque_minimo.to_string(),
            low_stock: product.estoque_atual <= product.estoque_minimo,
            active: product.ativo,
        })
        .collect::<Vec<_>>();
    let supplier_rows = suppliers
        .iter()
        .map(|supplier| SupplierRow {
            id: supplier.id,
            name: supplier.nome.clone(),
            cpf_cnpj: supplier.cpf_cnpj.clone(),
            phone: supplier.telefone.clone(),
            email: supplier.email.clone(),
            notes: supplier.observacoes.clone(),
            active: supplier.ativo,
        })
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "Estoque/Movimentacoes",
        props! {
            movements => movement_rows,
            products => product_rows,
            suppliers => supplier_rows,
            pagination => info,
        },
    ))
}

pub async fn suppliers_index(
    Authenticated(_actor): Authenticated<User>,
    Query(filters): Query<StockPageFilters>,
) -> laravel::Result<Page> {
    let supplier_page = Supplier::query()
        .order_by(Supplier::nome)
        .order_by(Supplier::id)
        .paginate(PER_PAGE)
        .page(u64::from(filters.page))
        .await?;
    let info = PageInfo {
        current_page: supplier_page.current_page(),
        last_page: supplier_page.last_page(),
        total: supplier_page.total(),
        per_page: supplier_page.per_page(),
    };
    let suppliers = supplier_page.into_items();
    let supplier_rows = suppliers
        .iter()
        .map(|supplier| SupplierRow {
            id: supplier.id,
            name: supplier.nome.clone(),
            cpf_cnpj: supplier.cpf_cnpj.clone(),
            phone: supplier.telefone.clone(),
            email: supplier.email.clone(),
            notes: supplier.observacoes.clone(),
            active: supplier.ativo,
        })
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "Estoque/Fornecedores",
        props! {
            suppliers => supplier_rows,
            pagination => info,
            search => "",
        },
    ))
}

pub async fn store_movement(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreStockMovement>,
) -> laravel::Result<Redirect> {
    laravel::db::transaction(async move |_| {
        let mut product = Product::query()
            .lock_for_update()
            .find(input.product_id)
            .await?
            .ok_or_else(|| InvalidInput::new().with("product_id", "Produto não encontrado."))?;
        if input.tipo != StockMovementKind::Ajuste && input.quantidade <= Decimal::from(0) {
            return Err(InvalidInput::new()
                .with("quantidade", "Informe uma quantidade maior que zero.")
                .into());
        }
        if input.tipo == StockMovementKind::Entrada
            && input
                .valor_unitario
                .as_ref()
                .is_none_or(|value| *value <= Decimal::from(0))
        {
            return Err(InvalidInput::new()
                .with("valor_unitario", "Informe o custo unitário da compra.")
                .into());
        }
        let supplier_name = if let Some(supplier_id) = input.supplier_id {
            let supplier = Supplier::query()
                .filter(Supplier::id.eq(supplier_id))
                .first()
                .await?
                .ok_or_else(|| InvalidInput::new().with("supplier_id", "Selecione um fornecedor válido."))?;
            Some(supplier.nome)
        } else {
            None
        };

        let previous = product.estoque_atual.clone();
        let quantity = input.quantidade.clone().round(3);
        let posterior = match input.tipo {
            StockMovementKind::Entrada => (previous.clone() + quantity.clone()).round(3),
            StockMovementKind::Saida | StockMovementKind::Consumo => {
                if previous < quantity {
                    return Err(InvalidInput::new().with("quantidade", "Estoque insuficiente.").into());
                }
                (previous.clone() - quantity.clone()).round(3)
            }
            StockMovementKind::Ajuste => quantity.clone(),
        };
        let movement_quantity = match input.tipo {
            StockMovementKind::Ajuste => (posterior.clone() - previous.clone()).round(3),
            StockMovementKind::Entrada => quantity.clone(),
            StockMovementKind::Saida | StockMovementKind::Consumo => (quantity.clone() * Decimal::from(-1)).round(3),
        };
        if movement_quantity == Decimal::from(0) {
            return Err(InvalidInput::new()
                .with("quantidade", "O ajuste não alterou o estoque.")
                .into());
        }
        if posterior < Decimal::from(0) {
            return Err(InvalidInput::new()
                .with("quantidade", "O estoque não pode ficar negativo.")
                .into());
        }

        update!(product {
            estoque_atual: posterior.clone()
        })
        .await?;
        let note = input.observacao.clone();
        let movement = create!(StockMovement {
            product_id: product.id,
            supplier_id: input.supplier_id,
            tipo: input.tipo,
            quantidade: movement_quantity,
            saldo_anterior: previous,
            saldo_posterior: posterior,
            valor_unitario: input.valor_unitario.clone(),
            observacao: input.observacao,
        })
        .await?;
        if input.tipo == StockMovementKind::Entrada {
            let unit_cost = input.valor_unitario.clone().unwrap_or_else(|| Decimal::from(0));
            let total = (unit_cost * quantity).round(2);
            record_stock_purchase_payable(
                &user,
                &product.nome,
                input.supplier_id,
                supplier_name,
                movement.id,
                total,
                note,
            )
            .await?;
        }
        Ok(())
    })
    .await?;

    Ok(Redirect::to("/estoque/movimentacoes").with("status", "Movimentação registrada."))
}

pub async fn store_supplier(Valid(input): Valid<StoreSupplier>) -> laravel::Result<Redirect> {
    create!(Supplier { ..input }).await?;
    Ok(Redirect::to("/estoque/fornecedores").with("status", "Fornecedor cadastrado."))
}

pub async fn update_supplier(mut supplier: Supplier, Valid(input): Valid<UpdateSupplier>) -> laravel::Result<Redirect> {
    update!(supplier { ..input }).await?;
    Ok(Redirect::to("/estoque/fornecedores").with("status", "Fornecedor atualizado."))
}

pub async fn destroy_supplier(supplier: Supplier) -> laravel::Result<Redirect> {
    supplier.delete().await?;
    Ok(Redirect::to("/estoque/fornecedores").with("status", "Fornecedor excluído."))
}

fn default_active() -> bool {
    true
}
