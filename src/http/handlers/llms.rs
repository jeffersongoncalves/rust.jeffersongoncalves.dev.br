use laravel::prelude::*;
use laravel::url;

use crate::models::{Locale, Project, Section};

const PAGES: [(&str, &str, &str); 10] = [
    ("", "Home", "overview, featured work and live stats"),
    ("/about", "About", "background, experience and working principles"),
    (
        "/projects",
        "Projects",
        "searchable catalogue of plugins, packages and starter kits",
    ),
    ("/articles", "Articles", "technical writing and notes"),
    ("/news", "News", "curated tech and market news"),
    ("/links", "Links", "curated external resources, sites and channels"),
    (
        "/open-source",
        "Open Source",
        "maintained packages and contribution stats",
    ),
    ("/stack", "Stack", "the Rust stack powering this port"),
    ("/sponsors", "Sponsors", "GitHub Sponsors and supporters"),
    (
        "/developers/mcp",
        "MCP Server",
        "how to query this portfolio from an AI assistant via MCP",
    ),
];

/// `/llms.txt` (llmstxt.org): a plain-text map of the site for language models.
pub async fn index() -> laravel::Result<Response> {
    let mut lines = vec![
        "# Jefferson Gonçalves".to_owned(),
        String::new(),
        "> Full-stack developer (Laravel, Livewire, Filament). Maintainer of open-source Filament plugins, \
         Laravel packages and starter kits, all MIT-licensed, with CI, tests and regular releases."
            .to_owned(),
        String::new(),
        "The Laravel for Rust port of jeffersongoncalves.dev.br. Every page is available in \
         English, Portuguese (Brazil), Spanish, French and German."
            .to_owned(),
        String::new(),
        "## Pages".to_owned(),
    ];
    for (path, label, note) in PAGES {
        lines.push(format!("- [{label}]({}): {note}", url::to(&format!("/en{path}"))));
    }

    let mine = Project::query()
        .filter(Project::mine.eq(true) & !Project::category.is_in(Section::OUTSIDE_CATALOGUE))
        .order_by(Project::name)
        .get()
        .await?;
    section(&mut lines, "Open Source Projects", &mine);

    for (heading, category) in [("Blog", "post"), ("Articles", "article"), ("News", "news")] {
        let rows = Project::query()
            .filter(Project::category.eq(category))
            .order_by(Project::published_at.desc())
            .get()
            .await?;
        section(&mut lines, heading, &rows);
    }

    let body = lines.join("\n") + "\n";

    Ok(Response::new(body).with_header("content-type", "text/plain; charset=utf-8"))
}

fn section(lines: &mut Vec<String>, heading: &str, projects: &[Project]) {
    lines.push(String::new());
    lines.push(format!("## {heading}"));

    for project in projects {
        let link = url::to(&format!("/en/{}/{}", project.section().path(), project.slug));
        let title = project.title_in(Locale::En);
        let note = if title == project.name {
            String::new()
        } else {
            format!(": {title}")
        };

        lines.push(format!("- [{}]({link}){note}", project.name));
    }
}
