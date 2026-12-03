use laravel::http::File;
use laravel::prelude::*;
use serde::Deserialize;

/// Files in `public/` the framework would serve itself, were `/{locale}/...` not matching them first.
pub const ROOT_FILES: [&str; 6] = [
    "/robots.txt",
    "/favicon.ico",
    "/favicon-16x16.png",
    "/favicon-32x32.png",
    "/apple-touch-icon.png",
    "/android-icon-192x192.png",
];

#[derive(Deserialize)]
pub struct Asset {
    path: String,
}

/// `/build/{*path}`: the Vite bundle.
pub async fn show(Params(Asset { path }): Params<Asset>) -> laravel::Result<File> {
    path.split('/')
        .all(|segment| !matches!(segment, "" | "." | ".."))
        .then_some(())
        .or_abort(404)?;

    Ok(File::new(format!("public/build/{path}")))
}
