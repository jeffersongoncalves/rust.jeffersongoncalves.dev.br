use std::collections::HashMap;

use laravel::db::Json;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// Locales the site serves as URL prefixes; project titles are keyed by their short form.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Locale {
    #[serde(rename = "pt_BR")]
    PtBr,
    #[serde(rename = "en")]
    En,
    #[serde(rename = "es")]
    Es,
    #[serde(rename = "fr")]
    Fr,
    #[serde(rename = "de")]
    De,
}

impl Locale {
    pub const ALL: [Locale; 5] = [Locale::PtBr, Locale::En, Locale::Es, Locale::Fr, Locale::De];

    pub fn code(self) -> &'static str {
        match self {
            Locale::PtBr => "pt_BR",
            Locale::En => "en",
            Locale::Es => "es",
            Locale::Fr => "fr",
            Locale::De => "de",
        }
    }

    pub fn short(self) -> &'static str {
        &self.code()[..2]
    }

    /// The locale named by the first segment of a path such as `/pt_BR/projects`, else English.
    pub fn from_path(path: &str) -> Locale {
        let segment = path.trim_start_matches('/').split('/').next().unwrap_or_default();

        Locale::ALL
            .into_iter()
            .find(|locale| locale.code() == segment)
            .unwrap_or(Locale::En)
    }
}

/// One catalogue row of the main site, refreshed by the hourly sync.
#[model(route_key = "slug")]
pub struct Project {
    #[serde(skip)]
    pub id: i64,
    #[serde(rename = "id")]
    pub remote_id: i64,
    pub slug: String,
    pub name: String,
    pub repo: Option<String>,
    pub category: String,
    pub title: Json<HashMap<String, String>>,
    pub language: Option<String>,
    pub topics: Json<Vec<String>>,
    pub versions: Json<Vec<String>>,
    pub stars: i64,
    pub downloads: i64,
    pub downloads_label: Option<String>,
    pub license: Option<String>,
    pub github_url: Option<String>,
    pub packagist_url: Option<String>,
    pub npm_url: Option<String>,
    pub docs_url: Option<String>,
    pub demo_url: Option<String>,
    pub featured: bool,
    pub mine: bool,
    pub indexable: bool,
    pub published_at: Option<Timestamp>,
}

impl Project {
    /// The title in the given locale, falling back to English and then the name.
    pub fn title_in(&self, locale: Locale) -> &str {
        [locale.short(), "en"]
            .into_iter()
            .find_map(|key| self.title.get(key).filter(|title| !title.is_empty()))
            .unwrap_or(&self.name)
    }
}

/// A catalogue category with its label in every locale and its row count.
#[model]
pub struct Category {
    #[serde(skip)]
    pub id: i64,
    pub value: String,
    pub labels: Json<HashMap<String, String>>,
    #[serde(rename = "count")]
    pub projects: i64,
}
