use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Sometimes;

use crate::models::Todo;

#[laravel::input(fills = Todo)]
#[validate(anyone)]
pub struct NewTodo {
    #[validate(required, max_length(255))]
    pub title: String,
}

#[laravel::input(fills = Todo)]
#[validate(anyone)]
pub struct EditTodo {
    #[validate(required, max_length(255))]
    pub title: Sometimes<String>,
    pub completed: Sometimes<bool>,
}

pub async fn index() -> laravel::Result<Page> {
    let todos = Todo::query().order_by(Todo::id).get().await?;

    Ok(inertia::render("Todos/Index", props! { todos }))
}

pub async fn store(Valid(input): Valid<NewTodo>) -> laravel::Result<Redirect> {
    create!(Todo { ..input }).await?;

    Ok(redirect!(index))
}

pub async fn update(mut todo: Todo, Valid(input): Valid<EditTodo>) -> laravel::Result<Redirect> {
    update!(todo { ..input }).await?;

    Ok(redirect!(index))
}

pub async fn destroy(todo: Todo) -> laravel::Result<Redirect> {
    todo.delete().await?;

    Ok(redirect!(index))
}
