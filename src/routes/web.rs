use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use laravel::http::File;

use crate::http::handlers::{
    about, assets, contact, editorials, feeds, home, links, llms, locales, mcp, open_source, privacy, projects,
    sitemap, sponsors, stack,
};

const LEGACY_PATHS: [&str; 20] = [
    "/about",
    "/projects",
    "/projects/{slug}",
    "/articles",
    "/articles/feed",
    "/articles/{slug}",
    "/news",
    "/news/feed",
    "/news/{slug}",
    "/blog",
    "/blog/feed",
    "/blog/{slug}",
    "/links",
    "/links/{slug}",
    "/open-source",
    "/stack",
    "/sponsors",
    "/developers/mcp",
    "/privacy",
    "/contact",
];

pub fn routes(route: &mut Router) {
    route.get("/", locales::show);

    // A fixed segment beats `{locale}`, so these never reach the page routes.
    route.get("/build/{*path}", assets::show);
    for file in assets::ROOT_FILES {
        route.get(file, async move || File::new(format!("public{file}")));
    }
    route.get("/sitemap.xml", sitemap::index);
    route.get("/llms.txt", llms::index);

    // Pre-i18n URLs still linked from elsewhere.
    for path in LEGACY_PATHS {
        route.get(path, locales::legacy);
    }

    route.prefix("/{locale}").group(|route| {
        route.get("/", home::index);
        route.get("/projects", projects::index);
        route.get("/projects/{project:slug}", projects::show);
        route.get("/links", links::index);
        route.get("/links/{project:slug}", links::show);
        route.get("/stack", stack::index);
        route.get("/open-source", open_source::index);
        route.get("/sponsors", sponsors::index);
        route.get("/about", about::index);
        route.get("/contact", contact::index);
        route.get("/privacy", privacy::index);
        route.get("/developers/mcp", mcp::index);
        route.get("/{section}", editorials::index);
        route.get("/{section}/feed", feeds::index);
        route.get("/{section}/{project:slug}", editorials::show);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
