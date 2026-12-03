use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Sometimes;
use serde::{Deserialize, Serialize};

use crate::models::Todo;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Filter {
    #[default]
    All,
    Active,
    Completed,
}

#[laravel::query]
#[derive(Serialize)]
pub struct TodoFilters {
    #[default]
    pub filter: Filter,
}

#[laravel::input(fills = Todo)]
#[validate(anyone)]
pub struct NewTodo {
    #[validate(required, max_length(255))]
    pub title: String,
}

#[laravel::input(fills = Todo)]
#[validate(anyone, form = "edit")]
pub struct EditTodo {
    #[validate(required, max_length(255))]
    pub title: Sometimes<String>,
    pub completed: Sometimes<bool>,
}

pub async fn index(Query(filters): Query<TodoFilters>) -> laravel::Result<Page> {
    let query = match filters.filter {
        Filter::All => Todo::query(),
        Filter::Active => Todo::query().filter(Todo::completed.eq(false)),
        Filter::Completed => Todo::query().filter(Todo::completed.eq(true)),
    };
    let todos = query.order_by(Todo::id).get().await?;

    let remaining = Todo::query().filter(Todo::completed.eq(false)).count().await?;
    let completed = Todo::query().filter(Todo::completed.eq(true)).count().await?;

    Ok(inertia::render(
        "Todos/Index",
        props! { todos, filters, remaining, completed },
    ))
}

pub async fn store(Valid(input): Valid<NewTodo>) -> laravel::Result<Redirect> {
    create!(Todo { ..input }).await?;

    Ok(Redirect::back())
}

pub async fn update(mut todo: Todo, Valid(input): Valid<EditTodo>) -> laravel::Result<Redirect> {
    update!(todo { ..input }).await?;

    Ok(Redirect::back())
}

pub async fn destroy(todo: Todo) -> laravel::Result<Redirect> {
    todo.delete().await?;

    Ok(Redirect::back())
}
