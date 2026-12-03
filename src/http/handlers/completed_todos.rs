use laravel::inertia;
use laravel::prelude::*;

use crate::models::Todo;

pub async fn destroy() -> laravel::Result<Redirect> {
    let deleted = Todo::query().filter(Todo::completed.eq(true)).delete().await?;

    inertia::flash("toast", format!("完了済みの {deleted} 件を削除しました"))?;

    Ok(Redirect::back())
}
