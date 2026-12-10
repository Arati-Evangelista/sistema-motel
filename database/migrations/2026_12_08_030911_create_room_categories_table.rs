use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("room_categories", |table| {
            table.id();
            table.string("nome").unique();
            table.text("descricao").nullable();
            table.decimal("valor_hora", 10, 2).default(0);
            table.timestamps();
        })
        .await
}
