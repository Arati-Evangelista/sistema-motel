use laravel::db::{col, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("products", |table| {
            table.decimal("estoque_minimo", 14, 3).default(0);
            table.check("products_estoque_minimo_check", col("estoque_minimo").ge(0));
        })
        .await?;

    tx.schema()
        .create("suppliers", |table| {
            table.id();
            table.string("nome").unique();
            table.string("telefone").nullable();
            table.string("email").nullable();
            table.text("observacoes").nullable();
            table.boolean("ativo").default(true);
            table.timestamps();

            table.index(["nome", "ativo"]);
        })
        .await?;

    tx.schema()
        .alter("products", |table| {
            table.foreign_id("supplier_id").nullable().constrained().null_on_delete();
        })
        .await?;

    tx.schema()
        .create("stock_movements", |table| {
            table.id();
            table.foreign_id("product_id").constrained().restrict_on_delete();
            table.foreign_id("supplier_id").nullable().constrained().null_on_delete();
            table.enumeration("tipo", ["entrada", "saida", "ajuste", "consumo"]);
            table.decimal("quantidade", 14, 3);
            table.decimal("saldo_anterior", 14, 3);
            table.decimal("saldo_posterior", 14, 3);
            table.text("observacao").nullable();
            table.timestamps();

            table.check("stock_movements_quantidade_check", col("quantidade").ne(0));
            table.check("stock_movements_saldos_check", col("saldo_posterior").ge(0));
            table.index(["product_id", "created_at"]);
            table.index(["tipo", "created_at"]);
        })
        .await
}
