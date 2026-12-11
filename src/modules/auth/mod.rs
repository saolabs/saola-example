//! Dual-transport sign-in sharing one `users` table, never mixed on a route:
//! - `web` uses the encrypted session cookie and CSRF (`AuthClient`).
//! - `api` accepts only `Authorization: Bearer` (`SanctumGuard` / `TokenGuard`) and creates no session.
mod handlers;

pub use handlers::web_state;

use laravel::auth::Authenticate;
use saola_kit::{context::ContextRoutes, module::SaolaModule, tokens::SanctumGuard};

use crate::models::User;

pub struct Auth;

pub type TokenGuard = SanctumGuard<User>;

pub fn guard() -> TokenGuard {
    SanctumGuard::<User>::new(|id| async move { User::find(id).await }).with_tokenable_type("User")
}

impl SaolaModule for Auth {
    fn name(&self) -> &'static str {
        "auth"
    }

    fn routes(&self, ctx: &mut ContextRoutes<'_>) {
        if ctx.is("web") {
            ctx.get("/login", handlers::web_page).name("auth.index").page("web.modules.auth.index");
            ctx.get("/auth/session", handlers::web_session).name("auth.session");
            ctx.post("/auth/login", handlers::web_login).name("auth.login");
            ctx.post("/auth/register", handlers::web_register).name("auth.register");
            ctx.post("/auth/logout", handlers::web_logout)
                .name("auth.logout")
                .middleware(Authenticate);
        }
        if ctx.is("app") {
            ctx.get("/login", handlers::app_page).name("auth.index").page("app.modules.auth.index");
        }
        if ctx.is("mobile") {
            ctx.get("/login", handlers::mobile_page).name("auth.index").page("mobile.modules.auth.index");
        }
        if ctx.is("api") {
            ctx.post("/auth/register", handlers::api_register).name("auth.register");
            ctx.post("/auth/token", handlers::issue).name("auth.token.issue");
            ctx.post("/auth/refresh", handlers::refresh).name("auth.token.refresh");
            ctx.delete("/auth/token", handlers::revoke)
                .name("auth.token.revoke")
                .middleware(Authenticate::via::<TokenGuard>());
            ctx.post("/auth/logout", handlers::revoke)
                .name("auth.token.logout")
                .middleware(Authenticate::via::<TokenGuard>());
            ctx.get("/auth/session", handlers::session)
                .name("auth.session")
                .middleware(Authenticate::via::<TokenGuard>());
        }
    }
}
