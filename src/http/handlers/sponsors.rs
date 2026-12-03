use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::Localized;
use crate::actions;

pub async fn index(Params(Localized { locale }): Params<Localized>) -> laravel::Result<Page> {
    let site = actions::site().await;

    head::merge(
        Head::new()
            .title(
                actions::copy(&site, locale, "nav")["sponsors"]
                    .as_str()
                    .unwrap_or("Sponsors"),
            )
            .description(
                actions::copy(&site, locale, "seo")["sponsors"]
                    .as_str()
                    .unwrap_or_default(),
            ),
    );

    Ok(inertia::render(
        "Sponsors",
        props! {
            copy => actions::copy(&site, locale, "sponsors"),
            sponsors => site["stats"]["public_sponsors"].clone(),
            social => site["social"].clone(),
        },
    ))
}
