use laravel::testing::prelude::*;
use app::models::User;

async fn user(email: &str) {
    laravel::model::create!(User::factory() { email: email, password: "password" }).await.unwrap();
}

async fn token(app: &Application, email: &str) -> String {
    let body = app
        .post("/api/auth/token")
        .json(json!({ "email": email, "password": "password", "device_name": "test" }))
        .await
        .assert_ok()
        .json();
    body["token"].as_str().unwrap().to_owned()
}

#[laravel::test]
async fn a_token_is_issued_for_valid_credentials_and_names_its_user(app: Application) {
    user("lan@example.test").await;
    let token = token(&app, "lan@example.test").await;
    app.get("/api/auth/session")
        .header("authorization", &format!("Bearer {token}"))
        .await
        .assert_ok()
        .assert_json_path("auth.guards.web.user.email", "lan@example.test");
}

#[laravel::test]
async fn wrong_credentials_get_no_token_and_the_same_answer_for_unknown_emails(app: Application) {
    user("lan@example.test").await;
    for email in ["lan@example.test", "nobody@example.test"] {
        app.post("/api/auth/token")
            .json(json!({ "email": email, "password": "wrong", "device_name": "test" }))
            .await
            .assert_unprocessable();
    }
}

#[laravel::test]
async fn no_token_or_a_forged_one_is_unauthenticated(app: Application) {
    app.get("/api/auth/session").await.assert_unauthorized();
    app.get("/api/auth/session").header("authorization", "Bearer 1|nope").await.assert_unauthorized();
}

#[laravel::test]
async fn revoking_ends_this_device_only(app: Application) {
    user("lan@example.test").await;
    let phone = token(&app, "lan@example.test").await;
    let laptop = token(&app, "lan@example.test").await;
    app.delete("/api/auth/token").header("authorization", &format!("Bearer {phone}")).await.assert_no_content();
    app.get("/api/auth/session").header("authorization", &format!("Bearer {phone}")).await.assert_unauthorized();
    app.get("/api/auth/session").header("authorization", &format!("Bearer {laptop}")).await.assert_ok();
}

#[laravel::test]
async fn login_attempts_are_throttled(app: Application) {
    user("lan@example.test").await;
    for _ in 0..5 {
        app.post("/api/auth/token")
            .json(json!({ "email": "lan@example.test", "password": "wrong", "device_name": "t" }))
            .await
            .assert_unprocessable();
    }
    // the sixth is refused even with the right password
    app.post("/api/auth/token")
        .json(json!({ "email": "lan@example.test", "password": "password", "device_name": "t" }))
        .await
        .assert_too_many_requests();
}

async fn pair(app: &Application, email: &str) -> serde_json::Value {
    app.post("/api/auth/token")
        .json(json!({ "email": email, "password": "password", "device_name": "test" }))
        .await
        .assert_ok()
        .json()
}

#[laravel::test]
async fn refreshing_rotates_the_pair_and_a_replay_ends_the_device_login(app: Application) {
    user("lan@example.test").await;
    let first = pair(&app, "lan@example.test").await;
    assert_eq!(first["expires_in"], 900);
    let refresh = first["refresh_token"].as_str().unwrap();
    // The refresh token is not a bearer credential.
    app.get("/api/auth/session").header("authorization", &format!("Bearer {refresh}")).await.assert_unauthorized();

    let second = app.post("/api/auth/refresh").json(json!({ "refresh_token": refresh })).await.assert_ok().json();
    let access = second["token"].as_str().unwrap();
    app.get("/api/auth/session").header("authorization", &format!("Bearer {access}")).await.assert_ok();

    // Straight away: a race between two requests, so 409 and nothing is revoked.
    app.post("/api/auth/refresh").json(json!({ "refresh_token": refresh })).await.assert_status(409);
    app.get("/api/auth/session").header("authorization", &format!("Bearer {access}")).await.assert_ok();

    // Later: a replay. 401 and the whole device login is gone.
    app.travel(1.minute());
    app.post("/api/auth/refresh").json(json!({ "refresh_token": refresh })).await.assert_unauthorized();
    app.get("/api/auth/session").header("authorization", &format!("Bearer {access}")).await.assert_unauthorized();
}

#[laravel::test]
async fn logging_out_revokes_the_refresh_token_too(app: Application) {
    user("lan@example.test").await;
    let first = pair(&app, "lan@example.test").await;
    let (access, refresh) = (first["token"].as_str().unwrap(), first["refresh_token"].as_str().unwrap());
    app.delete("/api/auth/token").header("authorization", &format!("Bearer {access}")).await.assert_no_content();
    app.post("/api/auth/refresh").json(json!({ "refresh_token": refresh })).await.assert_unauthorized();
}

#[laravel::test]
async fn cookie_mode_keeps_the_refresh_token_out_of_the_body_and_rotates_through_the_cookie(app: Application) {
    user("lan@example.test").await;
    let login = app
        .post("/api/auth/token")
        .header("x-saola-refresh", "cookie")
        .json(json!({ "email": "lan@example.test", "password": "password", "device_name": "browser" }))
        .await;
    login.assert_ok();
    let body = login.json();
    assert!(body.get("refresh_token").is_none(), "the refresh token must not reach script");
    let set = login.header("set-cookie").unwrap().to_owned();
    assert!(set.contains("saola_refresh=") && set.contains("HttpOnly") && set.contains("SameSite=Strict") && set.contains("Path=/api/auth"), "{set}");
    let first = login.cookie("saola_refresh").unwrap();

    // without the marker header the cookie is not honoured (nothing a cross-site form can trigger)
    app.post("/api/auth/refresh").cookie("saola_refresh", &first).json(json!({})).await.assert_unprocessable();

    let next = app.post("/api/auth/refresh").header("x-saola-refresh", "cookie").cookie("saola_refresh", &first).json(json!({})).await;
    next.assert_ok();
    let body = next.json();
    assert!(body["token"].is_string() && body.get("refresh_token").is_none());
    assert_ne!(next.cookie("saola_refresh").unwrap(), first);

    // the spent cookie is a replay: refused and the cookie is cleared
    let replay = app.post("/api/auth/refresh").header("x-saola-refresh", "cookie").cookie("saola_refresh", &first).json(json!({})).await;
    assert!(replay.status() == 401 || replay.status() == 409);
}
