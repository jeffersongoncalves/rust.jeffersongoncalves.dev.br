use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::task;

use super::Localized;
use crate::actions;
use crate::models::{Category, Project};

pub async fn index(Params(Localized { locale }): Params<Localized>) -> laravel::Result<Page> {
    let site = actions::site().await;
    let (top, categories) = task::try_join!(
        Project::query()
            .order_by(Project::stars.desc())
            .order_by(Project::id)
            .limit(6)
            .get(),
        Category::query().get(),
    )?;
    let copy = actions::copy(&site, locale, "os");

    head::merge(
        Head::new()
            .title(copy["page_title"].as_str().unwrap_or("Open Source"))
            .description(
                actions::copy(&site, locale, "seo")["open_source"]
                    .as_str()
                    .unwrap_or_default(),
            ),
    );

    Ok(inertia::render(
        "OpenSource",
        props! {
            copy,
            sponsorsBody => actions::copy(&site, locale, "home")["sponsors_body"].clone(),
            stats => site["stats"].clone(),
            sponsorsUrl => site["social"]["sponsors"].clone(),
            top,
            categories,
        },
    ))
}
