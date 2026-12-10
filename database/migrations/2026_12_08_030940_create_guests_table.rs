use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("guests", |table| {
            table.id();
            table.string("nome");
            table.string("telefone");
            table.string("email").nullable();
            table.timestamps();
        })
        .await
}
