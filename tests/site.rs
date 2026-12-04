use laravel::http::client::{self, HttpFake as Fake};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use app::models::{Category, Project};

fn row(id: i64, slug: &str, category: &str, mine: bool, stars: i64) -> Value {
    json!({
        "id": id, "slug": slug, "name": slug, "repo": format!("jeffersongoncalves/{slug}"), "category": category,
        "title": { "en": format!("About {slug}"), "pt": format!("Sobre {slug}") }, "topics": ["laravel"],
        "versions": [], "stars": stars, "downloads": 10, "featured": mine, "mine": mine, "indexable": mine,
        "github_url": format!("https://github.com/jeffersongoncalves/{slug}"),
        "published_at": "2026-01-02T03:04:05.000000Z",
    })
}

fn post(id: i64, slug: &str) -> Value {
    let mut post = row(id, slug, "post", true, 0);
    post["content"] = json!({ "en": "<p>Hello</p>" });
    post["published_at"] = json!("2026-03-01T00:00:00.000000Z");

    post
}

fn labels() -> Value {
    json!({
        "filament_plugin": { "en": "Filament Plugin", "pt_BR": "Plugin Filament" },
        "laravel_package": { "en": "Laravel Package", "pt_BR": "Pacote Laravel" },
    })
}

fn first_page() -> Value {
    json!({
        "data": [row(1, "filament-a", "filament_plugin", true, 50), row(2, "laravel-b", "laravel_package", false, 90)],
        "next_after": 2,
        "categories": labels(),
    })
}

fn fake(after_zero: client::Sequence) -> Fake {
    client::fake()
        .with("main.test/api/export/projects?after=0&scope=all", after_zero)
        .with(
            "main.test/api/export/projects?after=2&scope=all",
            json!({ "data": [
                row(3, "filament-c", "filament_plugin", true, 5),
                row(4, "article-d", "article", true, 0),
                post(5, "post-e"),
                row(6, "site-f", "website", false, 0),
            ], "next_after": null, "categories": labels() }),
        )
        .with(
            "main.test/api/export/projects/*/readme",
            json!({ "html": "<h2>Install</h2>" }),
        )
        .with("main.test/api/export/site", site())
}

fn site() -> Value {
    json!({
        "copy": {
            "en": {
                "stack": { "title": "Technologies", "groups": { "platform": "Platform" } },
                "os": { "page_title": "Open Source", "sponsors_count": "3 public sponsors." },
                "sponsors": { "title_1": "Sponsor" },
                "nav": { "sponsors": "Sponsors" },
                "home": { "sponsors_body": "Keeping 70+ plugins alive." },
                "about": { "title_1": "Jefferson", "title_2": "Gonçalves." },
                "contact": { "title": "Contact" },
                "privacy": { "title": "Privacy policy", "sections": [{ "h": "Advertising (Google AdSense)" }] },
                "mcp_guide": { "title": "MCP Server" },
            },
            "pt": { "stack": { "title": "Tecnologias" } },
        },
        "stats": { "repos": 2, "public_sponsors": 3, "contributions": { "cells": [0, 4], "total": 9 }, "cards": [] },
        "social": { "sponsors": "https://github.com/sponsors/x", "email": "me@example.test", "github": "https://github.com/x" },
        "timeline": [{ "year": "2024", "title": { "en": "Dev" }, "period": { "en": "now" }, "desc": { "en": "Work" }, "stack": ["PHP"], "parallel": false }],
        "education": [],
        "principles": [{ "title": { "en": "Tests" }, "desc": { "en": "Always" } }],
        "mcp_body": { "en": "<h2>Endpoint</h2>", "es": "<h2>Endpoint ES</h2>" },
    })
}

async fn seed(app: &Application) -> Fake {
    let http = fake(client::sequence().push(first_page()));
    app.tick("sync-projects").await.unwrap();

    http
}

#[laravel::test]
async fn sync_mirrors_every_page_and_counts_categories(app: Application) -> laravel::Result<()> {
    let _http = seed(&app).await;

    assert_eq!(Project::query().count().await?, 6);

    let category = Category::query()
        .filter(Category::value.eq("filament_plugin"))
        .first()
        .await?
        .unwrap();
    assert_eq!(category.projects, 2);

    Ok(())
}

#[laravel::test]
async fn sync_drops_rows_the_main_site_no_longer_exports(app: Application) -> laravel::Result<()> {
    let _http = fake(client::sequence().push(first_page()).push(json!({
        "data": [row(1, "filament-a", "filament_plugin", true, 50)],
        "next_after": null,
        "categories": labels(),
    })));

    app.tick("sync-projects").await?;
    app.tick("sync-projects").await?;

    let slugs: Vec<String> = Project::query().pluck(Project::slug).await?;
    assert_eq!(slugs, ["filament-a"]);

    Ok(())
}

#[laravel::test]
async fn the_bare_root_redirects_to_the_preferred_locale(app: Application) {
    app.get("/")
        .header("accept-language", "pt-BR,pt;q=0.9")
        .await
        .assert_redirect_to("/pt_BR");
    app.get("/")
        .header("accept-language", "de-AT")
        .await
        .assert_redirect_to("/de");
    app.get("/").await.assert_redirect_to("/en");
}

#[laravel::test]
async fn home_shows_featured_projects_and_stats(app: Application) {
    let _http = seed(&app).await;

    app.get("/en")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Home")
        .equals("locale", "en")
        .equals("stack", "rust")
        .equals("stats.total", 3)
        .equals("stats.mine", 2)
        .equals("stats.filament", 2)
        .equals("featured.0.slug", "filament-a")
        .equals("featured.0.id", 1)
        .missing("featured.0.remote_id");
}

#[laravel::test]
async fn projects_list_own_projects_by_default(app: Application) {
    let _http = seed(&app).await;

    app.get("/en/projects")
        .await
        .assert_inertia()
        .component("Projects/Index")
        .equals("projects.total", 2)
        .equals("projects.data.0.slug", "filament-a")
        .equals("filters.source", "own");

    let total = async |query: &str| -> u64 {
        let page = app.get(format!("/en/projects?{query}")).await.assert_inertia();
        page.prop("projects.total").and_then(Value::as_u64).unwrap()
    };

    assert_eq!(total("source=all&sort=stars").await, 3);
    assert_eq!(total("source=all&cat=laravel_package").await, 1);
    assert_eq!(total("source=all&search=FILAMENT").await, 2);
    assert_eq!(total("source=all&topic=laravel").await, 3);
    assert_eq!(total("source=all&topic=nope").await, 0);
    assert_eq!(total("source=bogus&sort=bogus").await, 2);

    app.get("/en/projects?source=all&sort=stars")
        .await
        .assert_inertia()
        .equals("projects.data.0.slug", "laravel-b");
}

#[laravel::test]
async fn the_project_page_defers_the_readme(app: Application) {
    let _http = seed(&app).await;

    let page = app.get("/pt_BR/projects/filament-a").await.assert_inertia();

    page.component("Projects/Show")
        .equals("project.slug", "filament-a")
        .missing("readme")
        .deferred("default", &["readme"]);

    page.load_deferred_props().await.equals("readme", "<h2>Install</h2>");
}

#[laravel::test]
async fn about_contact_privacy_and_mcp_pages_render(app: Application) {
    let _http = seed(&app).await;

    app.get("/en/about")
        .await
        .assert_ok()
        .assert_inertia()
        .component("About")
        .equals("copy.title_1", "Jefferson")
        .equals("timeline.0.title.en", "Dev")
        .equals("principles.0.desc.en", "Always")
        .equals("github", "https://github.com/x");

    app.get("/pt_BR/contact")
        .await
        .assert_inertia()
        .component("Contact")
        .equals("copy.title", "Contact")
        .equals("social.email", "me@example.test");

    // The port's own policy, with the contact email filled in.
    let privacy = app.get("/pt_BR/privacy").await.assert_inertia();
    privacy
        .component("Privacy")
        .equals("copy.title", "Privacy policy")
        .missing("copy.sections");
    let first = privacy
        .prop("sections.0.p.0")
        .and_then(Value::as_str)
        .unwrap()
        .to_owned();
    assert!(
        first.contains("me@example.test") && first.starts_with("Este site"),
        "{first}"
    );

    app.get("/es/developers/mcp")
        .await
        .assert_inertia()
        .component("Mcp")
        .equals("body", "<h2>Endpoint ES</h2>")
        .equals("endpoint", "https://main.test/mcp");
    app.get("/de/developers/mcp")
        .await
        .assert_inertia()
        .equals("body", "<h2>Endpoint</h2>");
}

#[laravel::test]
async fn public_files_are_not_swallowed_by_the_locale_routes(app: Application) {
    app.get("/favicon.ico").await.assert_ok();
    app.get("/apple-touch-icon.png").await.assert_ok();
    app.get("/build/missing.js").await.assert_not_found();
    app.get("/build/../Cargo.toml").await.assert_not_found();
    app.get("/build/assets/%2E%2E/%2E%2E/Cargo.toml")
        .await
        .assert_not_found();
}

#[laravel::test]
async fn editorial_sections_have_rss_feeds(app: Application) {
    let _http = seed(&app).await;

    app.get("/pt_BR/blog/feed")
        .await
        .assert_ok()
        .assert_header("content-type", "application/rss+xml; charset=utf-8")
        .assert_see_html("<language>pt-BR</language>")
        .assert_see_html("/pt_BR/blog/post-e</link>")
        .assert_see_html("<description>Sobre post-e</description>")
        .assert_see_html("<pubDate>Sun, 01 Mar 2026 00:00:00 +0000</pubDate>");

    app.get("/en/projects/feed").await.assert_not_found();
}

#[laravel::test]
async fn crawler_files_list_the_site(app: Application) {
    let _http = seed(&app).await;

    app.get("/sitemap.xml")
        .await
        .assert_ok()
        .assert_see_html("/de/projects/filament-a</loc>")
        .assert_see_html("hreflang=\"pt-BR\"")
        // Third-party rows are noindex.
        .assert_dont_see("laravel-b");

    app.get("/llms.txt")
        .await
        .assert_ok()
        .assert_see("/en/projects/filament-a): About filament-a")
        .assert_see("## Blog\n- [post-e]");

    app.get("/robots.txt").await.assert_ok().assert_see("Content-Signal");
}

#[laravel::test]
async fn pages_defer_to_the_main_site_in_search(app: Application) {
    let _http = seed(&app).await;

    app.get("/en/blog?page=2&sort=x")
        .await
        .assert_head()
        .link("canonical", "https://main.test/en/blog?page=2")
        .has("robots");
    app.get("/pt_BR/projects/filament-a")
        .await
        .assert_head()
        .link("canonical", "https://main.test/pt_BR/projects/filament-a");
}

#[laravel::test]
async fn unprefixed_urls_redirect_to_the_preferred_locale(app: Application) {
    app.get("/about")
        .header("accept-language", "es")
        .await
        .assert_status(301)
        .assert_header("location", "/es/about");
    app.get("/projects?sort=stars")
        .await
        .assert_header("location", "/en/projects?sort=stars");
    app.get("/blog/post-e")
        .await
        .assert_header("location", "/en/blog/post-e");
}

#[laravel::test]
async fn unknown_pages_are_not_found(app: Application) {
    app.get("/en/projects/missing").await.assert_not_found();
    app.get("/xx/projects").await.assert_not_found();
}

#[laravel::test]
async fn editorial_sections_list_their_own_rows(app: Application) {
    let _http = seed(&app).await;

    app.get("/en/articles")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Editorials/Index")
        .equals("section", "articles")
        .equals("projects.total", 1)
        .equals("projects.data.0.slug", "article-d");

    app.get("/en/blog/post-e")
        .await
        .assert_inertia()
        .component("Projects/Show")
        .equals("section", "blog")
        .equals("project.content.en", "<p>Hello</p>");
}

#[laravel::test]
async fn links_list_external_rows_only(app: Application) {
    let _http = seed(&app).await;

    app.get("/en/links")
        .await
        .assert_inertia()
        .component("Links/Index")
        .equals("projects.total", 1)
        .equals("projects.data.0.slug", "site-f");

    app.get("/en/links?cat=awesome_list")
        .await
        .assert_inertia()
        .equals("projects.total", 0);
    app.get("/en/links/site-f")
        .await
        .assert_inertia()
        .equals("section", "links");
}

#[laravel::test]
async fn site_pages_render_the_exported_copy_and_stats(app: Application) {
    let _http = seed(&app).await;

    app.get("/pt_BR/stack")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Stack")
        .equals("copy.title", "Tecnologias")
        .equals("items.1.name", "Laravel for Rust")
        .equals(
            "items.1.description.pt",
            "Framework: rotas, modelos, migrations, cache, cliente HTTP e ticks agendados.",
        );

    // A section the locale lacks falls back to English.
    app.get("/pt_BR/open-source")
        .await
        .assert_inertia()
        .component("OpenSource")
        .equals("copy.sponsors_count", "3 public sponsors.")
        .equals("stats.contributions.total", 9)
        .equals("sponsorsBody", "Keeping 70+ plugins alive.")
        .equals("top.0.slug", "laravel-b");

    app.get("/en/sponsors")
        .await
        .assert_inertia()
        .component("Sponsors")
        .equals("copy.title_1", "Sponsor")
        .equals("sponsors", 3)
        .equals("social.sponsors", "https://github.com/sponsors/x");
}

#[laravel::test]
async fn rows_requested_under_another_section_redirect_to_their_own(app: Application) {
    let _http = seed(&app).await;

    app.get("/en/projects/article-d")
        .await
        .assert_redirect_to("/en/articles/article-d");
    app.get("/pt_BR/news/filament-a")
        .await
        .assert_redirect_to("/pt_BR/projects/filament-a");
    app.get("/en/links/post-e").await.assert_redirect_to("/en/blog/post-e");
    app.get("/en/bogus").await.assert_not_found();
    app.get("/en/articles/missing").await.assert_not_found();
}
