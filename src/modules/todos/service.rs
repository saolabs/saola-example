use std::cmp::Ordering;
use std::sync::OnceLock;

use jiff::ZonedDateTime;
use jiff::civil::Date;
use laravel::str::Uuid;
use laravel::{abort_with, db};
use serde::Serialize;
use tokio::sync::broadcast;

#[derive(db::FromRow)]
struct Row {
    id: i64,
    title: String,
    done: bool,
    priority: String,
    due_on: Option<String>,
}

/// Ngày được tính ở server để bản web và các bản native không phải tự làm lịch.
#[derive(Serialize)]
pub struct Todo {
    id: i64,
    title: String,
    pub(super) done: bool,
    priority: String,
    due_label: String,
    overdue: bool,
}

impl From<Row> for Todo {
    fn from(row: Row) -> Todo {
        let (due_label, past) = row.due_on.as_deref().and_then(|d| d.parse().ok()).map_or_else(Default::default, |day| label(day, today()));
        Todo { id: row.id, title: row.title, done: row.done, priority: row.priority, due_label, overdue: past && !row.done }
    }
}

fn today() -> Date {
    ZonedDateTime::now().date()
}

/// (nhãn, đã quá ngày)
fn label(day: Date, today: Date) -> (String, bool) {
    let short = format!("{:02}/{:02}", day.day(), day.month());
    match day.cmp(&today) {
        Ordering::Equal => ("Hôm nay".into(), false),
        Ordering::Greater if Some(day) == today.tomorrow().ok() => ("Ngày mai".into(), false),
        Ordering::Greater => (short, false),
        Ordering::Less => (format!("Quá hạn {short}"), true),
    }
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
    // việc chưa xong lên trước, trong đó ưu tiên cao lên đầu
    let rows = db::query!(
        "SELECT id, title, done, priority, due_on FROM todos WHERE user_id = {user_id} \
         ORDER BY done, CASE priority WHEN 'high' THEN 0 WHEN 'normal' THEN 1 ELSE 2 END, id"
    )
    .select_as::<Row>()
    .await?;
    Ok(rows.into_iter().map(Todo::from).collect())
}

fn clean_title(title: &str) -> laravel::Result<&str> {
    let title = title.trim();
    if title.is_empty() || title.chars().count() > 255 {
        return Err(abort_with(422, "Nhập tên công việc từ 1 đến 255 ký tự."));
    }
    Ok(title)
}

/// `priority`: `low` | `normal` | `high`. `due`: `""` | `today` | `tomorrow`.
pub async fn create(user_id: Uuid, title: &str, priority: &str, due: &str) -> laravel::Result<Todo> {
    let title = clean_title(title)?;
    if !["low", "normal", "high"].contains(&priority) {
        return Err(abort_with(422, "Mức ưu tiên không hợp lệ."));
    }
    let due_on = match due {
        "" => None,
        "today" => Some(today().to_string()),
        "tomorrow" => today().tomorrow().ok().map(|d| d.to_string()),
        _ => return Err(abort_with(422, "Hạn không hợp lệ.")),
    };
    let todo = db::query!(
        "INSERT INTO todos (user_id, title, priority, due_on) VALUES ({user_id}, {title}, {priority}, {due_on}) \
         RETURNING id, title, done, priority, due_on"
    )
    .select_one_as::<Row>()
    .await?
    .ok_or_else(|| laravel::Error::msg("Insert did not return a todo"))?;
    notify(user_id);
    Ok(todo.into())
}

/// Chỉ đổi những trường được gửi lên.
pub async fn update(user_id: Uuid, id: i64, title: Option<&str>, done: Option<bool>) -> laravel::Result<Todo> {
    let title = title.map(clean_title).transpose()?;
    let todo = db::query!(
        "UPDATE todos SET title = COALESCE({title}, title), done = COALESCE({done}, done) \
         WHERE id = {id} AND user_id = {user_id} RETURNING id, title, done, priority, due_on"
    )
    .select_one_as::<Row>()
    .await?
    .ok_or_else(|| abort_with(404, "Công việc không tồn tại."))?;
    notify(user_id);
    Ok(todo.into())
}

pub async fn clear_done(user_id: Uuid) -> laravel::Result<()> {
    db::query!("DELETE FROM todos WHERE user_id = {user_id} AND done = TRUE").delete().await?;
    notify(user_id);
    Ok(())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn due_dates_get_a_label() {
        let day = |s: &str| s.parse::<Date>().unwrap();
        let today = day("2026-12-31");
        assert_eq!(label(today, today), ("Hôm nay".into(), false));
        assert_eq!(label(day("2027-01-01"), today), ("Ngày mai".into(), false));
        assert_eq!(label(day("2027-01-05"), today), ("05/01".into(), false));
        assert_eq!(label(day("2026-12-30"), today), ("Quá hạn 30/12".into(), true));
    }
}
