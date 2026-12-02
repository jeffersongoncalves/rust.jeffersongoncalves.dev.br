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
