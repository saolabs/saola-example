use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    saola_kit::tokens::create_personal_access_tokens_table(tx).await
}
