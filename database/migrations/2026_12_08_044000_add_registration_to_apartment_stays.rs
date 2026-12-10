use laravel::db::col;
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("apartment_stays", |table| {
            table.string("nome").default("");
            table.string("documento").default("");
            table.string("telefone").default("");
            table.string("placa").nullable();
            table.integer("pessoas").default(1);
            table.text("observacoes").nullable();
            table.check("apartment_stays_pessoas_check", col("pessoas").ge(1));
        })
        .await
}
