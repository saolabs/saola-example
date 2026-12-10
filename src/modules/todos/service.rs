use std::sync::OnceLock;

use laravel::{abort_with, db};
use serde::Serialize;
use tokio::sync::broadcast;

#[derive(db::FromRow, Serialize)]
pub struct Todo {
    id: i64,
    title: String,
    pub(super) done: bool,
}

// Mọi thay đổi báo cho các luồng SSE (web, iOS, Android cùng nghe) để gửi lại danh sách mới.
// Kênh nằm trong tiến trình: một server là đủ cho ví dụ SQLite; nhiều tiến trình cần Redis pub/sub.
fn changes() -> &'static broadcast::Sender<()> {
    static CHANGES: OnceLock<broadcast::Sender<()>> = OnceLock::new();
    CHANGES.get_or_init(|| broadcast::channel(16).0)
}

pub fn subscribe() -> broadcast::Receiver<()> {
    changes().subscribe()
}

fn notify() {
    // không ai nghe thì `send` báo lỗi: bỏ qua
    let _ = changes().send(());
}

pub async fn list() -> laravel::Result<Vec<Todo>> {
    db::query!("SELECT id, title, done FROM todos ORDER BY id")
        .select_as::<Todo>()
        .await
}

pub async fn create(title: &str) -> laravel::Result<Todo> {
    let title = title.trim();
    if title.is_empty() || title.chars().count() > 255 {
        return Err(abort_with(422, "Nhập tên công việc từ 1 đến 255 ký tự."));
    }
    let todo = db::query!("INSERT INTO todos (title) VALUES ({title}) RETURNING id, title, done")
        .select_one_as::<Todo>()
        .await?
        .ok_or_else(|| laravel::Error::msg("Insert did not return a todo"))?;
    notify();
    Ok(todo)
}

pub async fn set_done(id: i64, done: bool) -> laravel::Result<Todo> {
    let todo = db::query!("UPDATE todos SET done = {done} WHERE id = {id} RETURNING id, title, done")
        .select_one_as::<Todo>()
        .await?
        .ok_or_else(|| abort_with(404, "Công việc không tồn tại."))?;
    notify();
    Ok(todo)
}

pub async fn remove(id: i64) -> laravel::Result<()> {
    let removed = db::query!("DELETE FROM todos WHERE id = {id}").delete().await?;
    if removed == 0 {
        return Err(abort_with(404, "Công việc không tồn tại."));
    }
    notify();
    Ok(())
}
