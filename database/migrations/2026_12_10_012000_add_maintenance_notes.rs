use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(include_str!("../../migrations/2026_12_10_012000_add_maintenance_notes.sql"))
        .unprepared()
        .await?;
    Ok(())
}
