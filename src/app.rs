use laravel::{Application, foundation::ApplicationBuilder, model};
use saola_kit::SaolaServiceProvider;
use saola_kit::context::{ContextSpec, ContextTarget};

use crate::modules::{auth::Auth, device::Device, todos::Todos, ui::Ui};

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_services(|app| {
            app.instance(crate::modules::auth::guard());
        })
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<crate::models::User>>();
        })
        .with_routing(|routing, _| {
            routing.api(crate::routes::api::routes).health("/up");
        })
        .with_providers(|providers| {
            providers.add(
                SaolaServiceProvider::new()
                    .with_context(ContextSpec::new("web").with_target(ContextTarget::WebHydrate))
                    .with_context(
                        ContextSpec::new("app")
                            .with_prefix("/app")
                            .with_target(ContextTarget::WebHydrate),
                    )
                    .with_context(
                        ContextSpec::new("mobile")
                            .with_prefix("/mobile")
                            .with_target(ContextTarget::WebHydrate),
                    )
                    .with_context(
                        ContextSpec::new("api")
                            .with_prefix("/api")
                            .with_target(ContextTarget::Api),
                    )
                    .with_module(Auth)
                    .with_module(Todos)
                    .with_module(Device)
                    .with_module(Ui)
                    .with_minijinja_helpers(),
            );
        })
}

pub fn create() -> Application {
    configure().create()
}
