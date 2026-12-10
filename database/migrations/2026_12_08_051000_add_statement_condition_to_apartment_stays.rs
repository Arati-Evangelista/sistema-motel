use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("apartment_stays", |table| {
            table.decimal("valor_hospedagem_impresso", 10, 2).nullable();
            table.text("extrato_lancamentos").nullable();
        })
        .await
}
