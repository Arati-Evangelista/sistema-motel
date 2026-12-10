use laravel::db::col;
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("apartment_charges", |table| {
            table.id();
            table.foreign_id("apartment_stay_id").constrained().cascade_on_delete();
            table.foreign_id("product_id").constrained().restrict_on_delete();
            table.decimal("quantidade", 14, 3);
            table.decimal("valor_unitario", 10, 2);
            table.decimal("valor_total", 10, 2);
            table.timestamps();

            table.check("apartment_charges_quantidade_check", col("quantidade").gt(0));
            table.check("apartment_charges_valor_unitario_check", col("valor_unitario").ge(0));
            table.check("apartment_charges_valor_total_check", col("valor_total").ge(0));
            table.index(["apartment_stay_id", "created_at"]);
        })
        .await
}
