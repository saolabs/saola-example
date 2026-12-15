//! Trang thử thư viện component saolaui (`/ui` trên web, `/mobile/ui` cho app native) và màn «Lam Sơn mini»
//! (`/lamson`, `/mobile/lamson`): vỏ + chat kiểu lamson-rust dựng bằng saolaui. Chỉ có trang, không có API.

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
        }
        if ctx.is("mobile") {
            ctx.get("/ui", mobile).name("ui").page("mobile.modules.ui.index");
            ctx.get("/lamson", lamson_mobile).name("lamson").page("mobile.modules.lamson.index");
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
