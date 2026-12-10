use laravel::db::col;
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("apartment_stays", |table| {
            table.id();
            table.foreign_id("apartment_id").constrained().restrict_on_delete();
            table.timestamp("data_entrada");
            table.timestamp("data_saida").nullable();
            table.enumeration("status", ["ativa", "finalizada"]).default("ativa");
            table.decimal("valor_diaria", 10, 2);
            table.integer("minutos");
            table.decimal("valor_lancamentos", 10, 2).default(0);
            table.decimal("valor_total", 10, 2).default(0);
            table.timestamps();

            table.check("apartment_stays_valor_diaria_check", col("valor_diaria").ge(0));
            table.check("apartment_stays_minutos_check", col("minutos").ge(1));
            table.check("apartment_stays_valor_lancamentos_check", col("valor_lancamentos").ge(0));
            table.check("apartment_stays_valor_total_check", col("valor_total").ge(0));
            table.index(["apartment_id", "status"]);
        })
        .await
}
