use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(include_str!("../../migrations/2026_12_10_002500_add_color_plan_to_users.sql"))
        .unprepared()
        .await?;
    Ok(())
}
