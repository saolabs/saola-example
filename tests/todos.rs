use laravel::testing::prelude::*;

#[laravel::test]
async fn the_todo_page_renders_with_saola(app: Application) {
    app.get("/").await.assert_ok().assert_see("todo-form");
}

#[laravel::test]
async fn todo_mutations_are_visible_from_the_shared_api(app: Application) {
    app.post("/api/todos")
        .json(json!({ "title": "  Đọc tài liệu Saola  " }))
        .await
        .assert_created()
        .assert_json(json!({ "id": 1, "title": "Đọc tài liệu Saola", "done": false }));

    app.get("/").await.assert_ok().assert_see("Đọc tài liệu Saola");

    app.patch("/api/todos/1")
        .json(json!({ "done": true }))
        .await
        .assert_ok()
        .assert_json(json!({ "id": 1, "done": true }));

    app.get("/api/todos")
        .await
        .assert_ok()
        .assert_json(json!([{ "id": 1, "title": "Đọc tài liệu Saola", "done": true }]));

    app.delete("/api/todos/1").await.assert_no_content();
    app.get("/api/todos").await.assert_ok().assert_json(json!([]));
    app.delete("/api/todos/1").await.assert_not_found();
}

#[laravel::test]
async fn a_todo_requires_a_nonblank_title(app: Application) {
    app.post("/api/todos")
        .json(json!({ "title": "    " }))
        .await
        .assert_status(422);
}
