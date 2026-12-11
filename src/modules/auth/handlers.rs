use laravel::auth::{Auth, Authenticated};
use laravel::cookie::{Cookie, SameSite};
use laravel::hash::Password;
use laravel::http::Redirect;
use laravel::model::create;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::ToSpan;
use laravel::validation::{ValidRequest, invalid};
use saola_kit::envelope::{AuthClientConfig, AuthEndpoints, AuthState, ClientAuthProjection, ClientAuthUser};
use saola_kit::page::SaolaPage;
use saola_kit::tokens::{Rotation, TokenStore, current_access_token};
use serde_json::{Value, json};

use crate::models::User;

/// The access token is a bearer credential, so it lives minutes; the refresh token (spent on every use) outlives it by weeks.
const ACCESS_SECS: i64 = 15 * 60;
const REFRESH_SECS: i64 = 30 * 86400;
/// What a token from this endpoint may do. Handlers that need more call `require_ability`.
const ABILITIES: &[&str] = &["todos"];

#[laravel::input]
#[validate(anyone)]
pub struct Issue {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    /// Names the token so the user can see and revoke one device.
    #[validate(required, max_length(100))]
    device_name: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct WebLogin {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length(100))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    email: String,
    #[validate(required, password)]
    password: Password,
    #[validate(max_length(100))]
    device_name: Option<String>,
}

/// A browser app on the API's own site asks (header `x-saola-refresh: cookie`) to keep the refresh token in an HttpOnly cookie:
/// script on the page, an XSS included, can then never read it. The cookie only travels to the auth endpoints and never cross-site.
const COOKIE_MODE: &str = "cookie";
const REFRESH_COOKIE: &str = "saola_refresh";
const COOKIE_PATH: &str = "/api/auth";

fn wants_cookie(request: &Request) -> bool {
    request.header("x-saola-refresh") == Some(COOKIE_MODE)
}

fn refresh_cookie(token: &str) -> Cookie {
    Cookie::new(REFRESH_COOKIE, token)
        .max_age(REFRESH_SECS.seconds())
        .path(COOKIE_PATH)
        .http_only(true)
        .same_site(SameSite::Strict)
}

/// The projection the client reads as `App.Auth`: public fields only, never the model.
pub fn projection(user: Option<&User>) -> ClientAuthProjection {
    match user {
        None => ClientAuthProjection::guest("web"),
        Some(user) => ClientAuthProjection::authenticated(
            "web",
            ClientAuthUser::new(json!(user.id))
                .with_field("name", user.name.clone())
                .with_field("email", user.email.clone()),
        ),
    }
}

pub fn web_config(request: &Request) -> AuthClientConfig {
    let token = request.session().ok().map(|s| s.token());
    AuthClientConfig::new(
        "web",
        token,
        AuthEndpoints {
            session: "/auth/session".into(),
            login: Some("/auth/login".into()),
            logout: "/auth/logout".into(),
        },
    )
}

pub fn web_state(request: &Request, user: Option<&User>) -> AuthState {
    AuthState {
        auth: projection(user),
        auth_client: web_config(request),
    }
}

/// `GET /auth/session`: who is signed in on the web session, with a fresh CSRF token (also for guests).
pub async fn web_session(auth: Auth<User>, request: Request) -> laravel::Result<Json<AuthState>> {
    let user = auth.user().await?;
    Ok(Json(web_state(&request, user.as_ref())))
}

async fn render_auth_page(context: &str, view: &str, auth: Auth<User>, request: Request) -> laravel::Result<Response> {
    let user = auth.user().await?;
    Ok(SaolaPage::new(context, view, json!({}))
        .title("Đăng nhập · Việc cần làm")
        .locale("vi")
        .auth_state(web_state(&request, user.as_ref()))
        .respond(&request)
        .await)
}

pub async fn web_page(auth: Auth<User>, request: Request) -> laravel::Result<Response> {
    if auth.user().await?.is_some() {
        return Ok(Redirect::to("/").into_response());
    }
    render_auth_page("web", "web.modules.auth.index", auth, request).await
}

pub async fn app_page(auth: Auth<User>, request: Request) -> laravel::Result<Response> {
    render_auth_page("app", "app.modules.auth.index", auth, request).await
}

pub async fn mobile_page(auth: Auth<User>, request: Request) -> laravel::Result<Response> {
    render_auth_page("mobile", "mobile.modules.auth.index", auth, request).await
}

/// `POST /auth/login`: sign in to the browser cookie session and return `{ auth, authClient }` with rotated CSRF.
pub async fn web_login(auth: Auth<User>, form: ValidRequest<WebLogin>) -> laravel::Result<Json<AuthState>> {
    let limit = Limit::per_minute(5);
    let key = format!("web-login:{}|{}", form.email.to_lowercase(), form.request().ip());
    rate_limit::check(&key, limit).await??;

    if let Err(err) = auth.attempt(&form.email, &form.password).remember(form.remember).await {
        rate_limit::hit(&key, limit).await?;
        return Err(err);
    }
    rate_limit::clear(&key).await?;

    let user = auth.user().await?;
    Ok(Json(web_state(form.request(), user.as_ref())))
}

/// `POST /auth/register`: register a new account and sign in to the browser cookie session.
pub async fn web_register(
    auth: Auth<User>,
    form: ValidRequest<Register>,
) -> laravel::Result<(StatusCode, Json<AuthState>)> {
    let limit = Limit::per_minute(10);
    let key = format!("web-register:{}", form.request().ip());
    rate_limit::check(&key, limit).await??;
    rate_limit::hit(&key, limit).await?;

    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
    })
    .await?;
    auth.login(&user).await?;

    Ok((StatusCode::CREATED, Json(web_state(form.request(), Some(&user)))))
}

/// `POST /auth/logout`: end the browser session and return guest `{ auth, authClient }`.
pub async fn web_logout(auth: Auth<User>, request: Request) -> laravel::Result<Json<AuthState>> {
    auth.logout().await?;
    Ok(Json(web_state(&request, None)))
}

/// `POST /api/auth/register`: create an account and immediately issue a bearer token pair.
pub async fn api_register(form: ValidRequest<Register>) -> laravel::Result<Response> {
    let limit = Limit::per_minute(10);
    let key = format!("api-register:{}", form.request().ip());
    rate_limit::check(&key, limit).await??;
    rate_limit::hit(&key, limit).await?;

    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
    })
    .await?;
    let device_name = form
        .device_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("app");
    let pair = TokenStore::issue_pair("User", user.id, device_name, ABILITIES, ACCESS_SECS, REFRESH_SECS).await?;
    Ok(session_response_with_status(
        &pair,
        &user,
        wants_cookie(form.request()),
        StatusCode::CREATED,
    ))
}

/// `POST /api/auth/token`: credentials in, one token out. The same wrong-credentials answer for an unknown email and a wrong
/// password, and failed attempts per email+address are counted so the endpoint cannot be used to guess passwords.
pub async fn issue(form: ValidRequest<Issue>) -> laravel::Result<Response> {
    let limit = Limit::per_minute(5);
    let key = format!("token:{}|{}", form.email.to_lowercase(), form.request().ip());
    rate_limit::check(&key, limit).await??;

    // No session here: look the user up and check the hash directly. An unknown email still pays for one bcrypt run, so the
    // response time does not reveal which emails are registered.
    let user = User::first_where(User::email.eq(form.email.as_str())).await?;
    let matches = match &user {
        Some(user) => laravel::hash::check(form.password.as_str(), &user.password).await,
        None => {
            let _ = laravel::hash::make(form.password.as_str()).await;
            false
        }
    };
    let Some(user) = user.filter(|_| matches) else {
        rate_limit::hit(&key, limit).await?;
        invalid!(email => "These credentials do not match our records.");
    };
    rate_limit::clear(&key).await?;

    let pair = TokenStore::issue_pair("User", user.id, &form.device_name, ABILITIES, ACCESS_SECS, REFRESH_SECS).await?;
    Ok(session_response(&pair, &user, wants_cookie(form.request())))
}

/// What the app stores and the client reads: `token` is the access token (name kept from the first version of this API). In
/// cookie mode the refresh token is only in `Set-Cookie`, never in the body.
fn session_response(pair: &saola_kit::tokens::TokenPair, user: &User, cookie: bool) -> Response {
    session_response_with_status(pair, user, cookie, StatusCode::OK)
}

fn session_response_with_status(
    pair: &saola_kit::tokens::TokenPair,
    user: &User,
    cookie: bool,
    status: StatusCode,
) -> Response {
    let mut body = json!({ "token": pair.access_token, "expires_in": pair.expires_in, "auth": projection(Some(user)) });
    if cookie {
        Json(body)
            .with_status(status)
            .with_cookie(refresh_cookie(&pair.refresh_token))
            .with_header("cache-control", "no-store")
    } else {
        body["refresh_token"] = json!(pair.refresh_token);
        Json(body).with_status(status).with_header("cache-control", "no-store")
    }
}

#[laravel::input]
#[validate(anyone)]
pub struct Refresh {
    /// Absent in cookie mode: the token then comes from the HttpOnly cookie.
    #[validate(max_length(200))]
    refresh_token: Option<String>,
}

/// `POST /api/auth/refresh`: spend a refresh token, get a new pair. A refresh token used twice (after the race window) means a
/// copy exists somewhere, so that device login is revoked and the user signs in again. Throttled per address.
pub async fn refresh(form: ValidRequest<Refresh>) -> laravel::Result<Response> {
    let limit = Limit::per_minute(30);
    let key = format!("refresh:{}", form.request().ip());
    rate_limit::check(&key, limit).await??;
    rate_limit::hit(&key, limit).await?;

    // A cookie is sent by the browser on its own, so it is only honoured with the header a cross-site form cannot set
    // (a custom header also forces a CORS preflight), on top of SameSite=Strict.
    let cookie_mode = wants_cookie(form.request());
    let token = match (&form.refresh_token, cookie_mode) {
        (Some(token), _) => token.clone(),
        (None, true) => match form.request().cookie(REFRESH_COOKIE) {
            Some(token) => token,
            None => return Ok(StatusCode::UNAUTHORIZED.into_response()),
        },
        (None, false) => invalid!(refresh_token => "The refresh token field is required."),
    };
    match TokenStore::rotate("User", &token, ABILITIES, ACCESS_SECS, REFRESH_SECS).await? {
        Rotation::Rotated { pair, tokenable_id } => match User::find(tokenable_id).await? {
            Some(user) => Ok(session_response(&pair, &user, cookie_mode)),
            None => Ok(StatusCode::UNAUTHORIZED.into_response()),
        },
        // Two requests of one client raced: the newest token is the valid one, ask again with it.
        Rotation::Concurrent => Ok(StatusCode::CONFLICT.into_response()),
        Rotation::Invalid | Rotation::Reuse => Ok(StatusCode::UNAUTHORIZED
            .into_response()
            .without_cookie(Cookie::new(REFRESH_COOKIE, "").path(COOKIE_PATH))),
    }
}

/// `DELETE /api/auth/token` or `POST /api/auth/logout`: end this device's login (its access and refresh tokens), not the user's other devices.
pub async fn revoke() -> laravel::Result<Response> {
    if let Some(token) = current_access_token() {
        TokenStore::revoke_family(&token.tokenable_type, token.tokenable_id, &token.name).await?;
    }
    Ok(StatusCode::NO_CONTENT
        .into_response()
        .without_cookie(Cookie::new(REFRESH_COOKIE, "").path(COOKIE_PATH)))
}

/// `GET /api/auth/session`: who this token belongs to; the client calls it at start-up to learn whether its stored token is
/// still good (a revoked or expired one answers 401 and the client forgets it).
pub async fn session(Authenticated(user): Authenticated<User>) -> Json<Value> {
    Json(json!({ "auth": projection(Some(&user)) }))
}
