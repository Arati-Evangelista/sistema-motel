use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(include_str!("../../migrations/2026_12_10_194000_add_daily_alert_minutes_to_users.sql"))
        .unprepared()
        .await?;
    Ok(())
}
