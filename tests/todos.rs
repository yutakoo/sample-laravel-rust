use app::models::Todo;
use laravel::model::create;
use laravel::testing::prelude::*;

// 一覧

#[laravel::test]
async fn the_list_shows_todos_in_id_order(app: Application) -> laravel::Result<()> {
    create!(Todo {
        title: "牛乳を買う"
    })
    .await?;
    create!(Todo { title: "Rustの勉強" }).await?;

    app.get("/todos")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Todos/Index")
        .has_count("todos", 2)
        .equals("todos.0.title", "牛乳を買う")
        .equals("todos.0.completed", false)
        .equals("todos.1.title", "Rustの勉強");

    Ok(())
}

#[laravel::test]
async fn the_list_can_be_empty(app: Application) {
    app.get("/todos")
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("todos", 0);
}

// 追加

#[laravel::test]
async fn a_todo_can_be_added(app: Application) {
    app.post("/todos")
        .form([("title", "牛乳を買う")])
        .await
        .assert_redirect_to("/todos");

    app.assert_database_has("todos", json!({ "title": "牛乳を買う", "completed": false }))
        .await;
}

#[laravel::test]
async fn a_todo_needs_a_title(app: Application) {
    app.post("/todos")
        .from("/todos")
        .form([("title", "")])
        .await
        .assert_redirect_back_with_errors(&["title"]);

    app.assert_database_empty("todos").await;
}

#[laravel::test]
async fn a_title_may_not_be_longer_than_255_characters(app: Application) {
    let title = "あ".repeat(256);

    app.post("/todos")
        .from("/todos")
        .form([("title", title.as_str())])
        .await
        .assert_redirect_back_with_errors(&["title"]);

    app.assert_database_empty("todos").await;
}

#[laravel::test]
async fn new_todos_ignore_a_submitted_completed_flag(app: Application) {
    app.post("/todos")
        .json(json!({ "title": "牛乳を買う", "completed": true }))
        .await
        .assert_redirect();

    app.assert_database_has("todos", json!({ "title": "牛乳を買う", "completed": false }))
        .await;
}

// 更新

#[laravel::test]
async fn a_todo_can_be_completed_without_touching_its_title(app: Application) -> laravel::Result<()> {
    let todo = create!(Todo {
        title: "牛乳を買う"
    })
    .await?;

    app.patch(format!("/todos/{}", todo.id))
        .json(json!({ "completed": true }))
        .await
        .assert_redirect_to("/todos");

    let todo = Todo::find_or_fail(todo.id).await?;
    assert!(todo.completed);
    assert_eq!(todo.title, "牛乳を買う");

    Ok(())
}

#[laravel::test]
async fn a_todo_can_be_renamed_without_touching_its_status(app: Application) -> laravel::Result<()> {
    let todo = create!(Todo {
        title: "牛乳を買う",
        completed: true,
    })
    .await?;

    app.patch(format!("/todos/{}", todo.id))
        .json(json!({ "title": "牛乳を2本買う" }))
        .await
        .assert_redirect_to("/todos");

    let todo = Todo::find_or_fail(todo.id).await?;
    assert_eq!(todo.title, "牛乳を2本買う");
    assert!(todo.completed);

    Ok(())
}

#[laravel::test]
async fn a_todo_cannot_be_renamed_to_an_empty_title(app: Application) -> laravel::Result<()> {
    let todo = create!(Todo {
        title: "牛乳を買う"
    })
    .await?;

    app.patch(format!("/todos/{}", todo.id))
        .from("/todos")
        .json(json!({ "title": "" }))
        .await
        .assert_invalid(&["title"]);

    let todo = Todo::find_or_fail(todo.id).await?;
    assert_eq!(todo.title, "牛乳を買う");

    Ok(())
}

// 削除

#[laravel::test]
async fn a_todo_can_be_deleted(app: Application) -> laravel::Result<()> {
    let todo = create!(Todo {
        title: "牛乳を買う"
    })
    .await?;

    app.delete(format!("/todos/{}", todo.id))
        .await
        .assert_redirect_to("/todos");

    app.assert_model_missing(&todo).await;

    Ok(())
}

#[laravel::test]
async fn missing_todos_are_not_found(app: Application) {
    app.patch("/todos/999999")
        .json(json!({ "completed": true }))
        .await
        .assert_not_found();

    app.delete("/todos/999999").await.assert_not_found();
}