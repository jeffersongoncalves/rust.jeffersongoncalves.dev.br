pub mod editorials;
pub mod home;
pub mod links;
pub mod locales;
pub mod projects;

use serde::Deserialize;

use crate::models::Locale;

/// The `{locale}` prefix every page carries; an unknown locale is a 404.
#[derive(Deserialize)]
pub struct Localized {
    pub locale: Locale,
}
