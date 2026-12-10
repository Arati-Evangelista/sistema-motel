use laravel::db::{AnyTransaction, Driver};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "INSERT INTO access_plans (id, name, description, is_admin, created_at, updated_at) \
         VALUES (1, 'Administrador', 'Acesso total ao sistema', TRUE, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)",
    )
    .statement()
    .await?;

    // An explicit id does not advance the sequence, so the next insert would reuse 1.
    if tx.driver() == Driver::Postgres {
        let _sequence: Option<i64> = tx
            .query(
                "SELECT setval(pg_get_serial_sequence('access_plans', 'id'), (SELECT MAX(id) FROM access_plans))",
            )
            .scalar()
            .await?;
    }

    Ok(())
}
