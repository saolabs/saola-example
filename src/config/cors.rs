use http::HeaderName;
use laravel::config;
use laravel::config::cors::{Allowed, Cors};
use laravel::time::ToSpan;

#[config::section]
fn cors() -> Cors {
    Cors {
        paths: vec![
            "api/*".to_owned(),
            "/".to_owned(),
            "app".to_owned(),
            "app/*".to_owned(),
            "mobile".to_owned(),
            "mobile/*".to_owned(),
        ],
        methods: Allowed::Any,
        origins: Allowed::Any,
        origin_patterns: Vec::new(),
        headers: Allowed::Any,
        exposed_headers: ["x-saola-envelope", "x-saola-view-revision", "x-saola-language-revision"]
            .map(HeaderName::from_static)
            .to_vec(),
        max_age: Some(0.seconds().into()),
        credentials: false,
    }
}
