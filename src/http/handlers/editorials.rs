use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Deserialize;

use super::projects::show_in;
use crate::models::{Locale, Project, Section};

/// `/{locale}/{section}` for the dated editorial sections: articles, news and blog.
#[derive(Deserialize)]
pub struct EditorialParams {
    pub locale: Locale,
    pub section: Section,
}

pub async fn index(Params(EditorialParams { section, .. }): Params<EditorialParams>) -> laravel::Result<Page> {
    let category = section.editorial_category().or_abort(404)?;

    // SQLite sorts NULL lowest, so undated rows land last on a descending order...
    let projects = Project::query()
        .filter(Project::category.eq(category))
        .order_by(Project::published_at.desc())
        .order_by(Project::id.desc())
        .paginate(12)
        .await?;

    let (title, description) = heading(section);
    head::merge(Head::new().title(title).description(description));

    Ok(inertia::render("Editorials/Index", props! { section, projects }))
}

/// The section's title and description, shared with its RSS feed.
pub fn heading(section: Section) -> (&'static str, &'static str) {
    match section {
        Section::News => ("News", "Tech and market news worth following."),
        Section::Blog => (
            "Blog",
            "Posts about Laravel, Filament, PHP and running this site in production.",
        ),
        _ => ("Articles", "Interesting articles and links worth reading."),
    }
}

pub async fn show(
    Params(EditorialParams { locale, section }): Params<EditorialParams>,
    project: Project,
) -> laravel::Result<Response> {
    show_in(section, locale, project).await
}
