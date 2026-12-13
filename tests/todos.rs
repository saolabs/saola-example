use app::models::User;
use laravel::testing::prelude::*;

async fn user(name: &str, email: &str) -> User {
    laravel::model::create!(User::factory() { name: name, email: email, password: "password" })
        .await
        .unwrap()
}

async fn token_for(app: &Application, email: &str) -> String {
    let body = app
        .post("/api/auth/token")
        .json(json!({ "email": email, "password": "password", "device_name": "test" }))
        .await
        .assert_ok()
        .json();
    body["token"].as_str().unwrap().to_owned()
}

#[laravel::test]
async fn guests_see_the_login_form_and_cannot_access_todo_endpoints(app: Application) {
    app.get("/").await.assert_redirect_to("/login");
    app.get("/login")
        .await
        .assert_ok()
        .assert_see("auth-form")
        .assert_dont_see("todo-form");

    for path in ["/todos", "/todos/stream", "/api/todos", "/api/todos/stream"] {
        app.get(path)
            .header("accept", "application/json")
            .await
            .assert_unauthorized();
    }
    app.post("/todos")
        .header("accept", "application/json")
        .json(json!({ "title": "Secret" }))
        .await
        .assert_unauthorized();
    app.post("/api/todos")
        .json(json!({ "title": "Secret" }))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn bearer_todos_are_isolated_per_account(app: Application) {
    user("Alice", "alice@example.test").await;
    user("Bob", "bob@example.test").await;

    let alice_token = token_for(&app, "alice@example.test").await;
    let bob_token = token_for(&app, "bob@example.test").await;

    let created = app
        .post("/api/todos")
        .header("authorization", &format!("Bearer {alice_token}"))
        .json(json!({ "title": "  Việc riêng của Alice  " }))
        .await
        .assert_created()
        .assert_json(json!({ "id": 1, "title": "Việc riêng của Alice", "done": false }))
        .json();
    let alice_todo_id = created["id"].as_i64().unwrap();

    // Bob không thấy và không sửa/xoá được việc của Alice
    app.get("/api/todos")
        .header("authorization", &format!("Bearer {bob_token}"))
        .await
        .assert_ok()
        .assert_json(json!([]));

    app.patch(&format!("/api/todos/{alice_todo_id}"))
        .header("authorization", &format!("Bearer {bob_token}"))
        .json(json!({ "done": true }))
        .await
        .assert_not_found();

    app.delete(&format!("/api/todos/{alice_todo_id}"))
        .header("authorization", &format!("Bearer {bob_token}"))
        .await
        .assert_not_found();

    // Alice vẫn thao tác bình thường trên việc của mình
    app.patch(&format!("/api/todos/{alice_todo_id}"))
        .header("authorization", &format!("Bearer {alice_token}"))
        .json(json!({ "done": true }))
        .await
        .assert_ok()
        .assert_json(json!({ "id": alice_todo_id, "done": true }));

    app.get("/api/todos")
        .header("authorization", &format!("Bearer {alice_token}"))
        .await
        .assert_ok()
        .assert_json(json!([{ "id": alice_todo_id, "title": "Việc riêng của Alice", "done": true }]));

    app.delete(&format!("/api/todos/{alice_todo_id}"))
        .header("authorization", &format!("Bearer {alice_token}"))
        .await
        .assert_no_content();

    app.get("/api/todos")
        .header("authorization", &format!("Bearer {alice_token}"))
        .await
        .assert_ok()
        .assert_json(json!([]));
}

#[laravel::test]
async fn a_todo_requires_a_nonblank_title(app: Application) {
    user("Alice", "alice@example.test").await;
    let alice_token = token_for(&app, "alice@example.test").await;
    app.post("/api/todos")
        .header("authorization", &format!("Bearer {alice_token}"))
        .json(json!({ "title": "    " }))
        .await
        .assert_status(422);
}

#[laravel::test]
async fn web_session_todos_are_isolated_and_cookie_never_authenticates_api_routes(app: Application) {
    let alice = user("Alice", "alice@example.test").await;
    let bob = user("Bob", "bob@example.test").await;

    let alice_login = app
        .post("/auth/login")
        .json(json!({ "email": alice.email, "password": "password" }))
        .await;
    alice_login.assert_ok();

    let created = app
        .post("/todos")
        .with_cookies_from(&alice_login)
        .json(json!({ "title": "Việc web của Alice" }))
        .await
        .assert_created()
        .json();
    let alice_id = created["id"].as_i64().unwrap();

    // SSR cho Alice thấy việc của Alice; Bob thấy rỗng
    app.get("/")
        .with_cookies_from(&alice_login)
        .await
        .assert_ok()
        .assert_see("todo-form")
        .assert_see("Việc web của Alice");

    let bob_login = app
        .post("/auth/login")
        .json(json!({ "email": bob.email, "password": "password" }))
        .await;
    bob_login.assert_ok();

    app.get("/")
        .with_cookies_from(&bob_login)
        .await
        .assert_ok()
        .assert_see("todo-form")
        .assert_dont_see("Việc web của Alice");

    app.patch(&format!("/todos/{alice_id}"))
        .with_cookies_from(&bob_login)
        .json(json!({ "done": true }))
        .await
        .assert_not_found();

    // Tách biệt giao vận: cookie của web không bao giờ xác thực route /api/*
    app.get("/api/todos")
        .with_cookies_from(&alice_login)
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn split_contexts_app_and_mobile_expose_their_own_boot_configs(app: Application) {
    app.get("/app").await.assert_ok().assert_see("app.modules.todos.index");
    app.get("/app/login").await.assert_ok().assert_see("app.modules.auth.index");

    app.get("/mobile").await.assert_ok().assert_see("mobile.modules.todos.index");
    app.get("/mobile/login").await.assert_ok().assert_see("mobile.modules.auth.index");
}

#[laravel::test]
async fn priority_due_rename_and_clearing_done_todos(app: Application) {
    user("Alice", "alice@example.test").await;
    let auth = format!("Bearer {}", token_for(&app, "alice@example.test").await);
    let add = |body| app.post("/api/todos").header("authorization", &auth).json(body);

    add(json!({ "title": "Thường" })).await.assert_created();
    let urgent = add(json!({ "title": "Gấp", "priority": "high", "due": "today" }))
        .await
        .assert_created()
        .assert_json(json!({ "priority": "high", "due_label": "Hôm nay", "overdue": false }))
        .json();
    add(json!({ "title": "x", "priority": "urgent" })).await.assert_status(422);
    add(json!({ "title": "x", "due": "someday" })).await.assert_status(422);

    let id = urgent["id"].as_i64().unwrap();
    // chỉ đổi tên: trạng thái giữ nguyên
    app.patch(&format!("/api/todos/{id}"))
        .header("authorization", &auth)
        .json(json!({ "title": "Gấp lắm" }))
        .await
        .assert_ok()
        .assert_json(json!({ "title": "Gấp lắm", "done": false, "priority": "high" }));

    app.patch(&format!("/api/todos/{id}")).header("authorization", &auth).json(json!({ "done": true })).await.assert_ok();
    app.post("/api/todos/clear-done").header("authorization", &auth).await.assert_no_content();
    let left = app.get("/api/todos").header("authorization", &auth).await.assert_ok().json();
    assert_eq!(left.as_array().unwrap().len(), 1, "{left}");
}

#[laravel::test]
async fn the_web_page_renders_the_list_on_the_server(app: Application) {
    let alice = user("Alice", "alice@example.test").await;
    let auth = format!("Bearer {}", token_for(&app, "alice@example.test").await);
    for body in [json!({ "title": "Gấp", "priority": "high", "due": "today" }), json!({ "title": "Thường" })] {
        app.post("/api/todos").header("authorization", &auth).json(body).await.assert_created();
    }
    // "Ưu tiên cao" chỉ có khi template SSR chạy (dữ liệu JSON không chứa chữ này)
    app.get("/")
        .acting_as(&alice)
        .await
        .assert_ok()
        .assert_see("todo-form")
        .assert_see("Ưu tiên cao")
        .assert_dont_see("item item-hidden");
}
