use laravel::db::col;
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("apartments", |table| {
            table.id();
            table.string("numero").unique();
            table.foreign_id("room_type_id").constrained().restrict_on_delete();
            table.decimal("valor_diaria", 10, 2);
            table.integer("minutos");
            table
                .enumeration("status", ["disponivel", "ocupado", "limpeza", "manutencao"])
                .default("disponivel");
            table.enumeration("situacao", ["ativo", "inativo"]).default("ativo");
            table.timestamps();

            table.check("apartments_valor_diaria_check", col("valor_diaria").ge(0));
            table.check("apartments_minutos_check", col("minutos").ge(1));
            table.index(["room_type_id", "status", "situacao"]);
        })
        .await
}
