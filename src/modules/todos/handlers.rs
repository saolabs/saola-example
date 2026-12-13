use laravel::auth::{Auth, Authenticated};
use laravel::http::sse::EventStream;
use laravel::prelude::*;
use saola_kit::page::SaolaPage;
use saola_kit::tokens::require_ability;
use tokio::sync::broadcast::error::RecvError;

use crate::models::User;

use super::service::{self, Todo};

#[laravel::input]
pub struct NewTodo {
    title: String,
    priority: Option<String>,
    due: Option<String>,
}

#[laravel::input]
pub struct UpdateTodo {
    title: Option<String>,
    done: Option<bool>,
}

async fn render_page(context: &str, view: &str, auth: Auth<User>, request: Request) -> laravel::Result<Response> {
    let user = auth.user().await?;
    let todos = match &user {
        Some(user) => service::list(user.id).await?,
        None => Vec::new(),
    };
    let total = todos.len();
    let completed = todos.iter().filter(|item| item.done).count();
    Ok(SaolaPage::new(
        context,
        view,
        serde_json::json!({ "todos": todos, "total": total, "completed": completed }),
    )
    .locale("vi")
    .auth_state(crate::modules::auth::web_state(&request, user.as_ref()))
    .respond(&request)
    .await)
}

pub async fn page(auth: Auth<User>, request: Request) -> laravel::Result<Response> {
    if auth.user().await?.is_none() {
        return Ok(laravel::http::Redirect::to("/login").into_response());
    }
    render_page("web", "web.modules.todos.index", auth, request).await
}

pub async fn app_page(auth: Auth<User>, request: Request) -> laravel::Result<Response> {
    render_page("app", "app.modules.todos.index", auth, request).await
}

pub async fn mobile_page(auth: Auth<User>, request: Request) -> laravel::Result<Response> {
    render_page("mobile", "mobile.modules.todos.index", auth, request).await
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<Todo>>> {
    require_ability("todos")?;
    Ok(Json(service::list(user.id).await?))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    request: Request,
) -> laravel::Result<(StatusCode, Json<Todo>)> {
    require_ability("todos")?;
    let input: NewTodo = request.json()?;
    Ok((StatusCode::CREATED, Json(service::create(user.id, &input.title, input.priority.as_deref().unwrap_or("normal"), input.due.as_deref().unwrap_or("")).await?)))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
    request: Request,
) -> laravel::Result<Json<Todo>> {
    require_ability("todos")?;
    let input: UpdateTodo = request.json()?;
    Ok(Json(service::update(user.id, id, input.title.as_deref(), input.done).await?))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<StatusCode> {
    require_ability("todos")?;
    service::remove(user.id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn clear(Authenticated(user): Authenticated<User>) -> laravel::Result<StatusCode> {
    require_ability("todos")?;
    service::clear_done(user.id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// SSE: gửi ngay danh sách của tài khoản, rồi gửi lại mỗi khi tài khoản này có thay đổi. Đăng ký trước khi đọc để không lỡ thay đổi xen giữa.
pub async fn stream(Authenticated(user): Authenticated<User>) -> laravel::Result<EventStream> {
    require_ability("todos")?;
    let user_id = user.id;
    let mut changes = service::subscribe();
    Ok(EventStream::channel(async move |sender| {
        sender.send(Json(service::list(user_id).await?)).await?;
        loop {
            match changes.recv().await {
                Ok(changed_user_id) if changed_user_id == user_id => {
                    sender.send(Json(service::list(user_id).await?)).await?;
                }
                Ok(_) => {}
                Err(RecvError::Lagged(_)) => {
                    sender.send(Json(service::list(user_id).await?)).await?;
                }
                Err(RecvError::Closed) => break,
            }
        }
        Ok(())
    }))
}
