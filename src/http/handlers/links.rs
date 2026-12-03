use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use super::Localized;
use super::projects::show_in;
use crate::models::{Category, Project, Section};

#[laravel::query]
#[derive(Serialize)]
pub struct Filters {
    #[default]
    #[validate(max_length(100))]
    search: String,
    #[default]
    cat: String,
}

pub async fn index(Params(_): Params<Localized>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    let search = filters.search.trim();
    let category = Section::LINK_CATEGORIES
        .contains(&filters.cat.as_str())
        .then_some(filters.cat.as_str());

    let projects = Project::query()
        .filter(category.map_or_else(
            || Project::category.is_in(Section::LINK_CATEGORIES),
            |category| Project::category.eq(category),
        ))
        .filter((!search.is_empty()).then(|| Project::name.contains(search)))
        .order_by(Project::name.asc())
        .order_by(Project::id)
        .paginate(24)
        .await?
        .appends(&filters);

    let categories = Category::query()
        .filter(Category::projects.gt(0) & Category::value.is_in(Section::LINK_CATEGORIES))
        .order_by(Category::projects.desc())
        .get()
        .await?;

    head::merge(Head::new().title("Links").description(
        "Sites, YouTube channels, learning resources and lists worth following, outside the code catalogue.",
    ));

    Ok(inertia::render("Links/Index", props! { projects, filters, categories }))
}

pub async fn show(Params(Localized { locale }): Params<Localized>, project: Project) -> laravel::Result<Response> {
    show_in(Section::Links, locale, project).await
}
