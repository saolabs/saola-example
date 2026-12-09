//! Token sign-in for apps that are not served by this origin (desktop, mobile, static hosting).
//!
//! Two transports, one user table, never mixed on a route: the browser page uses the session cookie and CSRF (web group);
//! these `api` routes accept only `Authorization: Bearer` (`SanctumGuard`) and create no session, so a cookie can never
//! authenticate them and there is nothing for a forged cross-site request to ride on. The token is shown once, at login.
mod handlers;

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
        if ctx.is("api") {
            ctx.post("/auth/token", handlers::issue).name("auth.token.issue");
            ctx.post("/auth/refresh", handlers::refresh).name("auth.token.refresh");
            ctx.delete("/auth/token", handlers::revoke)
                .name("auth.token.revoke")
                .middleware(Authenticate::via::<TokenGuard>());
            ctx.get("/auth/session", handlers::session)
                .name("auth.session")
                .middleware(Authenticate::via::<TokenGuard>());
        }
    }
}

