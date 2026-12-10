use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("suppliers", |table| {
            table.string("cpf_cnpj").nullable();
        })
        .await
}
