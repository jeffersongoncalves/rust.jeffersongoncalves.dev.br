# rust.jeffersongoncalves.dev.br

The public side of [jeffersongoncalves.dev.br](https://jeffersongoncalves.dev.br) ported to [Laravel for Rust](https://laravel.com/rust), with Inertia and Vue. Sibling port: [go.jeffersongoncalves.dev.br](https://github.com/jeffersongoncalves/go.jeffersongoncalves.dev.br) (same frontend, Laravel for Go backend).

> Laravel for Rust is in beta, so this site may break on framework updates.

## What it serves

- `/{locale}`: home with featured projects and catalogue stats
- `/{locale}/projects`: the catalogue, with search, category, origin and sort filters and topic chips
- `/{locale}/projects/{slug}`: a project page; the README loads as a deferred prop
- `/{locale}/articles`, `/news`, `/blog`: the editorial sections, newest first, each with `/{section}/{slug}` pages
- `/{locale}/links`: sites, YouTube channels, learning resources and awesome lists, with `/links/{slug}` pages
- `/{locale}/open-source`, `/sponsors`: open source numbers and the ways to sponsor, with the main site's own copy
- `/{locale}/stack`: this port's own stack
- `/{locale}/about`, `/contact`: trajectory, principles and contact channels from the main site
- `/{locale}/privacy`: this port's own policy (session and XSRF cookies only, no analytics or ads)
- `/{locale}/developers/mcp`: setup guide for the MCP server, which runs on the main site only

- `/{locale}/{articles,news,blog}/feed`: RSS 2.0 of the section's newest 50 rows
- `/sitemap.xml` (every page and indexable row, with hreflang alternates), `/llms.txt` and `/robots.txt`

A row requested under another section's URL 301s to its own section. Pre-i18n URLs such as `/about` or `/projects/{slug}` 301 to the preferred locale, query kept.

Every page is `noindex, follow` with its canonical on the main site (same path, `?page=` kept), so search engines index the main site and not this mirror.

Locales: `pt_BR`, `en`, `es`, `fr`, `de`. A bare `/` redirects by `Accept-Language`.

## Data

The site keeps its own SQLite database, a mirror of the main site's catalogue:

- the `sync-projects` tick pulls `GET /api/export/projects?scope=all` (catalogue, editorial and link rows, with each row's rendered `content`) from the main site on boot and then hourly, and replaces the mirror in one transaction.
- READMEs come from `GET /api/export/projects/{slug}/readme`, already sanitized by the main site, and are cached in memory for 24 hours.
- The site copy, stats, about data, MCP guide body and social links come from `GET /api/export/site`: fresh for an hour, then served stale for up to a week while it refreshes in the background.

| Env | Meaning |
| --- | --- |
| `MAIN_SITE_URL` | Main site base URL (default `https://jeffersongoncalves.dev.br`) |
| `EXPORT_API_TOKEN` | Bearer token, the same value as the main site's `EXPORT_API_TOKEN` |
| `APP_KEY` | `./app key:generate --show` |
| `APP_URL` | `https://rust.jeffersongoncalves.dev.br` |

## Development

```shell
pnpm install && pnpm run build
cp .env.example .env && cargo run -- key:generate && cargo run -- migrate
cargo run           # http://127.0.0.1:8000
cargo test
```

On Windows, `refresh_database` breaks on drive-letter paths, so run the tests in Docker:

```shell
MSYS_NO_PATHCONV=1 docker run --rm -v "$PWD:/src" -v cargo-registry:/usr/local/cargo/registry -w /src rust:1 cargo test
```

## Docker

```shell
docker build -t rust-site .
docker run -p 8000:8000 -e APP_KEY=... -e APP_URL=... -e DATABASE_URL=postgres://... -e EXPORT_API_TOKEN=... rust-site
```

The image has no database default: set `DATABASE_URL`. The default command (`serve`) migrates first; pass any other app command (`docker run rust-site route:list`) to run it instead, and set `RUN_MIGRATIONS=false` on extra containers. Logs go to stderr.

## License

MIT
