pub mod about;
pub mod assets;
pub mod contact;
pub mod editorials;
pub mod feeds;
pub mod home;
pub mod links;
pub mod llms;
pub mod locales;
pub mod mcp;
pub mod open_source;
pub mod privacy;
pub mod projects;
pub mod sitemap;
pub mod sponsors;
pub mod stack;

use serde::Deserialize;

use crate::models::Locale;

/// The `{locale}` prefix every page carries; an unknown locale is a 404.
#[derive(Deserialize)]
pub struct Localized {
    pub locale: Locale,
}
