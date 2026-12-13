use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("todos", |table| {
            table.uuid("user_id").nullable().index();
        })
        .await
}
