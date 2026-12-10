use laravel::db::col;
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("products", |table| {
            table.id();
            table.string("nome").unique();
            table.enumeration("categoria", ["bebidas", "snacks", "conveniencia"]);
            table.decimal("preco", 10, 2);
            table.decimal("estoque_atual", 14, 3).default(0);
            table.boolean("ativo").default(true);
            table.timestamps();

            table.check("products_preco_check", col("preco").ge(0));
            table.check("products_estoque_atual_check", col("estoque_atual").ge(0));
            table.index(["categoria", "ativo"]);
        })
        .await
}
