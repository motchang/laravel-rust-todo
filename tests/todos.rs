use app::models::Todo;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_home_page_redirects_to_the_todo_list(app: Application) {
    app.get("/").await.assert_redirect_to("/todos");
}

#[laravel::test]
async fn the_todo_list_shows_every_todo(app: Application) -> laravel::Result<()> {
    Todo::factory().count(2).create().await?;
    Todo::factory().completed().create().await?;

    app.get("/todos")
        .await
        .assert_inertia()
        .component("Todos/Index")
        .has_count("todos", 3)
        .equals("remaining", 2)
        .equals("completed", 1)
        .equals("filters.filter", "all");

    Ok(())
}

#[laravel::test]
async fn the_todo_list_can_be_filtered(app: Application) -> laravel::Result<()> {
    let active = Todo::factory().create().await?;
    let done = Todo::factory().completed().create().await?;

    app.get("/todos?filter=active")
        .await
        .assert_inertia()
        .has_count("todos", 1)
        .equals("todos.0.id", active.id);

    app.get("/todos?filter=completed")
        .await
        .assert_inertia()
        .has_count("todos", 1)
        .equals("todos.0.id", done.id);

    app.get("/todos?filter=bogus")
        .await
        .assert_inertia()
        .has_count("todos", 2)
        .equals("filters.filter", "all");

    Ok(())
}

#[laravel::test]
async fn a_todo_can_be_created(app: Application) {
    app.post("/todos").form([("title", "Buy milk")]).await.assert_redirect();

    app.assert_database_has("todos", json!({ "title": "Buy milk", "completed": false }))
        .await;
}

#[laravel::test]
async fn a_todo_needs_a_title(app: Application) {
    app.post("/todos")
        .from("/todos")
        .form([("title", "")])
        .await
        .assert_redirect_back_with_errors(&["title"]);

    app.assert_database_count("todos", 0).await;
}

#[laravel::test]
async fn a_todo_can_be_completed_without_touching_its_title(app: Application) -> laravel::Result<()> {
    let todo = Todo::factory().create().await?;

    app.patch(route!(app::http::handlers::todos::update, &todo)?)
        .json(json!({ "completed": true }))
        .await
        .assert_redirect();

    let todo = Todo::find_or_fail(todo.id).await?;
    assert!(todo.completed);

    Ok(())
}

#[laravel::test]
async fn a_todo_can_be_renamed(app: Application) -> laravel::Result<()> {
    let todo = Todo::factory().create().await?;

    app.patch(route!(app::http::handlers::todos::update, &todo)?)
        .json(json!({ "title": "Renamed" }))
        .await
        .assert_redirect();

    let todo = Todo::find_or_fail(todo.id).await?;
    assert_eq!(todo.title, "Renamed");
    assert!(!todo.completed);

    Ok(())
}

#[laravel::test]
async fn a_rename_that_is_too_long_reports_its_error_on_the_edit_form(app: Application) -> laravel::Result<()> {
    let todo = Todo::factory().create().await?;

    app.patch(route!(app::http::handlers::todos::update, &todo)?)
        .from("/todos")
        .form([("title", "x".repeat(256))])
        .await
        .assert_redirect_back()
        .assert_invalid_in("edit", &["title"]);

    let unchanged = Todo::find_or_fail(todo.id).await?;
    assert_eq!(unchanged.title, todo.title);

    Ok(())
}

#[laravel::test]
async fn a_todo_can_be_deleted(app: Application) -> laravel::Result<()> {
    let todo = Todo::factory().create().await?;

    app.delete(route!(app::http::handlers::todos::destroy, &todo)?)
        .await
        .assert_redirect();

    app.assert_model_missing(&todo).await;

    Ok(())
}

#[laravel::test]
async fn completed_todos_can_be_cleared(app: Application) -> laravel::Result<()> {
    let active = Todo::factory().create().await?;
    Todo::factory().completed().count(2).create().await?;

    app.delete("/completed-todos").await.assert_redirect();

    app.assert_database_count("todos", 1).await;
    app.assert_model_exists(&active).await;

    Ok(())
}
