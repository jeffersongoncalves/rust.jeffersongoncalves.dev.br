use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::Localized;
use crate::actions;

pub async fn index(Params(Localized { locale }): Params<Localized>) -> laravel::Result<Page> {
    let site = actions::site().await;
    let copy = actions::copy(&site, locale, "about");

    head::merge(
        Head::new()
            .title(format!(
                "{} {}",
                copy["title_1"].as_str().unwrap_or("Jefferson"),
                copy["title_2"].as_str().unwrap_or("Gonçalves.")
            ))
            .description(
                actions::copy(&site, locale, "seo")["about"]
                    .as_str()
                    .unwrap_or_default(),
            ),
    );

    Ok(inertia::render(
        "About",
        props! {
            copy,
            common => actions::copy(&site, locale, "common"),
            timeline => site["timeline"].clone(),
            education => site["education"].clone(),
            principles => site["principles"].clone(),
            github => site["social"]["github"].clone(),
        },
    ))
}
