use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(include_str!("../../migrations/2026_12_09_200000_create_cashflow_module.sql"))
        .unprepared()
        .await?;
    Ok(())
}
