use laravel::foundation::ApplicationBuilder;
use laravel::head::{Head, OgType, Robots};
use laravel::prelude::*;
use laravel::{Application, inertia};

use crate::actions;
use crate::http::middleware::HandleInertiaRequests;
use crate::routes;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
        .with_head(|head, _| {
            head.defaults(
                Head::new()
                    .title_template("%s · Jefferson Gonçalves")
                    .canonical_with_query(["page"])
                    .og_type(OgType::Website)
                    .og_site_name("Jefferson Gonçalves"),
            );
            head.errors(Head::new().robots([Robots::NoIndex, Robots::Follow]));
        })
        .with_ticks(|ticks, _| {
            ticks
                .every(1.hour(), actions::sync_catalogue)
                .name("sync-projects")
                .immediately()
                .when(|host| host.is_server());
        })
}

pub fn create() -> Application {
    configure().create()
}
