use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("financial_transactions", |table| {
            table.id();
            table.enumeration("tipo", ["receita", "despesa"]);
            table.enumeration("status", ["pendente", "pago", "cancelado"]);
            table.string("categoria");
            table.string("descricao");
            table.decimal("valor", 12, 2);
            table.string("forma_pagamento").nullable();
            table.timestamp("data_lancamento");
            table.string("origem");
            table.string("referencia_tipo").nullable();
            table.big_integer("referencia_id").nullable();
            table.foreign_id("apartment_stay_id").nullable().constrained().null_on_delete();
            table.foreign_id("supplier_id").nullable().constrained().null_on_delete();
            table.timestamps();
            table.check("financial_transactions_valor_check", laravel::db::col("valor").ge(0));
            table.index(["tipo", "data_lancamento"]);
            table.index(["status", "data_lancamento"]);
            table.index(["origem", "data_lancamento"]);
        })
        .await
}
