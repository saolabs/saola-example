use std::sync::OnceLock;

use laravel::str::Uuid;
use laravel::{abort_with, db};
use serde::Serialize;
use tokio::sync::broadcast;

#[derive(db::FromRow, Serialize)]
pub struct Todo {
    id: i64,
    title: String,
    pub(super) done: bool,
}

// Mọi thay đổi báo cho các luồng SSE kèm `user_id` để mỗi client chỉ tải lại danh sách của chủ tài khoản tương ứng.
// Kênh nằm trong tiến trình: một server là đủ cho ví dụ SQLite; nhiều tiến trình cần Redis pub/sub.
fn changes() -> &'static broadcast::Sender<Uuid> {
    static CHANGES: OnceLock<broadcast::Sender<Uuid>> = OnceLock::new();
    CHANGES.get_or_init(|| broadcast::channel(64).0)
}

pub fn subscribe() -> broadcast::Receiver<Uuid> {
    changes().subscribe()
}

fn notify(user_id: Uuid) {
    // không ai nghe thì `send` báo lỗi: bỏ qua
    let _ = changes().send(user_id);
}

pub async fn list(user_id: Uuid) -> laravel::Result<Vec<Todo>> {
    db::query!("SELECT id, title, done FROM todos WHERE user_id = {user_id} ORDER BY id")
        .select_as::<Todo>()
        .await
}

pub async fn create(user_id: Uuid, title: &str) -> laravel::Result<Todo> {
    let title = title.trim();
    if title.is_empty() || title.chars().count() > 255 {
        return Err(abort_with(422, "Nhập tên công việc từ 1 đến 255 ký tự."));
    }
    let todo = db::query!("INSERT INTO todos (user_id, title) VALUES ({user_id}, {title}) RETURNING id, title, done")
        .select_one_as::<Todo>()
        .await?
        .ok_or_else(|| laravel::Error::msg("Insert did not return a todo"))?;
    notify(user_id);
    Ok(todo)
}

pub async fn set_done(user_id: Uuid, id: i64, done: bool) -> laravel::Result<Todo> {
    let todo =
        db::query!("UPDATE todos SET done = {done} WHERE id = {id} AND user_id = {user_id} RETURNING id, title, done")
            .select_one_as::<Todo>()
            .await?
            .ok_or_else(|| abort_with(404, "Công việc không tồn tại."))?;
    notify(user_id);
    Ok(todo)
}

pub async fn remove(user_id: Uuid, id: i64) -> laravel::Result<()> {
    let removed = db::query!("DELETE FROM todos WHERE id = {id} AND user_id = {user_id}")
        .delete()
        .await?;
    if removed == 0 {
        return Err(abort_with(404, "Công việc không tồn tại."));
    }
    notify(user_id);
    Ok(())
}
