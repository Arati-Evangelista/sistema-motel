use app::models::{Product, StockMovement, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_register_stock_entries(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let product = Product::factory().create().await?;
    let product_id = product.id.to_string();

    app.post("/estoque/movimentacoes")
        .acting_as(&user)
        .form([
            ("product_id", product_id.as_str()),
            ("tipo", "entrada"),
            ("quantidade", "5"),
            ("valor_unitario", "2.50"),
            ("observacao", "Compra semanal"),
        ])
        .await
        .assert_redirect_to("/estoque/movimentacoes");

    app.assert_database_count("stock_movements", 1).await;
    Ok(())
}

#[laravel::test]
async fn users_can_manage_suppliers(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/estoque/fornecedores")
        .acting_as(&user)
        .form([
            ("nome", "Distribuidora Central"),
            ("cpf_cnpj", "12.345.678/0001-90"),
            ("telefone", "(11) 99999-0000"),
            ("email", "vendas@example.com"),
            ("observacoes", "Entrega às segundas"),
            ("ativo", "1"),
        ])
        .await
        .assert_redirect_to("/estoque/fornecedores")
        .assert_session_has("status", "Fornecedor cadastrado.");

    app.assert_database_has(
        "suppliers",
        json!({
            "nome": "Distribuidora Central",
            "ativo": true,
        }),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn suppliers_reject_invalid_email(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    for email in ["email-invalido", "contato@hotmail", "contato@localhost"] {
        app.post("/estoque/fornecedores")
            .acting_as(&user)
            .form([
                ("nome", "Fornecedor com e-mail inválido"),
                ("cpf_cnpj", "123.456.789-09"),
                ("email", email),
                ("ativo", "1"),
            ])
            .await
            .assert_invalid(&["email"]);
    }

    app.assert_database_count("suppliers", 0).await;
    Ok(())
}

#[laravel::test]
async fn stock_exit_cannot_make_the_balance_negative(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let product = Product::factory().create().await?;
    let product_id = product.id.to_string();

    app.post("/estoque/movimentacoes")
        .acting_as(&user)
        .form([
            ("product_id", product_id.as_str()),
            ("tipo", "saida"),
            ("quantidade", "100000"),
            ("observacao", "Saída inválida"),
        ])
        .await
        .assert_invalid(&["quantidade"]);

    app.assert_database_count("stock_movements", 0).await;
    Ok(())
}

#[laravel::test]
async fn stock_adjustment_replaces_the_current_balance(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let product = Product::factory().create().await?;
    let product_id = product.id.to_string();

    app.post("/estoque/movimentacoes")
        .acting_as(&user)
        .form([
            ("product_id", product_id.as_str()),
            ("tipo", "ajuste"),
            ("quantidade", "7.125"),
            ("observacao", "Inventário físico"),
        ])
        .await
        .assert_redirect_to("/estoque/movimentacoes");

    let product = Product::find_or_fail(product.id).await?;
    assert_eq!(product.estoque_atual.to_string(), "7.125");

    let movement = StockMovement::query()
        .filter(StockMovement::product_id.eq(product.id))
        .first()
        .await?
        .expect("movimentação");
    assert_eq!(movement.saldo_posterior.to_string(), "7.125");
    Ok(())
}

#[laravel::test]
async fn users_can_manage_product_categories(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let category = app::models::ProductCategory::factory().create().await?;
    let category_id = category.id.to_string();

    app.put(&format!("/estoque/categorias/{category_id}"))
        .acting_as(&user)
        .form([("nome", "Cigarrinhos"), ("ativo", "1")])
        .await
        .assert_redirect_to("/estoque/categorias");

    app.post("/estoque/categorias")
        .acting_as(&user)
        .form([("nome", "Cigarros"), ("ativo", "1")])
        .await
        .assert_redirect_to("/estoque/categorias");

    app.assert_database_has(
        "product_categories",
        json!({
            "nome": "Cigarros",
            "ativo": true,
        }),
    )
    .await;

    app.get("/estoque/categorias")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Estoque/Categorias")
        .has("categories");
    Ok(())
}
