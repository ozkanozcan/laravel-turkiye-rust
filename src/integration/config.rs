use ::laravel::config::Section;
use ::laravel::time::ExactDuration;

/// The page PTT publishes its postal code list on. It is the default of `TURKIYE_PTT_URL`.
///
/// When the URL answers with an HTML page, `turkiye:install` looks for a link to a `.zip` or `.xlsx` file on the same
/// host and downloads that. PTT has changed this page more than once, so the live download is unverified: when it
/// fails, download the file yourself and run `turkiye:install --file=path`.
pub const DEFAULT_PTT_URL: &str = "https://www.ptt.gov.tr/posta-kodu";

/// The `turkiye` configuration section, read from the environment.
///
/// Change single fields in `src/app.rs` with `config.section_mut::<TurkiyeConfig>().ptt_url = ..`.
///
/// Tables are always called `provinces`, `districts`, `neighbourhoods` and `ptt_imports`: Laravel Rust migrations are
/// compiled in, so a table prefix cannot be configured.
#[derive(Debug, Clone, Section)]
pub struct TurkiyeConfig {
    /// Where `turkiye:install` downloads the PTT postal code list from. Either the file itself or a page that links
    /// to it. Use `--file` to import a file you downloaded yourself.
    #[env("TURKIYE_PTT_URL", default = "https://www.ptt.gov.tr/posta-kodu")]
    pub ptt_url: String,
    /// How long to wait for the download, in seconds.
    #[env("TURKIYE_PTT_TIMEOUT", seconds, default = 300)]
    pub ptt_timeout: ExactDuration,
    /// The largest download that is accepted, in bytes (default 200 MiB). A bigger response is rejected before it is
    /// held in memory.
    #[env("TURKIYE_PTT_MAX_BYTES", default = 209_715_200)]
    pub ptt_max_bytes: u64,
}
