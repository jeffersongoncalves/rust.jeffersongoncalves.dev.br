use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use super::Localized;
use crate::actions;

// This page lists the Rust port's own stack; only the headings come from the main site.
pub async fn index(Params(Localized { locale }): Params<Localized>) -> laravel::Result<Page> {
    let site = actions::site().await;
    let copy = actions::copy(&site, locale, "stack");
    let seo = json!({
        "pt": "A stack por trás desta versão do site: Laravel for Rust, Inertia, Vue, Tailwind, PostgreSQL e o deploy em Docker.",
        "en": "The stack behind this version of the site: Laravel for Rust, Inertia, Vue, Tailwind, PostgreSQL and the Docker deploy.",
        "es": "La stack detrás de esta versión del sitio: Laravel for Rust, Inertia, Vue, Tailwind, PostgreSQL y el deploy en Docker.",
        "fr": "La stack derrière cette version du site : Laravel for Rust, Inertia, Vue, Tailwind, PostgreSQL et le déploiement Docker.",
        "de": "Der Stack hinter dieser Version der Seite: Laravel for Rust, Inertia, Vue, Tailwind, PostgreSQL und das Docker-Deployment.",
    });

    head::merge(
        Head::new()
            .title(copy["title"].as_str().unwrap_or("Stack"))
            .description(seo[locale.short()].as_str().unwrap_or_default()),
    );

    Ok(inertia::render("Stack", props! { copy, items => items() }))
}

fn item(group: &str, name: &str, version: &str, url: &str, description: [&str; 5]) -> Value {
    let [pt, en, es, fr, de] = description;

    json!({
        "group": group, "name": name, "version": version, "url": url, "author": false,
        "description": { "pt": pt, "en": en, "es": es, "fr": fr, "de": de },
    })
}

fn items() -> Value {
    json!([
        item(
            "platform",
            "Rust",
            "1.100",
            "https://www.rust-lang.org",
            [
                "Linguagem do servidor: um único binário nativo, sem runtime.",
                "The server language: one native binary, no runtime.",
                "El lenguaje del servidor: un único binario nativo, sin runtime.",
                "Le langage du serveur : un seul binaire natif, sans runtime.",
                "Die Serversprache: ein einziges natives Binary ohne Runtime.",
            ]
        ),
        item(
            "platform",
            "Laravel for Rust",
            "0.1.4",
            "https://crates.io/crates/laravel-rust",
            [
                "Framework: rotas, modelos, migrations, cache, cliente HTTP e ticks agendados.",
                "The framework: routes, models, migrations, cache, HTTP client and scheduled ticks.",
                "El framework: rutas, modelos, migraciones, caché, cliente HTTP y ticks programados.",
                "Le framework : routes, modèles, migrations, cache, client HTTP et ticks planifiés.",
                "Das Framework: Routen, Models, Migrationen, Cache, HTTP-Client und geplante Ticks.",
            ]
        ),
        item(
            "platform",
            "Tokio",
            "1.54",
            "https://tokio.rs",
            [
                "Runtime assíncrono que atende as requisições e a sincronização do catálogo.",
                "Async runtime serving requests and the catalogue sync.",
                "Runtime asíncrono que atiende las peticiones y la sincronización del catálogo.",
                "Runtime asynchrone qui sert les requêtes et la synchronisation du catalogue.",
                "Asynchrone Runtime für Requests und den Katalog-Sync.",
            ]
        ),
        item(
            "frontend",
            "Inertia",
            "3.11",
            "https://inertiajs.com",
            [
                "Liga o servidor Rust às páginas Vue sem uma API separada.",
                "Connects the Rust server to Vue pages without a separate API.",
                "Conecta el servidor Rust a las páginas Vue sin una API aparte.",
                "Relie le serveur Rust aux pages Vue sans API séparée.",
                "Verbindet den Rust-Server ohne eigene API mit den Vue-Seiten.",
            ]
        ),
        item(
            "frontend",
            "Vue",
            "3.5",
            "https://vuejs.org",
            [
                "Componentes das páginas, em TypeScript.",
                "Page components, written in TypeScript.",
                "Componentes de las páginas, en TypeScript.",
                "Composants des pages, écrits en TypeScript.",
                "Seitenkomponenten, in TypeScript geschrieben.",
            ]
        ),
        item(
            "frontend",
            "Tailwind CSS",
            "4.3",
            "https://tailwindcss.com",
            [
                "Estilos, com o mesmo tema do site principal.",
                "Styling, sharing the main site's theme.",
                "Estilos, con el mismo tema del sitio principal.",
                "Styles, avec le même thème que le site principal.",
                "Styling mit demselben Theme wie die Hauptseite.",
            ]
        ),
        item(
            "frontend",
            "Vite",
            "8",
            "https://vite.dev",
            [
                "Build dos assets do frontend.",
                "Builds the frontend assets.",
                "Build de los assets del frontend.",
                "Build des assets du frontend.",
                "Baut die Frontend-Assets.",
            ]
        ),
        item(
            "data",
            "PostgreSQL",
            "",
            "https://www.postgresql.org",
            [
                "Guarda o espelho do catálogo de projetos.",
                "Stores the mirror of the project catalogue.",
                "Guarda el espejo del catálogo de proyectos.",
                "Stocke le miroir du catalogue de projets.",
                "Speichert den Spiegel des Projektkatalogs.",
            ]
        ),
        item(
            "data",
            "SQLx",
            "0.9",
            "https://github.com/launchbadge/sqlx",
            [
                "Driver do banco usado pelo framework.",
                "The database driver under the framework.",
                "El driver de base de datos bajo el framework.",
                "Le driver de base de données sous le framework.",
                "Der Datenbanktreiber unter dem Framework.",
            ]
        ),
        item(
            "infra",
            "Docker",
            "",
            "https://www.docker.com",
            [
                "Imagem Debian slim com o binário, os assets e um healthcheck.",
                "Debian slim image with the binary, the assets and a healthcheck.",
                "Imagen Debian slim con el binario, los assets y un healthcheck.",
                "Image Debian slim avec le binaire, les assets et un healthcheck.",
                "Debian-slim-Image mit Binary, Assets und Healthcheck.",
            ]
        ),
        item(
            "infra",
            "GitHub Actions + GHCR",
            "",
            "https://github.com/jeffersongoncalves/rust.jeffersongoncalves.dev.br",
            [
                "Testes e build da imagem a cada push.",
                "Tests and the image build on every push.",
                "Tests y build de la imagen en cada push.",
                "Tests et build de l'image à chaque push.",
                "Tests und Image-Build bei jedem Push.",
            ]
        ),
        item(
            "infra",
            "Kronn.io",
            "",
            "https://kronn.io",
            [
                "Hospeda o container; o Traefik só envia tráfego quando ele está saudável.",
                "Hosts the container; Traefik only routes to it once healthy.",
                "Aloja el contenedor; Traefik solo le envía tráfico cuando está sano.",
                "Héberge le conteneur ; Traefik ne l'expose qu'une fois sain.",
                "Hostet den Container; Traefik leitet erst weiter, wenn er gesund ist.",
            ]
        ),
        item(
            "infra",
            "Cloudflare",
            "",
            "https://www.cloudflare.com",
            [
                "DNS, TLS e proxy na frente do servidor.",
                "DNS, TLS and the proxy in front of the server.",
                "DNS, TLS y proxy delante del servidor.",
                "DNS, TLS et proxy devant le serveur.",
                "DNS, TLS und Proxy vor dem Server.",
            ]
        ),
        item(
            "quality",
            "Clippy + rustfmt",
            "",
            "https://github.com/rust-lang/rust-clippy",
            [
                "Lint e formatação do código Rust.",
                "Lints and formats the Rust code.",
                "Lint y formato del código Rust.",
                "Lint et formatage du code Rust.",
                "Lint und Formatierung des Rust-Codes.",
            ]
        ),
        item(
            "quality",
            "vue-tsc",
            "3.3",
            "https://github.com/vuejs/language-tools",
            [
                "Checagem de tipos das páginas Vue.",
                "Type-checks the Vue pages.",
                "Chequeo de tipos de las páginas Vue.",
                "Vérification des types des pages Vue.",
                "Typprüfung der Vue-Seiten.",
            ]
        ),
    ])
}
