use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("rooms", |table| {
            table.id();
            table.foreign_id("room_category_id").constrained().restrict_on_delete();
            table.string("numero").unique();
            table.enumeration("status", ["disponivel", "ocupado", "limpeza", "manutencao"]).default("disponivel");
            table.text("descricao").nullable();
            table.timestamps();

            table.index(["room_category_id", "status"]);
        })
        .await
}
