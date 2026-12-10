use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("apartment_stays", |table| {
            table.string("forma_pagamento").nullable();
            table.timestamp("extrato_impresso_em").nullable();
            table.timestamp("data_saida_impressa").nullable();
        })
        .await
}
