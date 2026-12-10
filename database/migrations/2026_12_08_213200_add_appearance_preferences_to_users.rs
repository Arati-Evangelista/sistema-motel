use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("appearance_theme").default("light");
            table.boolean("reduce_motion").default(false);
        })
        .await
}
