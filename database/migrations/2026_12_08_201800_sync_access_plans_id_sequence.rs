use laravel::db::{AnyTransaction, Driver};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    if tx.driver() != Driver::Postgres {
        return Ok(());
    }

    let _sequence: Option<i64> = tx
        .query(
            "SELECT setval(pg_get_serial_sequence('access_plans', 'id'), (SELECT MAX(id) FROM access_plans))",
        )
        .scalar()
        .await?;

    Ok(())
}
