use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("system_settings", |table| {
            table.id();
            table.string("nome");
            table.string("razao_social").nullable();
            table.string("cnpj").length(18).nullable();
            table.string("telefone").length(20).nullable();
            table.string("email").nullable();
            table.string("cep").length(9).nullable();
            table.string("logradouro").nullable();
            table.string("numero").length(20).nullable();
            table.string("complemento").nullable();
            table.string("bairro").nullable();
            table.string("cidade").nullable();
            table.string("uf").length(2).nullable();
            table.text("observacao").nullable();
            table.timestamps();
        })
        .await?;

    tx.query(
        "INSERT INTO system_settings (nome, created_at, updated_at) \
         VALUES ('Motel', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)",
    )
    .statement()
    .await?;

    Ok(())
}
