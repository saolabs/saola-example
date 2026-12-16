//! Trang thử thư viện component saolaui (`/ui` trên web, `/mobile/ui` cho app native) và màn «Lam Sơn mini»
//! (`/lamson`, `/mobile/lamson`): vỏ + chat kiểu lamson-rust dựng bằng saolaui, và «Kệ Sách» (`/books`, `/mobile/books`):
//! app đọc sách thử các thành phần kệ ngang, lưới, bìa, ô tìm kiếm. Chỉ có trang, không có API.

use laravel::http::{Request, Response};
use saola_kit::{context::ContextRoutes, module::SaolaModule, page::SaolaPage};

pub struct Ui;

impl SaolaModule for Ui {
    fn name(&self) -> &'static str {
        "ui"
    }

    fn routes(&self, ctx: &mut ContextRoutes<'_>) {
        if ctx.is("web") {
            ctx.get("/ui", web).name("ui").page("web.modules.ui.index");
            ctx.get("/lamson", lamson_web).name("lamson").page("web.modules.lamson.index");
            ctx.get("/books", books_web).name("books").page("web.modules.books.index");
        }
        if ctx.is("mobile") {
            ctx.get("/ui", mobile).name("ui").page("mobile.modules.ui.index");
            ctx.get("/lamson", lamson_mobile).name("lamson").page("mobile.modules.lamson.index");
            ctx.get("/books", books_mobile).name("books").page("mobile.modules.books.index");
        }
    }
}

async fn web(request: Request) -> laravel::Result<Response> {
    Ok(SaolaPage::new("web", "web.modules.ui.index", serde_json::json!({})).locale("vi").respond(&request).await)
}

async fn mobile(request: Request) -> laravel::Result<Response> {
    Ok(SaolaPage::new("mobile", "mobile.modules.ui.index", serde_json::json!({})).locale("vi").respond(&request).await)
}

async fn lamson_web(request: Request) -> laravel::Result<Response> {
    Ok(SaolaPage::new("web", "web.modules.lamson.index", serde_json::json!({})).locale("vi").respond(&request).await)
}

async fn lamson_mobile(request: Request) -> laravel::Result<Response> {
    Ok(SaolaPage::new("mobile", "mobile.modules.lamson.index", serde_json::json!({})).locale("vi").respond(&request).await)
}

async fn books_web(request: Request) -> laravel::Result<Response> {
    Ok(SaolaPage::new("web", "web.modules.books.index", serde_json::json!({})).locale("vi").respond(&request).await)
}

async fn books_mobile(request: Request) -> laravel::Result<Response> {
    Ok(SaolaPage::new("mobile", "mobile.modules.books.index", serde_json::json!({})).locale("vi").respond(&request).await)
}
