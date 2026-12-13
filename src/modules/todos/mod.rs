mod handlers;
pub(crate) mod service;

use laravel::auth::Authenticate;
use saola_kit::{context::ContextRoutes, module::SaolaModule};

use crate::modules::auth::TokenGuard;

pub struct Todos;

impl SaolaModule for Todos {
    fn name(&self) -> &'static str {
        "todos"
    }

    fn routes(&self, ctx: &mut ContextRoutes<'_>) {
        if ctx.is("web") {
            ctx.get("/", handlers::page).name("todos").page("web.modules.todos.index");
            ctx.get("/todos", handlers::index)
                .name("todos.index")
                .middleware(Authenticate);
            ctx.get("/todos/stream", handlers::stream)
                .name("todos.stream")
                .middleware(Authenticate);
            ctx.post("/todos", handlers::store)
                .name("todos.store")
                .middleware(Authenticate);
            ctx.patch("/todos/{id}", handlers::update)
                .name("todos.update")
                .middleware(Authenticate);
            ctx.post("/todos/clear-done", handlers::clear)
                .name("todos.clear")
                .middleware(Authenticate);
            ctx.delete("/todos/{id}", handlers::destroy)
                .name("todos.destroy")
                .middleware(Authenticate);
        }
        if ctx.is("app") {
            ctx.get("/", handlers::app_page).name("todos").page("app.modules.todos.index");
        }
        if ctx.is("mobile") {
            ctx.get("/", handlers::mobile_page).name("todos").page("mobile.modules.todos.index");
        }
        if ctx.is("api") {
            ctx.get("/todos", handlers::index)
                .name("todos.index")
                .middleware(Authenticate::via::<TokenGuard>());
            ctx.get("/todos/stream", handlers::stream)
                .name("todos.stream")
                .middleware(Authenticate::via::<TokenGuard>());
            ctx.post("/todos", handlers::store)
                .name("todos.store")
                .middleware(Authenticate::via::<TokenGuard>());
            ctx.patch("/todos/{id}", handlers::update)
                .name("todos.update")
                .middleware(Authenticate::via::<TokenGuard>());
            ctx.post("/todos/clear-done", handlers::clear)
                .name("todos.clear")
                .middleware(Authenticate::via::<TokenGuard>());
            ctx.delete("/todos/{id}", handlers::destroy)
                .name("todos.destroy")
                .middleware(Authenticate::via::<TokenGuard>());
        }
    }
}
