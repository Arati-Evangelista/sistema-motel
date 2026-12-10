use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("stays", |table| {
            table.id();
            table.foreign_id("room_id").constrained().restrict_on_delete();
            table.foreign_id("guest_id").constrained().restrict_on_delete();
            table.timestamp("data_entrada");
            table.timestamp("data_saida_prevista").nullable();
            table.timestamp("data_saida").nullable();
            table.enumeration("status", ["ativa", "finalizada", "cancelada"]).default("ativa");
            table.decimal("valor_total", 10, 2).default(0);
            table.timestamps();

            table.index(["room_id", "status"]);
            table.index(["guest_id", "status"]);
        })
        .await
}
