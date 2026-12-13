use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("todos", |table| {
            table.string("priority").default("normal");
            // `YYYY-MM-DD`: so sánh chuỗi là so sánh ngày
            table.string("due_on").nullable();
        })
        .await
}
