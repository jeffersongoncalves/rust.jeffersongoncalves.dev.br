use super::Localized;
use crate::actions;
use crate::models::{Category, Project};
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
        .filter(Category::projects.gt(0))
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

pub async fn show(Params(Localized { locale }): Params<Localized>, project: Project) -> laravel::Result<Page> {
    let categories = Category::query().get().await?;

    head::merge(Head::new().title(&project.name).description(project.title_in(locale)));
    if !project.indexable {
        head::merge(Head::new().hidden_from_robots());
    }

    let slug = project.slug.clone();

    Ok(inertia::render(
        "Projects/Show",
        props! {
            project,
            categories,
            readme => inertia::defer(async move || actions::readme(slug).await),
        },
    ))
}
