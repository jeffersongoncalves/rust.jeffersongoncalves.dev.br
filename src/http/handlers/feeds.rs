use laravel::prelude::*;
use laravel::url;

use super::editorials::{EditorialParams, heading};
use crate::models::Project;

/// `/{locale}/{section}/feed`: the newest 50 rows of an editorial section as RSS 2.0.
pub async fn index(Params(EditorialParams { locale, section }): Params<EditorialParams>) -> laravel::Result<Response> {
    let category = section.editorial_category().or_abort(404)?;

    let projects = Project::query()
        .filter(Project::category.eq(category))
        .order_by(Project::published_at.desc())
        .order_by(Project::id.desc())
        .limit(50)
        .get()
        .await?;

    let (title, description) = heading(section);
    let listing = url::to(&format!("/{}/{}", locale.code(), section.path()));

    let mut xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <rss version=\"2.0\" xmlns:atom=\"http://www.w3.org/2005/Atom\">\n<channel>\n\
         <title>{title} — Jefferson Gonçalves</title>\n<link>{listing}</link>\n\
         <description>{description}</description>\n<language>{}</language>\n\
         <atom:link href=\"{listing}/feed\" rel=\"self\" type=\"application/rss+xml\"/>\n",
        locale.code().replace('_', "-"),
    );

    for project in &projects {
        let link = escape(&format!("{listing}/{}", project.slug));

        xml.push_str(&format!(
            "<item>\n<title>{}</title>\n<link>{link}</link>\n<guid isPermaLink=\"true\">{link}</guid>\n",
            escape(&project.name),
        ));
        if let Some(published) = project.published_at {
            xml.push_str(&format!(
                "<pubDate>{}</pubDate>\n",
                published.format("%a, %d %b %Y %H:%M:%S +0000")
            ));
        }
        xml.push_str(&format!(
            "<description>{}</description>\n</item>\n",
            escape(project.title_in(locale))
        ));
    }
    xml.push_str("</channel>\n</rss>\n");

    Ok(Response::new(xml).with_header("content-type", "application/rss+xml; charset=utf-8"))
}

pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
