use laravel::prelude::*;

use crate::models::Locale;

/// Sends a bare `/` to the visitor's preferred locale.
pub async fn show(request: Request) -> Response {
    vary(redirect(&request, "").into_response())
}

/// Pre-i18n URLs such as `/about` or `/projects/{slug}` 301 to their locale-prefixed page, query kept.
pub async fn legacy(request: Request) -> Response {
    vary(redirect(&request, request.path()).permanent().into_response())
}

fn redirect(request: &Request, path: &str) -> Redirect {
    let full = request.full_url();
    let query = full.strip_prefix(request.url().as_str()).unwrap_or_default();

    Redirect::to(format!("/{}{path}{query}", preferred(request).code()))
}

// The target depends on a request header, so caches must key on it.
fn vary(response: Response) -> Response {
    response.with_header("vary", "Accept-Language")
}

/// The first Accept-Language the site serves, else English.
fn preferred(request: &Request) -> Locale {
    request
        .header("accept-language")
        .unwrap_or_default()
        .split(',')
        .find_map(|part| {
            let tag = part.split(';').next().unwrap_or_default().trim().to_lowercase();

            Locale::ALL.into_iter().find(|locale| {
                tag == locale.code().to_lowercase().replace('_', "-") || tag.split('-').next() == Some(locale.short())
            })
        })
        .unwrap_or(Locale::En)
}
