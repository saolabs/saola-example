use laravel::http::sse::EventStream;
use laravel::prelude::*;
use tokio::sync::broadcast::error::RecvError;
use saola_kit::page::SaolaPage;

use super::service::{self, Todo};

#[laravel::input]
pub struct NewTodo {
    title: String,
}

#[laravel::input]
pub struct UpdateTodo {
    done: bool,
}

pub async fn page(request: Request) -> laravel::Result<Response> {
    let todos = service::list().await?;
    let total = todos.len();
    let completed = todos.iter().filter(|item| item.done).count();
    Ok(SaolaPage::new(
        "web",
        "web.todo",
        serde_json::json!({ "todos": todos, "total": total, "completed": completed }),
    )
    .title("Việc cần làm")
    .locale("vi")
    .respond(&request)
    .await)
}

pub async fn index() -> laravel::Result<Json<Vec<Todo>>> {
    Ok(Json(service::list().await?))
}

pub async fn store(request: Request) -> laravel::Result<(StatusCode, Json<Todo>)> {
    let input: NewTodo = request.json()?;
    Ok((StatusCode::CREATED, Json(service::create(&input.title).await?)))
}

pub async fn update(Params(id): Params<i64>, request: Request) -> laravel::Result<Json<Todo>> {
    let input: UpdateTodo = request.json()?;
    Ok(Json(service::set_done(id, input.done).await?))
}

pub async fn destroy(Params(id): Params<i64>) -> laravel::Result<StatusCode> {
    service::remove(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// SSE: gửi ngay danh sách hiện tại, rồi gửi lại mỗi khi có thay đổi. Đăng ký trước khi đọc để không lỡ thay đổi xen giữa.
pub async fn stream() -> EventStream {
    let mut changes = service::subscribe();
    EventStream::channel(async move |sender| {
        loop {
            sender.send(Json(service::list().await?)).await?;
            match changes.recv().await {
                Ok(()) | Err(RecvError::Lagged(_)) => {}
                Err(RecvError::Closed) => break,
            }
        }
        Ok(())
    })
}
