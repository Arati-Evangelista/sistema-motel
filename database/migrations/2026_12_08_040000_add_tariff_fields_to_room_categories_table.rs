use laravel::db::col;
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("room_categories", |table| {
            table.integer("minutos_periodo_inicial").default(120);
            table.decimal("valor_periodo", 10, 2).default(0);
            table.decimal("valor_hora_adicional", 10, 2).default(0);
            table.decimal("valor_pernoite", 10, 2).nullable();
            table.time("pernoite_inicio").nullable();
            table.time("pernoite_fim").nullable();
            table.check("room_categories_minutos_periodo_inicial_check", col("minutos_periodo_inicial").gt(0));
            table.check("room_categories_valor_periodo_check", col("valor_periodo").ge(0));
            table.check("room_categories_valor_hora_adicional_check", col("valor_hora_adicional").ge(0));
            table.check("room_categories_valor_pernoite_check", col("valor_pernoite").ge(0));
        })
        .await?;

    tx.query(
        "update room_categories set valor_hora_adicional = valor_hora where valor_hora_adicional = 0 and valor_hora <> 0",
    )
    .statement()
    .await?;

    Ok(())
}
