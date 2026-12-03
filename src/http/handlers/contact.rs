use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::Localized;
use crate::actions;

pub async fn index(Params(Localized { locale }): Params<Localized>) -> laravel::Result<Page> {
    let site = actions::site().await;
    let copy = actions::copy(&site, locale, "contact");

    head::merge(
        Head::new()
            .title(copy["title"].as_str().unwrap_or("Contact"))
            .description(copy["sub"].as_str().unwrap_or_default()),
    );

    Ok(inertia::render(
        "Contact",
        props! { copy, social => site["social"].clone() },
    ))
}
