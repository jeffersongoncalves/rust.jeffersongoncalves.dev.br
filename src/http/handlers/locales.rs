use laravel::prelude::*;

use crate::models::Locale;

/// Sends a bare `/` to the first Accept-Language the site serves, else English.
pub async fn show(request: Request) -> Redirect {
    let preferred = request
        .header("accept-language")
        .unwrap_or_default()
        .split(',')
        .find_map(|part| {
            let tag = part.split(';').next().unwrap_or_default().trim().to_lowercase();

            Locale::ALL.into_iter().find(|locale| {
                tag == locale.code().to_lowercase().replace('_', "-") || tag.split('-').next() == Some(locale.short())
            })
        });

    Redirect::to(format!("/{}", preferred.unwrap_or(Locale::En).code()))
}
