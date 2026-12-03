use std::collections::HashMap;

use laravel::cache;
use laravel::db::{self, Json};
use laravel::http::client::{self, PendingRequest};
use laravel::model::row;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Deserializer};

use crate::config::services::MainSite;
use crate::models::{Category, Locale, Project};

#[derive(Deserialize)]
struct ExportPage {
    data: Vec<ExportProject>,
    next_after: Option<i64>,
    #[serde(default, deserialize_with = "object_or_empty")]
    categories: HashMap<String, HashMap<String, String>>,
}

#[derive(Deserialize)]
struct ExportProject {
    id: i64,
    slug: String,
    name: String,
    repo: Option<String>,
    category: String,
    #[serde(default, deserialize_with = "object_or_empty")]
    title: HashMap<String, String>,
    #[serde(default, deserialize_with = "object_or_empty")]
    content: HashMap<String, String>,
    language: Option<String>,
    topics: Option<Vec<String>>,
    versions: Option<Vec<String>>,
    #[serde(default)]
    stars: i64,
    #[serde(default)]
    downloads: i64,
    downloads_label: Option<String>,
    license: Option<String>,
    github_url: Option<String>,
    packagist_url: Option<String>,
    npm_url: Option<String>,
    docs_url: Option<String>,
    demo_url: Option<String>,
    #[serde(default)]
    featured: bool,
    #[serde(default)]
    mine: bool,
    #[serde(default)]
    indexable: bool,
    published_at: Option<Timestamp>,
}

#[derive(Deserialize)]
struct ExportReadme {
    html: Option<String>,
}

/// Pulls every published row (catalogue, editorial and links) from the main site's export API and replaces the local mirror with it.
pub async fn sync_catalogue() -> laravel::Result<()> {
    let api = export_api();
    let mut projects = Vec::new();
    let mut labels;
    let mut after = 0;

    loop {
        let page: ExportPage = api
            .get("/api/export/projects")
            .query([("after", after.to_string()), ("scope", "all".to_string())])
            .await?
            .json()?;

        projects.extend(page.data);
        labels = page.categories;

        match page.next_after {
            Some(next) => after = next,
            None => break,
        }
    }

    let mut counts: HashMap<&str, i64> = HashMap::new();
    for project in &projects {
        *counts.entry(project.category.as_str()).or_default() += 1;
    }

    // ponytail: full replace in one transaction, fine for a few thousand rows; upsert if it grows...
    db::transaction(async |_| {
        Project::query().delete().await?;
        Category::query().delete().await?;

        for chunk in projects.chunks(500) {
            Project::insert(chunk.iter().map(|project| {
                row!(Project {
                    remote_id: project.id,
                    slug: project.slug.clone(),
                    name: project.name.clone(),
                    repo: project.repo.clone(),
                    category: project.category.clone(),
                    title: Json(project.title.clone()),
                    content: Json(project.content.clone()),
                    language: project.language.clone(),
                    topics: Json(project.topics.clone().unwrap_or_default()),
                    versions: Json(project.versions.clone().unwrap_or_default()),
                    stars: project.stars,
                    downloads: project.downloads,
                    downloads_label: project.downloads_label.clone(),
                    license: project.license.clone(),
                    github_url: project.github_url.clone(),
                    packagist_url: project.packagist_url.clone(),
                    npm_url: project.npm_url.clone(),
                    docs_url: project.docs_url.clone(),
                    demo_url: project.demo_url.clone(),
                    featured: project.featured,
                    mine: project.mine,
                    indexable: project.indexable,
                    published_at: project.published_at,
                })
            }))
            .await?;
        }

        if !labels.is_empty() {
            Category::insert(labels.iter().map(|(value, by_locale)| {
                row!(Category {
                    value: value.clone(),
                    labels: Json(by_locale.clone()),
                    projects: counts.get(value.as_str()).copied().unwrap_or_default(),
                })
            }))
            .await?;
        }

        Ok(())
    })
    .await
}

/// The project's README HTML, already sanitized by the main site, cached for a day; `None` when the fetch fails.
pub async fn readme(slug: String) -> Option<String> {
    let html = cache::remember(&format!("readme:{slug}"), 24.hours(), async || {
        let body: ExportReadme = export_api()
            .get("/api/export/projects/{slug}/readme")
            .url_parameters([("slug", slug.as_str())])
            .await?
            .json()?;

        laravel::Result::Ok(body.html)
    })
    .await;

    html.unwrap_or_else(|error| {
        tracing::warn!(%slug, %error, "README fetch failed");
        None
    })
}

/// The main site's copy, stats, /stack items and /about data: fresh for an hour, served stale
/// for up to a week while it refreshes in the background, `null` when the fetch fails cold.
pub async fn site() -> serde_json::Value {
    let site = cache::flexible("site", 1.hour(), 7.days(), async || {
        let body: serde_json::Value = export_api().get("/api/export/site").await?.json()?;

        laravel::Result::Ok(body)
    })
    .await;

    site.unwrap_or_else(|error| {
        tracing::warn!(%error, "site export fetch failed");
        serde_json::Value::Null
    })
}

/// `copy.{locale}.{key}` from the site export, falling back to English.
pub fn copy(site: &serde_json::Value, locale: Locale, key: &str) -> serde_json::Value {
    [locale.short(), "en"]
        .into_iter()
        .map(|short| &site["copy"][short][key])
        .find(|value| !value.is_null())
        .cloned()
        .unwrap_or_default()
}

fn export_api() -> PendingRequest {
    let config = laravel::config();
    let site = config.section::<MainSite>();

    client::base_url(&site.url)
        .token(&site.token)
        .accept_json()
        .ensure_successful()
}

/// PHP encodes an empty map as `[]`, so accept that (or null) as an empty map...
fn object_or_empty<'de, D, T>(deserializer: D) -> Result<HashMap<String, T>, D::Error>
where
    D: Deserializer<'de>,
    T: serde::de::DeserializeOwned,
{
    match serde_json::Value::deserialize(deserializer)? {
        serde_json::Value::Object(map) => {
            serde_json::from_value(serde_json::Value::Object(map)).map_err(serde::de::Error::custom)
        }
        _ => Ok(HashMap::new()),
    }
}
