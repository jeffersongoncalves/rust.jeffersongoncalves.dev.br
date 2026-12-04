use laravel::head::{self, Head};
use laravel::http::{Next, middleware};
use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::config::services::MainSite;
use crate::models::Locale;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let locales: Vec<&str> = Locale::ALL.iter().map(|locale| locale.code()).collect();

        Ok(props! {
            locale => Locale::from_path(request.path()).code(),
            locales,
            mainUrl => laravel::config().section::<MainSite>().url.clone(),
            stack => "rust",
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}

/// This port mirrors the main site, so every page names the main site's copy as canonical
/// (keeping `?page=`) and search engines index that one instead.
#[middleware]
pub async fn canonical_on_main_site(request: Request, next: Next) -> Response {
    let full = request.full_url();
    let page = full
        .split_once('?')
        .and_then(|(_, query)| query.split('&').find(|pair| pair.starts_with("page=")))
        .map(|pair| format!("?{pair}"))
        .unwrap_or_default();
    let main = laravel::config()
        .section::<MainSite>()
        .url
        .trim_end_matches('/')
        .to_owned();

    head::merge(Head::new().canonical_url(format!("{main}{}{page}", request.path())));

    next.run(request).await
}
