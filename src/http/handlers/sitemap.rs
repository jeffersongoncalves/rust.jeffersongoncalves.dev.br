use laravel::prelude::*;
use laravel::url;

use super::feeds::escape;
use crate::models::{Locale, Project, Section};

const PAGES: [(&str, &str, &str); 13] = [
    ("", "daily", "1.0"),
    ("/blog", "weekly", "0.9"),
    ("/projects", "daily", "0.9"),
    ("/articles", "daily", "0.9"),
    ("/news", "daily", "0.9"),
    ("/links", "weekly", "0.8"),
    ("/open-source", "weekly", "0.8"),
    ("/about", "monthly", "0.6"),
    ("/stack", "monthly", "0.6"),
    ("/sponsors", "monthly", "0.5"),
    ("/developers/mcp", "monthly", "0.4"),
    ("/contact", "yearly", "0.3"),
    ("/privacy", "yearly", "0.3"),
];

/// `/sitemap.xml`: every page and indexable row in each locale, with hreflang alternates
/// so crawlers treat the five translations as one page.
pub async fn index() -> laravel::Result<Response> {
    let projects = Project::query()
        .filter(Project::indexable.eq(true))
        .order_by(Project::slug)
        .get()
        .await?;

    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\" xmlns:xhtml=\"http://www.w3.org/1999/xhtml\">\n",
    );

    for (path, frequency, priority) in PAGES {
        push(&mut xml, path, frequency, priority);
    }

    for project in &projects {
        let (frequency, priority) = match project.section() {
            Section::Blog => ("monthly", "0.8"),
            Section::Articles | Section::News => ("monthly", "0.6"),
            Section::Links => ("monthly", "0.5"),
            Section::Projects => ("weekly", "0.7"),
        };
        let path = format!("/{}/{}", project.section().path(), project.slug);

        push(&mut xml, &path, frequency, priority);
    }
    xml.push_str("</urlset>\n");

    Ok(Response::new(xml).with_header("content-type", "application/xml; charset=utf-8"))
}

fn push(xml: &mut String, path: &str, frequency: &str, priority: &str) {
    let at = |locale: Locale| escape(&url::to(&format!("/{}{path}", locale.code())));
    let mut alternates: String = Locale::ALL
        .into_iter()
        .map(|locale| {
            format!(
                "<xhtml:link rel=\"alternate\" hreflang=\"{}\" href=\"{}\"/>",
                locale.code().replace('_', "-"),
                at(locale)
            )
        })
        .collect();
    alternates.push_str(&format!(
        "<xhtml:link rel=\"alternate\" hreflang=\"x-default\" href=\"{}\"/>",
        at(Locale::En)
    ));

    for locale in Locale::ALL {
        xml.push_str(&format!(
            "<url><loc>{}</loc>{alternates}<changefreq>{frequency}</changefreq><priority>{priority}</priority></url>\n",
            at(locale)
        ));
    }
}
