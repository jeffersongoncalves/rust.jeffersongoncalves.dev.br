use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{editorials, home, links, locales, open_source, projects, sponsors, stack};

pub fn routes(route: &mut Router) {
    route.get("/", locales::show);

    route.prefix("/{locale}").group(|route| {
        route.get("/", home::index);
        route.get("/projects", projects::index);
        route.get("/projects/{project:slug}", projects::show);
        route.get("/links", links::index);
        route.get("/links/{project:slug}", links::show);
        route.get("/stack", stack::index);
        route.get("/open-source", open_source::index);
        route.get("/sponsors", sponsors::index);
        route.get("/{section}", editorials::index);
        route.get("/{section}/{project:slug}", editorials::show);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
