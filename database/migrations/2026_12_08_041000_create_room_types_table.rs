use laravel::db::col;
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("room_types", |table| {
            table.id();
            table.string("nome").unique();
            table.text("descricao").nullable();
            table.integer("capacidade").default(2);
            table.timestamps();

            table.check("room_types_capacidade_check", col("capacidade").ge(1));
        })
        .await
}
