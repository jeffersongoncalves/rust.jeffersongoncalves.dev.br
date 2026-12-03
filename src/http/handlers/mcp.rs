use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::Localized;
use crate::actions;
use crate::config::services::MainSite;

/// `/developers/mcp`: the guide to the MCP server, which only the main site runs.
pub async fn index(Params(Localized { locale }): Params<Localized>) -> laravel::Result<Page> {
    let site = actions::site().await;
    let copy = actions::copy(&site, locale, "mcp_guide");
    let body = [locale.short(), "en"]
        .into_iter()
        .map(|short| &site["mcp_body"][short])
        .find(|body| !body.is_null())
        .cloned()
        .unwrap_or_default();

    head::merge(
        Head::new()
            .title(copy["title"].as_str().unwrap_or("MCP Server"))
            .description(
                actions::copy(&site, locale, "seo")["mcp_guide"]
                    .as_str()
                    .unwrap_or_default(),
            ),
    );

    Ok(inertia::render(
        "Mcp",
        props! {
            copy,
            body,
            endpoint => format!("{}/mcp", laravel::config().section::<MainSite>().url.trim_end_matches('/')),
        },
    ))
}
