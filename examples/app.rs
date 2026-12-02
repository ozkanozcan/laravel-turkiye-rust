//! Seed the provinces and districts, import a small postal code list and query it, on an in-memory SQLite database.
//!
//! ```shell
//! cargo run --example app
//! ```
//!
//! In a real application you register `TurkiyeServiceProvider` in `src/app.rs`, run `laravel migrate` and
//! `laravel turkiye:seed`, and import PTT's list with `laravel turkiye:install`. Here the list is a made-up
//! spreadsheet built in memory (not PTT data) and the import functions are called directly.

use laravel::Application;
use laravel::config::database::ConnectionConfig;
use laravel::testing::prelude::*;
use laravel_turkiye::integration::{import_plan, seed_provinces_and_districts};
use laravel_turkiye::{
    TurkiyeServiceProvider, districts_of_province, find_by_postal_code, find_district, neighbourhoods_of, ptt,
};
use rust_xlsxwriter::Workbook;

fn made_up_list() -> Result<Vec<u8>, rust_xlsxwriter::XlsxError> {
    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet();
    let rows = [
        ["il", "ilçe", "semt_bucak_belde", "Mahalle", "PK"],
        ["ANKARA", "ÇANKAYA", "", "ÖRNEK MAH.", "06990"],
        ["ANKARA", "ÇANKAYA", "", "DENEME MAH.", "06991"],
        ["İSTANBUL", "KADIKÖY", "", "TEST MAH.", "34990"],
    ];

    for (row, cells) in rows.iter().enumerate() {
        for (column, cell) in cells.iter().enumerate() {
            sheet.write_string(row as u32, column as u16, *cell)?;
        }
    }

    workbook.save_to_buffer()
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> laravel::Result<()> {
    let app = Application::configure()
        .with_providers(|providers| {
            providers.add(TurkiyeServiceProvider);
        })
        .with_config(|config, _| {
            let mut connection = ConnectionConfig::new("sqlite::memory:");
            connection.max_connections = 1;
            config.database.default = "app".into();
            config.database.add_connection("app", connection);
        })
        .create();

    // `laravel migrate` in a real application.
    app.command("migrate --force").await.assert_successful();

    let bytes = made_up_list().map_err(|error| laravel::Error::msg(error.to_string()))?;
    let plan = ptt::parse(&bytes).map_err(|error| laravel::Error::msg(error.to_string()))?;

    app.scope(async || {
        let seeded = seed_provinces_and_districts().await?;

        println!(
            "seeded {} provinces and {} districts",
            seeded.provinces, seeded.districts
        );
        println!(
            "Ankara has {} districts in the database",
            districts_of_province(6).await?.len()
        );

        let summary = import_plan(&plan, Some("example.xlsx"), Some("2026-12-02"), false).await?;

        println!("imported {} neighbourhoods", summary.imported);

        if let Some(cankaya) = find_district(6, "Çankaya") {
            for row in neighbourhoods_of(cankaya.id).await? {
                println!("  {} {}", row.postal_code, row.name);
            }
        }

        for row in find_by_postal_code("34990").await? {
            println!("34990 is {} in district {}", row.name, row.district_id);
        }

        Ok(())
    })
    .await
}
