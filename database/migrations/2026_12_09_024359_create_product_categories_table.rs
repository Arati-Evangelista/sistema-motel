use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("product_categories", |table| {
            table.id();
            table.string("nome").unique();
            table.boolean("ativo").default(true);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .alter("products", |table| {
            table.foreign_id("product_category_id").nullable().constrained().null_on_delete();
        })
        .await?;

    tx.query(
        "INSERT INTO product_categories (nome, ativo, created_at, updated_at) \
         VALUES ('Bebidas', TRUE, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP), \
                ('Snacks', TRUE, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP), \
                ('Conveniência', TRUE, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)",
    )
    .statement()
    .await?;

    tx.query(
        "UPDATE products SET product_category_id = (SELECT id FROM product_categories WHERE nome = 'Bebidas') \
         WHERE categoria = 'bebidas'",
    )
    .statement()
    .await?;
    tx.query(
        "UPDATE products SET product_category_id = (SELECT id FROM product_categories WHERE nome = 'Snacks') \
         WHERE categoria = 'snacks'",
    )
    .statement()
    .await?;
    tx.query(
        "UPDATE products SET product_category_id = (SELECT id FROM product_categories WHERE nome = 'Conveniência') \
         WHERE categoria = 'conveniencia'",
    )
    .statement()
    .await?;

    if tx.driver() == laravel::db::Driver::Postgres {
        let _sequence: Option<i64> = tx
            .query(
                "SELECT setval(pg_get_serial_sequence('product_categories', 'id'), (SELECT MAX(id) FROM product_categories))",
            )
            .scalar()
            .await?;
    }

    Ok(())
}
