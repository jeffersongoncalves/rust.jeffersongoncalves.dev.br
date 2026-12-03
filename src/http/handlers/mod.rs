pub mod assets;
pub mod editorials;
pub mod home;
pub mod links;
pub mod locales;
pub mod open_source;
pub mod projects;
pub mod sponsors;
pub mod stack;

use serde::Deserialize;

use crate::models::Locale;

/// The `{locale}` prefix every page carries; an unknown locale is a 404.
#[derive(Deserialize)]
pub struct Localized {
    pub locale: Locale,
}
