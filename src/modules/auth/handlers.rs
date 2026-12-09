use laravel::auth::Authenticated;
use laravel::cookie::{Cookie, SameSite};
use laravel::time::ToSpan;
use laravel::hash::Password;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};
use saola_kit::envelope::{ClientAuthProjection, ClientAuthUser};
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

/// A browser app on the API's own site asks (header `x-saola-refresh: cookie`) to keep the refresh token in an HttpOnly cookie:
/// script on the page, an XSS included, can then never read it. The cookie only travels to the auth endpoints and never cross-site.
const COOKIE_MODE: &str = "cookie";
const REFRESH_COOKIE: &str = "saola_refresh";
const COOKIE_PATH: &str = "/api/auth";

fn wants_cookie(request: &Request) -> bool {
    request.header("x-saola-refresh") == Some(COOKIE_MODE)
}

fn refresh_cookie(token: &str) -> Cookie {
    Cookie::new(REFRESH_COOKIE, token).max_age(REFRESH_SECS.seconds()).path(COOKIE_PATH).http_only(true).same_site(SameSite::Strict)
}

/// The projection the client reads as `App.Auth`: public fields only, never the model.
fn projection(user: &User) -> ClientAuthProjection {
    ClientAuthProjection::authenticated(
        "web",
        ClientAuthUser::new(json!(user.id)).with_field("name", user.name.clone()).with_field("email", user.email.clone()),
    )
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
    let mut body = json!({ "token": pair.access_token, "expires_in": pair.expires_in, "auth": projection(user) });
    if cookie {
        Json(body).into_response().with_cookie(refresh_cookie(&pair.refresh_token)).with_header("cache-control", "no-store")
    } else {
        body["refresh_token"] = json!(pair.refresh_token);
        Json(body).into_response().with_header("cache-control", "no-store")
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
        Rotation::Invalid | Rotation::Reuse => Ok(StatusCode::UNAUTHORIZED.into_response().without_cookie(Cookie::new(REFRESH_COOKIE, "").path(COOKIE_PATH))),
    }
}

/// `DELETE /api/auth/token`: end this device's login (its access and refresh tokens), not the user's other devices.
pub async fn revoke() -> laravel::Result<Response> {
    if let Some(token) = current_access_token() {
        TokenStore::revoke_family(&token.tokenable_type, token.tokenable_id, &token.name).await?;
    }
    Ok(StatusCode::NO_CONTENT.into_response().without_cookie(Cookie::new(REFRESH_COOKIE, "").path(COOKIE_PATH)))
}

/// `GET /api/auth/session`: who this token belongs to; the client calls it at start-up to learn whether its stored token is
/// still good (a revoked or expired one answers 401 and the client forgets it).
pub async fn session(Authenticated(user): Authenticated<User>) -> Json<Value> {
    Json(json!({ "auth": projection(&user) }))
}
