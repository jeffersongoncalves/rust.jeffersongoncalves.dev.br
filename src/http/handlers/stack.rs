use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::Localized;
use crate::actions;

pub async fn index(Params(Localized { locale }): Params<Localized>) -> laravel::Result<Page> {
    let site = actions::site().await;
    let copy = actions::copy(&site, locale, "stack");

    head::merge(
        Head::new()
            .title(copy["title"].as_str().unwrap_or("Stack"))
            .description(
                actions::copy(&site, locale, "seo")["stack"]
                    .as_str()
                    .unwrap_or_default(),
            ),
    );

    Ok(inertia::render(
        "Stack",
        props! { copy, items => site["stack"].clone() },
    ))
}
