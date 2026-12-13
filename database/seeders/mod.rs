use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;
use crate::modules::todos::service as todos;

async fn ensure_user(name: &str, email: &str, sample_todos: &[&str]) -> laravel::Result<()> {
    let user = match User::first_where(User::email.eq(email)).await? {
        Some(existing) => existing,
        None => {
            create!(User::factory() {
                name: name,
                email: email,
                password: "password",
            })
            .await?
        }
    };

    if todos::list(user.id).await?.is_empty() {
        for title in sample_todos {
            todos::create(user.id, title, "normal", "").await?;
        }
    }

    Ok(())
}

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    ensure_user(
        "Alice",
        "alice@example.test",
        &["Đọc tài liệu Saola", "Thử đồng bộ đa nền tảng"],
    )
    .await?;
    ensure_user("Bob", "bob@example.test", &["Kiểm tra danh sách riêng của Bob"]).await?;
    ensure_user("Test User", "test@example.com", &[]).await?;

    Ok(())
}
