use super::Localized;
use crate::actions;
use crate::models::Locale;
use crate::models::{Category, Project, Section};
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    #[default]
    Own,
    All,
}

#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "lowercase")]
pub enum Sort {
    #[default]
    Stars,
    Downloads,
    Name,
}

#[laravel::query]
#[derive(Serialize)]
pub struct Filters {
    #[default]
    #[validate(max_length(100))]
    search: String,
    #[default]
    cat: String,
    #[default]
    source: Source,
    #[default]
    sort: Sort,
    #[default]
    #[validate(max_length(50))]
    topic: String,
}

pub async fn index(Params(_): Params<Localized>, Query(mut filters): Query<Filters>) -> laravel::Result<Page> {
    if !filters
        .topic
        .bytes()
        .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    {
        filters.topic.clear();
    }

    let search = filters.search.trim();
    let order = match filters.sort {
        Sort::Downloads => Project::downloads.desc(),
        Sort::Name => Project::name.asc(),
        Sort::Stars => Project::stars.desc(),
    };

    let projects = Project::query()
        .filter(!Project::category.is_in(Section::OUTSIDE_CATALOGUE))
        .filter((!filters.cat.is_empty()).then(|| Project::category.eq(&filters.cat)))
        .filter((filters.source == Source::Own).then(|| Project::mine.eq(true)))
        .filter((!filters.topic.is_empty()).then(|| Project::topics.json_contains(&filters.topic)))
        .filter((!search.is_empty()).then(|| Project::name.contains(search) | Project::repo.contains(search)))
        .order_by(order)
        .order_by(Project::id)
        .paginate(12)
        .await?
        .appends(&filters);

    let categories = Category::query()
        .filter(Category::projects.gt(0) & !Category::value.is_in(Section::OUTSIDE_CATALOGUE))
        .order_by(Category::projects.desc())
        .get()
        .await?;

    head::merge(
        Head::new()
            .title("Projects")
            .description("Laravel, Filament and open-source projects, searchable by category, topic and popularity."),
    );

    Ok(inertia::render(
        "Projects/Index",
        props! { projects, filters, categories },
    ))
}

pub async fn show(Params(Localized { locale }): Params<Localized>, project: Project) -> laravel::Result<Response> {
    show_in(Section::Projects, locale, project).await
}

/// Renders a row under the section the URL names, or 301s it to its own section...
pub async fn show_in(section: Section, locale: Locale, project: Project) -> laravel::Result<Response> {
    if project.section() != section {
        let path = format!("/{}/{}/{}", locale.code(), project.section().path(), project.slug);

        return Ok(Redirect::to(path).permanent().into_response());
    }

    Ok(render_show(locale, project).await?.into_response())
}

async fn render_show(locale: Locale, project: Project) -> laravel::Result<Page> {
    let categories = Category::query().get().await?;

    head::merge(Head::new().title(&project.name).description(project.title_in(locale)));
    if !project.indexable {
        head::merge(Head::new().hidden_from_robots());
    }

    let slug = project.slug.clone();
    let has_readme = project.has_readme();

    Ok(inertia::render(
        "Projects/Show",
        props! {
            section => project.section(),
            has_readme,
            project,
            categories,
            readme => inertia::defer(async move || if has_readme { actions::readme(slug).await } else { None }),
        },
    ))
}
