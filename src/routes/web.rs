use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{completed_todos, todos};

pub fn routes(route: &mut Router) {
    route.redirect("/", "/todos");

    resource!(todos::{index, store, update, destroy});
    resource!(completed_todos).single();

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
