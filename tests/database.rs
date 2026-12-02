//! The tables, `turkiye:seed`, `turkiye:install` (from a file and from a mock server), the query helpers and the
//! validation rules, on an in-memory SQLite database.
#![cfg(feature = "database")]

mod common;

use laravel::Application;
use laravel::db;
use laravel::testing::prelude::*;
use laravel_turkiye::{
    TurkiyeConfig, district, districts_of_province, find_by_postal_code, find_district, last_import,
    neighbourhoods_json, neighbourhoods_of, provinces_of_db,
};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

async fn count(app: &Application, table: &'static str) -> u64 {
    app.scope(async || Ok::<_, laravel::Error>(db::table(table).count().await?))
        .await
        .unwrap()
}

async fn seeded() -> Application {
    let app = common::app::migrated(common::app::configure()).await;

    app.command("turkiye:seed").await.assert_successful();

    app
}

#[tokio::test]
async fn the_config_section_has_defaults_and_reads_the_environment() {
    let app = common::app::configure().create();
    let config = app.config().section::<TurkiyeConfig>();

    assert_eq!(config.ptt_url, "https://www.ptt.gov.tr/posta-kodu");
    assert_eq!(config.ptt_max_bytes, 209_715_200);

    let app = common::app::configure()
        .with_envs([
            ("TURKIYE_PTT_URL", "https://example.test/pk.zip"),
            ("TURKIYE_PTT_TIMEOUT", "5"),
            ("TURKIYE_PTT_MAX_BYTES", "1000"),
        ])
        .create();
    let config = app.config().section::<TurkiyeConfig>();

    assert_eq!(config.ptt_url, "https://example.test/pk.zip");
    assert_eq!(config.ptt_max_bytes, 1000);
}

#[tokio::test]
async fn seed_writes_81_provinces_and_973_districts_and_can_run_again() {
    let app = seeded().await;

    assert_eq!(count(&app, "provinces").await, 81);
    assert_eq!(count(&app, "districts").await, 973);

    app.command("turkiye:seed")
        .await
        .assert_successful()
        .assert_error_output_contains("Seeded 81 provinces and 973 districts.");

    assert_eq!(count(&app, "provinces").await, 81);
    assert_eq!(count(&app, "districts").await, 973);

    app.scope(async || {
        let provinces = provinces_of_db().await?;

        assert_eq!(provinces.len(), 81);
        assert_eq!(provinces[0].name, "Adana");
        assert_eq!(provinces[33].id, 34);
        assert_eq!(provinces[33].name, "İstanbul");
        assert_eq!(provinces[33].region, "Marmara");
        assert_eq!(provinces[33].area_codes, "212,216");

        let istanbul = districts_of_province(34).await?;

        assert_eq!(istanbul.len(), 39);
        assert_eq!(istanbul[0].name, "Adalar");
        assert_eq!(istanbul[0].id, 34001);
        assert_eq!(districts_of_province(6).await?.len(), 25);
        assert!(districts_of_province(99).await?.is_empty());

        Ok::<_, laravel::Error>(())
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn install_from_a_file_imports_matches_and_reports() {
    let app = seeded().await;
    let file = common::TempFile::new("pk_20241031.xlsx", &common::xlsx(true));

    app.command(&format!("turkiye:install --file={}", file.arg()))
        .await
        .assert_successful()
        .assert_output_contains("12 row(s)")
        .assert_output_contains("ATLANTIS")
        .assert_output_contains("ANKARA / BİLİNMEYEN")
        .assert_error_output_contains("Imported 7 neighbourhood(s). Source date: 2024-10-31.");

    assert_eq!(count(&app, "neighbourhoods").await, common::USABLE as u64);

    app.scope(async || {
        let sisli = find_district(34, "Şişli").unwrap();
        let rows = neighbourhoods_of(sisli.id).await?;

        assert_eq!(
            rows.iter()
                .map(|row| (row.name.as_str(), row.postal_code.as_str()))
                .collect::<Vec<_>>(),
            [("Testtepe Mah.", "34990"), ("Örnekköy Mah.", "34992")]
        );

        let by_code = find_by_postal_code("06990").await?;

        assert_eq!(by_code.len(), 1);
        assert_eq!(by_code[0].name, "Işıklar Mah.");
        assert_eq!(by_code[0].locality, "Deneme");
        assert_eq!(by_code[0].province_id, 6);
        assert_eq!(
            district(by_code[0].district_id as u32).map(|d| d.name.as_str()),
            Some("Çankaya")
        );

        assert!(find_by_postal_code("99999").await?.is_empty());
        assert!(find_by_postal_code("abc").await?.is_empty());

        let json = neighbourhoods_json(sisli.id).await?;

        assert_eq!(json.as_array().map(Vec::len), Some(2));
        assert_eq!(json[0]["name"], "Testtepe Mah.");
        assert_eq!(json[0]["postal_code"], "34990");

        let import = last_import().await?.expect("the run is recorded");

        assert_eq!(import.source.as_deref(), Some("pk_20241031.xlsx"));
        assert_eq!(import.source_date.as_deref(), Some("2024-10-31"));
        assert_eq!(import.rows_read, 12);
        assert_eq!(import.imported, 7);
        assert_eq!(import.unmatched_rows, 2);
        assert_eq!(import.invalid_rows, 2);
        assert_eq!(import.duplicate_rows, 1);

        Ok::<_, laravel::Error>(())
    })
    .await
    .unwrap();

    // Running it again updates in place instead of duplicating.
    app.command(&format!("turkiye:install --file={}", file.arg()))
        .await
        .assert_successful();

    assert_eq!(count(&app, "neighbourhoods").await, common::USABLE as u64);
    assert_eq!(count(&app, "ptt_imports").await, 2);
}

#[tokio::test]
async fn install_without_a_prior_seed_seeds_first_and_a_zip_works() {
    let app = common::app::migrated(common::app::configure()).await;
    let zipped = common::zipped(&common::xlsx(true), "pk_20250105.xlsx");
    let file = common::TempFile::new("pk_list.zip", &zipped);

    app.command(&format!(
        "turkiye:install --file={} --source-date=2025-01-05",
        file.arg()
    ))
    .await
    .assert_successful()
    .assert_error_output_contains("Source date: 2025-01-05.");

    assert_eq!(count(&app, "provinces").await, 81);
    assert_eq!(count(&app, "neighbourhoods").await, common::USABLE as u64);
}

#[tokio::test]
async fn dry_run_writes_nothing_and_fresh_replaces_the_rows() {
    let app = seeded().await;
    let file = common::TempFile::new("pk_dry.xlsx", &common::xlsx(true));

    app.command(&format!("turkiye:install --file={} --dry-run", file.arg()))
        .await
        .assert_successful()
        .assert_error_output_contains("[Dry run] Would import 7 neighbourhood(s).");

    assert_eq!(count(&app, "neighbourhoods").await, 0);
    assert_eq!(count(&app, "ptt_imports").await, 0);

    app.scope(async || {
        let konak = find_district(35, "Konak").unwrap();

        db::table("neighbourhoods")
            .insert(db::values! {
                province_id: 35,
                district_id: i64::from(konak.id),
                locality: "",
                name: "Eski Mah.",
                postal_code: "35000",
            })
            .await?;

        Ok::<_, laravel::Error>(())
    })
    .await
    .unwrap();

    app.command(&format!("turkiye:install --file={}", file.arg()))
        .await
        .assert_successful();
    assert_eq!(count(&app, "neighbourhoods").await, common::USABLE as u64 + 1);

    app.command(&format!("turkiye:install --file={} --fresh", file.arg()))
        .await
        .assert_successful();
    assert_eq!(count(&app, "neighbourhoods").await, common::USABLE as u64);
}

#[tokio::test]
async fn install_fails_cleanly_on_bad_input() {
    let app = seeded().await;

    app.command("turkiye:install --file=/definitely/not/here.xlsx")
        .await
        .assert_failed()
        .assert_error_output_contains("Could not read");

    let junk = common::TempFile::new("junk.xlsx", b"this is not a spreadsheet");

    app.command(&format!("turkiye:install --file={}", junk.arg()))
        .await
        .assert_failed()
        .assert_error_output_contains("Could not read the list");

    let file = common::TempFile::new("pk_bad_date.xlsx", &common::xlsx(true));

    app.command(&format!(
        "turkiye:install --file={} --source-date=yesterday",
        file.arg()
    ))
    .await
    .assert_failed()
    .assert_error_output_contains("--source-date");

    assert_eq!(count(&app, "neighbourhoods").await, 0);
}

#[tokio::test]
async fn install_downloads_from_a_mock_server_directly_and_through_a_page() {
    let server = MockServer::start().await;
    let xlsx = common::zipped(&common::xlsx(true), "pk_20241031.xlsx");

    Mock::given(method("GET"))
        .and(path("/files/pk_20241031.zip"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(xlsx, "application/zip"))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/posta-kodu"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(
            r#"<html><body><a href="/other.pdf">pdf</a> <a href="/files/pk_20241031.zip">Posta kodu listesi</a></body></html>"#,
            "text/html; charset=utf-8",
        ))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/empty-page"))
        .respond_with(ResponseTemplate::new(200).set_body_raw("<html><body>nothing</body></html>", "text/html"))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/gone.zip"))
        .respond_with(ResponseTemplate::new(404))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/huge.zip"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(vec![b'x'; 5000], "application/zip"))
        .mount(&server)
        .await;

    // Directly: the URL is the file.
    let app = common::app::migrated(
        common::app::configure().with_env("TURKIYE_PTT_URL", format!("{}/files/pk_20241031.zip", server.uri())),
    )
    .await;

    app.command("turkiye:install")
        .await
        .assert_successful()
        .assert_error_output_contains("Imported 7 neighbourhood(s). Source date: 2024-10-31.");
    assert_eq!(count(&app, "neighbourhoods").await, common::USABLE as u64);

    app.scope(async || {
        let import = last_import().await?.unwrap();

        // The stored source is the URL without any query string.
        assert_eq!(import.source, Some(format!("{}/files/pk_20241031.zip", server.uri())));

        Ok::<_, laravel::Error>(())
    })
    .await
    .unwrap();

    // Through a page that links to the file.
    let app = common::app::migrated(common::app::configure()).await;

    app.command(&format!("turkiye:install --url={}/posta-kodu", server.uri()))
        .await
        .assert_successful()
        .assert_error_output_contains("Imported 7 neighbourhood(s).");
    assert_eq!(count(&app, "neighbourhoods").await, common::USABLE as u64);

    // A page without a link, an error status and a download over the size limit all fail and point to --file.
    app.command(&format!("turkiye:install --url={}/empty-page", server.uri()))
        .await
        .assert_failed()
        .assert_error_output_contains("--file");
    app.command(&format!("turkiye:install --url={}/gone.zip", server.uri()))
        .await
        .assert_failed()
        .assert_error_output_contains("Could not download");

    let limited = common::app::migrated(
        common::app::configure()
            .with_env("TURKIYE_PTT_URL", format!("{}/huge.zip", server.uri()))
            .with_env("TURKIYE_PTT_MAX_BYTES", "1000"),
    )
    .await;

    limited
        .command("turkiye:install")
        .await
        .assert_failed()
        .assert_error_output_contains("TURKIYE_PTT_MAX_BYTES");
}
