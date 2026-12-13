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
            ctx.get("/device", page).name("device").page("mobile.modules.device.index");
        }
    }
}

async fn page(request: Request) -> laravel::Result<Response> {
    Ok(SaolaPage::new("mobile", "mobile.modules.device.index", serde_json::json!({}))
        .locale("vi")
        .respond(&request)
        .await)
}
