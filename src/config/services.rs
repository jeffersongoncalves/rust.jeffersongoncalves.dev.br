use laravel::config::Section;

/// The main jeffersongoncalves.dev.br site, whose export API feeds the catalogue.
#[derive(Debug, Clone, Section)]
pub struct MainSite {
    #[env("MAIN_SITE_URL", default = "https://jeffersongoncalves.dev.br")]
    pub url: String,

    #[env("EXPORT_API_TOKEN", default = "")]
    pub token: String,
}
