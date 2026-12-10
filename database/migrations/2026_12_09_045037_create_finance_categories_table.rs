use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("finance_categories", |table| {
            table.id();
            table.enumeration("tipo", ["receita", "despesa"]);
            table.string("nome").unique();
            table.boolean("ativo").default(true);
            table.timestamps();
            table.index(["tipo", "ativo"]);
        })
        .await?;

    tx.schema()
        .alter("financial_transactions", |table| {
            table.foreign_id("finance_category_id").nullable().constrained().null_on_delete();
        })
        .await?;

    tx.query(
        "INSERT INTO finance_categories (tipo, nome, ativo, created_at, updated_at) \
         VALUES ('receita', 'Hospedagem', TRUE, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP), \
                ('receita', 'Consumo', TRUE, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP), \
                ('receita', 'Outras receitas', TRUE, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP), \
                ('despesa', 'Fornecedor', TRUE, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP), \
                ('despesa', 'Compra de estoque', TRUE, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP), \
                ('despesa', 'Energia', TRUE, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP), \
                ('despesa', 'Água', TRUE, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP), \
                ('despesa', 'Aluguel', TRUE, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP), \
                ('despesa', 'Outras despesas', TRUE, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)",
    )
    .statement()
    .await?;

    tx.query(
        "UPDATE financial_transactions SET finance_category_id = (SELECT id FROM finance_categories WHERE nome = categoria LIMIT 1)",
    )
    .statement()
    .await?;

    if tx.driver() == laravel::db::Driver::Postgres {
        let _sequence: Option<i64> = tx
            .query(
                "SELECT setval(pg_get_serial_sequence('finance_categories', 'id'), (SELECT MAX(id) FROM finance_categories))",
            )
            .scalar()
            .await?;
    }

    Ok(())
}
