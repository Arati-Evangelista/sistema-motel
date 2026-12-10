use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(include_str!("../../migrations/2026_12_10_011000_create_governance_logs_table.sql"))
        .unprepared()
        .await?;
    Ok(())
}
