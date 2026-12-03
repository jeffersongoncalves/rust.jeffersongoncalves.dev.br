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
    pub content: Json<HashMap<String, String>>,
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

    pub fn section(&self) -> Section {
        Section::of(&self.category)
    }

    /// Editorial rows and sites, videos and channels link out instead of mirroring a README.
    pub fn has_readme(&self) -> bool {
        !matches!(
            self.category.as_str(),
            "article" | "news" | "post" | "website" | "youtube_channel" | "youtube_video"
        )
    }
}

/// The public section a row lives under, mirroring the main site's `ProjectCategory::editorialSection()` / `linksSection()`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Section {
    Projects,
    Articles,
    News,
    Blog,
    Links,
}

impl Section {
    pub const LINK_CATEGORIES: [&str; 5] = [
        "website",
        "youtube_channel",
        "youtube_video",
        "learning_resource",
        "awesome_list",
    ];

    /// Every category kept out of the `/projects` catalogue.
    pub const OUTSIDE_CATALOGUE: [&str; 8] = [
        "article",
        "news",
        "post",
        "website",
        "youtube_channel",
        "youtube_video",
        "learning_resource",
        "awesome_list",
    ];

    pub fn of(category: &str) -> Section {
        match category {
            "article" => Section::Articles,
            "news" => Section::News,
            "post" => Section::Blog,
            category if Section::LINK_CATEGORIES.contains(&category) => Section::Links,
            _ => Section::Projects,
        }
    }

    pub fn path(self) -> &'static str {
        match self {
            Section::Projects => "projects",
            Section::Articles => "articles",
            Section::News => "news",
            Section::Blog => "blog",
            Section::Links => "links",
        }
    }

    /// The single category an editorial section lists.
    pub fn editorial_category(self) -> Option<&'static str> {
        match self {
            Section::Articles => Some("article"),
            Section::News => Some("news"),
            Section::Blog => Some("post"),
            Section::Projects | Section::Links => None,
        }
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
