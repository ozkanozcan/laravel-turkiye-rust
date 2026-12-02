use std::path::PathBuf;

use ::laravel::console::{Console, command};
use ::laravel::container::Inject;

use crate::integration::config::TurkiyeConfig;
use crate::integration::download::download_list;
use crate::integration::install::import_plan;
use crate::integration::seed::seed_provinces_and_districts;
use crate::ptt::{self, ImportPlan};

/// How many unmatched names `turkiye:install` prints before summarizing the rest.
const UNMATCHED_SHOWN: usize = 25;

/// Write the embedded provinces and districts (il and ilçe) to the database.
#[command("turkiye:seed")]
pub async fn seed_geography(console: &mut Console) -> ::laravel::Result<u8> {
    let summary = seed_provinces_and_districts().await?;

    console.info(format!(
        "Seeded {} provinces and {} districts.",
        summary.provinces, summary.districts
    ));

    Ok(0)
}

/// Import neighbourhoods and postal codes from PTT's official list.
///
/// The list is downloaded from PTT (`TURKIYE_PTT_URL`) or read from a file you downloaded (`--file`). The data is
/// PTT's and is stored only in your database.
#[command("turkiye:install")]
pub async fn install_addresses(
    /// Read this .xlsx (or .zip holding one) instead of downloading. Download it from https://www.ptt.gov.tr/posta-kodu.
    #[arg(long)]
    file: Option<PathBuf>,
    /// Download from this URL instead of TURKIYE_PTT_URL.
    #[arg(long)]
    url: Option<String>,
    /// The date of the list (YYYY-MM-DD). Defaults to the date in the file name, or to the Last-Modified header.
    #[arg(long)]
    source_date: Option<String>,
    /// Delete every neighbourhood before importing, so rows that are no longer in the list disappear.
    #[arg(long)]
    fresh: bool,
    /// Parse and match the list and report, without writing to the database.
    #[arg(long)]
    dry_run: bool,
    console: &mut Console,
    config: Inject<TurkiyeConfig>,
) -> ::laravel::Result<u8> {
    let (bytes, source, mut date) = if let Some(path) = &file {
        let shown = path.display();

        let bytes = match std::fs::read(path) {
            Ok(bytes) => bytes,
            Err(error) => {
                console.error(format!("Could not read {shown}: {error}"));

                return Ok(1);
            }
        };
        let name = path.file_name().and_then(|name| name.to_str()).map(str::to_owned);
        let date = name.as_deref().and_then(ptt::source_date_from_name);

        (bytes, name, date)
    } else {
        let url = url.unwrap_or_else(|| config.ptt_url.clone());

        console.info(format!("Downloading the PTT postal code list from {url} ..."));

        let download = match download_list(&url, config.ptt_timeout, config.ptt_max_bytes).await {
            Ok(download) => download,
            Err(error) => {
                console.error(format!("Could not download the list: {error}"));

                return Ok(1);
            }
        };
        let date = download.file_name.as_deref().and_then(ptt::source_date_from_name);

        (download.bytes, Some(download.url), date)
    };

    if let Some(given) = source_date {
        if !is_iso_date(&given) {
            console.error(format!("--source-date must look like 2024-10-31, got [{given}]."));

            return Ok(1);
        }

        date = Some(given);
    }

    let plan = match ptt::parse(&bytes) {
        Ok(plan) => plan,
        Err(error) => {
            console.error(format!("Could not read the list: {error}"));

            return Ok(1);
        }
    };

    report(console, &plan);

    if plan.neighbourhoods.is_empty() {
        console.error("Nothing to import: no row could be matched.");

        return Ok(1);
    }

    if dry_run {
        console.warn(format!(
            "[Dry run] Would import {} neighbourhood(s).",
            plan.neighbourhoods.len()
        ));

        return Ok(0);
    }

    // The provinces and districts are what the rows point at.
    seed_provinces_and_districts().await?;

    let summary = import_plan(&plan, source.as_deref(), date.as_deref(), fresh).await?;

    console.info(format!(
        "Imported {} neighbourhood(s). Source date: {}.",
        summary.imported,
        summary.source_date.as_deref().unwrap_or("unknown")
    ));

    Ok(0)
}

fn report(console: &mut Console, plan: &ImportPlan) {
    console.line(format!(
        "Read {} row(s): {} usable, {} invalid, {} duplicate, {} with unmatched names.",
        plan.total_rows,
        plan.neighbourhoods.len(),
        plan.invalid_rows,
        plan.duplicate_rows,
        plan.unmatched_rows()
    ));

    if plan.unmatched.is_empty() {
        return;
    }

    console.warn("These names could not be matched to a province or district and were skipped:");

    for name in plan.unmatched.iter().take(UNMATCHED_SHOWN) {
        if name.district.is_empty() {
            console.line(format!("  unknown province [{}] ({} row(s))", name.province, name.rows));
        } else {
            console.line(format!(
                "  {} / {} ({} row(s))",
                name.province, name.district, name.rows
            ));
        }
    }

    if plan.unmatched.len() > UNMATCHED_SHOWN {
        console.line(format!("  ... and {} more.", plan.unmatched.len() - UNMATCHED_SHOWN));
    }
}

/// `YYYY-MM-DD` with a plausible month and day.
fn is_iso_date(text: &str) -> bool {
    let bytes = text.as_bytes();

    bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && text[..4].bytes().all(|b| b.is_ascii_digit())
        && text[5..7].parse::<u8>().is_ok_and(|month| (1..=12).contains(&month))
        && text[8..10].parse::<u8>().is_ok_and(|day| (1..=31).contains(&day))
}
