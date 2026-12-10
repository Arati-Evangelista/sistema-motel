use laravel::db::col;
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("apartment_stays", |table| {
            table.decimal("valor_hospedagem", 10, 2).default(0);
            table.check("apartment_stays_valor_hospedagem_check", col("valor_hospedagem").ge(0));
        })
        .await?;

    tx.schema()
        .create("apartment_movements", |table| {
            table.id();
            table.foreign_id("apartment_id").constrained().restrict_on_delete();
            table.foreign_id("apartment_stay_id").constrained().restrict_on_delete();
            table.enumeration("tipo", ["diaria", "consumo"]);
            table.decimal("valor", 10, 2);
            table.timestamp("data_movimento");
            table.timestamps();

            table.check("apartment_movements_valor_check", col("valor").ge(0));
            table.index(["apartment_stay_id", "tipo"]);
        })
        .await
}
