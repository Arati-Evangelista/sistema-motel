use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("access_plan_options", |table| {
            table.id();
            table
                .foreign_id("access_plan_id")
                .constrained()
                .cascade_on_delete();
            table.string("module_key");
            table.string("option_key");
            table.timestamps();

            table.unique(["access_plan_id", "module_key", "option_key"]);
        })
        .await
}
