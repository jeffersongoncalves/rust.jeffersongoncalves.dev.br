use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::task;
use serde_json::json;

use super::Localized;
use crate::models::{Category, Project, Section};

pub async fn index(Params(_): Params<Localized>) -> laravel::Result<Page> {
    let (featured, categories, total, mine, filament, laravel) = task::try_join!(
        Project::query()
            .filter(Project::featured.eq(true) & !Project::category.is_in(Section::OUTSIDE_CATALOGUE))
            .order_by(Project::stars.desc())
            .order_by(Project::id)
            .limit(6)
            .get(),
        Category::query().get(),
        Project::query()
            .filter(!Project::category.is_in(Section::OUTSIDE_CATALOGUE))
            .count(),
        Project::query()
            .filter(Project::mine.eq(true) & !Project::category.is_in(Section::OUTSIDE_CATALOGUE))
            .count(),
        own_in("filament_plugin"),
        own_in("laravel_package"),
    )?;

    head::merge(
        Head::new()
            .title("Laravel, Filament & open source")
            .description("Open-source Laravel and Filament packages by Jefferson Gonçalves — this copy of the site runs on Laravel for Rust."),
    );

    Ok(inertia::render(
        "Home",
        props! {
            featured,
            categories,
            stats => json!({ "total": total, "mine": mine, "filament": filament, "laravel": laravel }),
        },
    ))
}

async fn own_in(category: &str) -> laravel::Result<u64> {
    Project::query()
        .filter(Project::mine.eq(true) & Project::category.eq(category))
        .count()
        .await
}
