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

    for title in ["Laravel for Rust を試す", "todo アプリを作る", "Codex のレビューを待つ"] {
        create!(Todo { title }).await?;
    }

    Ok(())
}
