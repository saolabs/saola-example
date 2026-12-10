mod handlers;
mod service;

use saola_kit::{context::ContextRoutes, module::SaolaModule};

pub struct Todos;

impl SaolaModule for Todos {
    fn name(&self) -> &'static str {
        "todos"
    }

    fn routes(&self, ctx: &mut ContextRoutes<'_>) {
        if ctx.is("web") {
            ctx.get("/", handlers::page).name("todos").page("web.todo");
        }
        if ctx.is("api") {
            ctx.get("/todos", handlers::index).name("todos.index");
            ctx.get("/todos/stream", handlers::stream).name("todos.stream");
            ctx.post("/todos", handlers::store).name("todos.store");
            ctx.patch("/todos/{id}", handlers::update).name("todos.update");
            ctx.delete("/todos/{id}", handlers::destroy).name("todos.destroy");
        }
    }
}
