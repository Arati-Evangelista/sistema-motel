use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table
                .foreign_id("access_plan_id")
                .default(1)
                .constrained()
                .restrict_on_delete();
        })
        .await
}
