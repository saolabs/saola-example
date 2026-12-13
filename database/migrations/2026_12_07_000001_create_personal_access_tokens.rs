use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    saola_kit::tokens::create_personal_access_tokens_table(tx).await
}
