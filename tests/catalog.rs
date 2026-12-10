use app::models::{ProductCategory, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_open_the_products_catalog(app: Application) {
    app.get("/estoque/produtos").await.assert_redirect_to("/");
}

#[laravel::test]
async fn users_can_manage_products(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let category = ProductCategory::query()
        .filter(ProductCategory::nome.eq("Bebidas"))
        .first()
        .await?
        .expect("categoria Bebidas");
    let category_id = category.id.to_string();

    app.post("/estoque/produtos")
        .acting_as(&user)
        .form([
            ("nome", "Água"),
            ("product_category_id", category_id.as_str()),
            ("preco", "6.50"),
            ("estoque_atual", "12"),
            ("estoque_minimo", "3"),
            ("ativo", "1"),
        ])
        .await
        .assert_redirect_to("/estoque/produtos");

    app.get("/estoque/produtos?search=Água")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Cadastros/Produtos")
        .equals("products.0.name", "Água")
        .equals("products.0.categoryName", "Bebidas")
        .equals("products.0.active", true);

    Ok(())
}
