use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Todo, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    for title in ["Try Laravel for Rust", "Build a todo app", "Wait for the Codex review"] {
        create!(Todo { title }).await?;
    }

    Ok(())
}
