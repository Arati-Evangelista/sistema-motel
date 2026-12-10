use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("stock_movements", |table| {
            table.decimal("valor_unitario", 12, 2).nullable();
        })
        .await
}
