//! Màn thử tính năng thiết bị (`App.Native.*`). Chỉ có trang của context mobile, không có API.

use laravel::http::{Request, Response};
use saola_kit::{context::ContextRoutes, module::SaolaModule, page::SaolaPage};

pub struct Device;

impl SaolaModule for Device {
    fn name(&self) -> &'static str {
        "device"
    }

    fn routes(&self, ctx: &mut ContextRoutes<'_>) {
        if ctx.is("mobile") {
            ctx.get("/device", system).name("device").page("mobile.modules.device.index");
            ctx.get("/device/media", media).name("device.media").page("mobile.modules.device.media");
            ctx.get("/device/data", data).name("device.data").page("mobile.modules.device.data");
        }
    }
}

async fn render(view: &'static str, request: Request) -> laravel::Result<Response> {
    Ok(SaolaPage::new("mobile", view, serde_json::json!({})).locale("vi").respond(&request).await)
}

async fn system(request: Request) -> laravel::Result<Response> {
    render("mobile.modules.device.index", request).await
}

async fn media(request: Request) -> laravel::Result<Response> {
    render("mobile.modules.device.media", request).await
}

async fn data(request: Request) -> laravel::Result<Response> {
    render("mobile.modules.device.data", request).await
}
