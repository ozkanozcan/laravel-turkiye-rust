//! Reading a PTT list from a hand-made spreadsheet and mapping it onto the embedded data.

mod common;

use laravel_turkiye::ptt;
use laravel_turkiye::{Error, find_district};

fn neighbourhood(plan: &ptt::ImportPlan, name: &str) -> ptt::Neighbourhood {
    plan.neighbourhoods
        .iter()
        .find(|row| row.name == name)
        .cloned()
        .unwrap_or_else(|| panic!("no neighbourhood {name}"))
}

#[test]
fn the_header_row_is_found_and_rows_are_read_as_written() {
    let rows = ptt::read_workbook(&common::xlsx(true)).expect("the fixture should parse");

    assert_eq!(rows.len(), common::ROWS.len());
    assert_eq!(rows[0].province, "İSTANBUL");
    assert_eq!(rows[0].district, "ŞİŞLİ");
    assert_eq!(rows[0].neighbourhood, "TESTTEPE MAH.");
    assert_eq!(rows[0].postal_code, "34990");
    // A number cell is read as text without a decimal point.
    assert_eq!(rows[3].postal_code, "6990");
}

#[test]
fn a_file_without_a_header_is_read_in_the_documented_column_order() {
    let rows = ptt::read_workbook(&common::xlsx(false)).expect("the headerless fixture should parse");

    // The rows without a postal code cannot be recognised in a headerless file and are left out.
    assert_eq!(rows.len(), common::ROWS.len() - 1);
    assert_eq!(rows[0].province, "İSTANBUL");
}

#[test]
fn a_zip_archive_holding_the_spreadsheet_is_unpacked() {
    let zipped = common::zipped(&common::xlsx(true), "pk_20241031.xlsx");
    let plan = ptt::parse(&zipped).expect("the zipped fixture should parse");

    assert_eq!(plan.neighbourhoods.len(), common::USABLE);
}

#[test]
fn rows_are_normalized_and_mapped_onto_the_embedded_ids() {
    let plan = ptt::parse(&common::xlsx(true)).expect("the fixture should parse");

    assert_eq!(plan.total_rows, common::ROWS.len());
    assert_eq!(plan.neighbourhoods.len(), common::USABLE);

    let sisli = find_district(34, "Şişli").expect("Şişli");
    let first = neighbourhood(&plan, "Testtepe Mah.");

    assert_eq!(first.province_id, 34);
    assert_eq!(first.district_id, sisli.id);
    assert_eq!(first.locality, "");
    assert_eq!(first.postal_code, "34990");

    // Turkish title case: İ, ı and Ö survive, the suffix is cased too.
    assert_eq!(neighbourhood(&plan, "Işıklar Mah.").locality, "Deneme");
    assert_eq!(neighbourhood(&plan, "Işıklı Mah.").province_id, 76);

    // A number cell that lost its leading zero is padded back.
    assert_eq!(neighbourhood(&plan, "Işıklar Mah.").postal_code, "06990");

    // The province's name stands for the central district; an old province name is accepted.
    let amasya = find_district(5, "Merkez").expect("Merkez");

    assert_eq!(neighbourhood(&plan, "Örnek Mah.").district_id, amasya.id);
    assert_eq!(neighbourhood(&plan, "Sınama Mah.").province_id, 3);

    // A row without a neighbourhood is stored under its locality.
    assert_eq!(neighbourhood(&plan, "Kurgu").postal_code, "35990");
}

#[test]
fn unmatched_names_invalid_rows_and_duplicates_are_reported_not_guessed() {
    let plan = ptt::parse(&common::xlsx(true)).expect("the fixture should parse");

    assert_eq!(plan.unmatched.len(), 2);
    assert_eq!(plan.unmatched_rows(), 2);
    assert!(
        plan.unmatched
            .iter()
            .any(|name| name.province == "ATLANTIS" && name.district.is_empty())
    );
    assert!(
        plan.unmatched
            .iter()
            .any(|name| name.province == "ANKARA" && name.district == "BİLİNMEYEN")
    );

    // The İzmir/Bornova rows: a code of another province and a missing code.
    assert_eq!(plan.invalid_rows, 2);

    // The repeated Örnekköy row: the later postal code wins.
    assert_eq!(plan.duplicate_rows, 1);
    assert_eq!(neighbourhood(&plan, "Örnekköy Mah.").postal_code, "34992");
    assert_eq!(
        plan.neighbourhoods
            .iter()
            .filter(|row| row.name == "Örnekköy Mah.")
            .count(),
        1
    );

    // Nothing is stored for the skipped rows.
    assert!(plan.neighbourhoods.iter().all(|row| row.postal_code != "99990"));
    assert!(
        plan.neighbourhoods
            .iter()
            .all(|row| row.name != "Yanlış Mah." && row.name != "Boş Mah.")
    );
}

#[test]
fn postal_code_cells_are_normalized() {
    assert_eq!(ptt::normalize_postal_code("34710").as_deref(), Some("34710"));
    assert_eq!(ptt::normalize_postal_code(" 6990 ").as_deref(), Some("06990"));
    assert_eq!(ptt::normalize_postal_code("6990.0").as_deref(), Some("06990"));
    assert_eq!(ptt::normalize_postal_code(""), None);
    assert_eq!(ptt::normalize_postal_code("347100"), None);
    assert_eq!(ptt::normalize_postal_code("34-71"), None);
    assert_eq!(ptt::normalize_postal_code("abc"), None);
}

#[test]
fn the_source_date_is_read_from_the_file_name() {
    assert_eq!(
        ptt::source_date_from_name("pk_20241031.xlsx").as_deref(),
        Some("2024-10-31")
    );
    assert_eq!(
        ptt::source_date_from_name("https://example.com/files/PK_20250105.zip").as_deref(),
        Some("2025-01-05")
    );
    assert_eq!(ptt::source_date_from_name("pk_list.zip"), None);
    assert_eq!(ptt::source_date_from_name("pk_20241331.xlsx"), None);
    assert_eq!(ptt::source_date_from_name("pk_1234567890.xlsx"), None);
    assert_eq!(ptt::source_date_from_name(""), None);
}

#[test]
fn files_that_are_not_a_postal_code_list_are_refused() {
    assert!(matches!(ptt::read_workbook(b"just some text"), Err(Error::Workbook(_))));
    assert!(matches!(ptt::read_workbook(b""), Err(Error::Workbook(_))));

    // A spreadsheet with other columns.
    let mut workbook = rust_xlsxwriter::Workbook::new();
    let sheet = workbook.add_worksheet();

    sheet.write_string(0, 0, "name").expect("cell");
    sheet.write_string(0, 1, "age").expect("cell");
    sheet.write_string(1, 0, "Ada").expect("cell");
    sheet.write_string(1, 1, "36").expect("cell");

    let bytes = workbook.save_to_buffer().expect("saves");

    assert!(matches!(ptt::read_workbook(&bytes), Err(Error::MissingColumns)));

    // A zip archive without a spreadsheet.
    let archive = common::zipped(b"hello", "notes.txt");

    assert!(matches!(ptt::read_workbook(&archive), Err(Error::NoSpreadsheet)));
}
