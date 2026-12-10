use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("access_plans", |table| {
            table.id();
            table.string("name").unique();
            table.text("description").nullable();
            table.boolean("is_admin").default(false);
            table.timestamps();
        })
        .await
}
