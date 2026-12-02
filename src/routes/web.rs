use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{home, locales, projects};

pub fn routes(route: &mut Router) {
    route.get("/", locales::show);

    route.prefix("/{locale}").group(|route| {
        route.get("/", home::index);
        route.get("/projects", projects::index);
        route.get("/projects/{project:slug}", projects::show);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
