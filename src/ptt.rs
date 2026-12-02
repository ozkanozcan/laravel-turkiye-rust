//! Reading the official PTT postal code list (posta kodu listesi) and mapping it onto the embedded provinces and
//! districts.
//!
//! This crate does not contain PTT data. The functions here parse a file the application's owner has downloaded
//! from <https://www.ptt.gov.tr/posta-kodu> (or fetched with `turkiye:install`). The file is expected to be a
//! spreadsheet (`.xlsx`, optionally inside a `.zip`) with the columns **il**, **ilçe**, **semt / bucak / belde**,
//! **mahalle** and **posta kodu**. Headers are found by name, so the order of the columns and extra columns do not
//! matter; a file without a header row is read as `il, ilçe, semt/bucak/belde, mahalle, posta kodu`.
//!
//! The source names are uppercase (`"İSTANBUL"`, `"ÇANKAYA"`). [`plan_import`] normalizes them with Turkish title
//! case rules and maps the province and district onto the embedded ids. Names that cannot be mapped are reported in
//! [`ImportPlan::unmatched`] and skipped; nothing is guessed.

use std::collections::BTreeMap;
use std::io::{Cursor, Read};

use calamine::{Data, Reader, open_workbook_auto_from_rs};

use crate::data::{Province, find_province};
use crate::error::{Error, Result};
use crate::text;

/// The largest file (and the largest spreadsheet inside a zip archive) that is read: 200 MiB.
pub const MAX_FILE_BYTES: u64 = 200 * 1024 * 1024;

/// One row of the PTT list as written in the file (trimmed, not normalized).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PttRow {
    /// The province name, for example `"İSTANBUL"`.
    pub province: String,
    /// The district name, for example `"ÇANKAYA"`.
    pub district: String,
    /// The semt, bucak or belde. Often empty.
    pub locality: String,
    /// The mahalle.
    pub neighbourhood: String,
    /// The postal code cell as text.
    pub postal_code: String,
}

/// A neighbourhood ready to be stored: names in Turkish title case and ids of the embedded data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Neighbourhood {
    /// The plate code of the province.
    pub province_id: u8,
    /// The id of the embedded district (see [`crate::District::id`]).
    pub district_id: u32,
    /// The semt, bucak or belde in title case; empty when the row has none.
    pub locality: String,
    /// The mahalle in title case.
    pub name: String,
    /// The five-digit postal code.
    pub postal_code: String,
}

/// A province and district pair of the file that could not be mapped onto the embedded data.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct UnmatchedName {
    /// The province as written in the file.
    pub province: String,
    /// The district as written in the file. Empty when the province itself is unknown.
    pub district: String,
    /// How many rows were skipped because of it.
    pub rows: usize,
}

/// The result of [`plan_import`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImportPlan {
    /// The rows that were mapped, without duplicates, ordered by district and name.
    pub neighbourhoods: Vec<Neighbourhood>,
    /// The names that could not be mapped, with the number of skipped rows.
    pub unmatched: Vec<UnmatchedName>,
    /// Rows skipped because the postal code is malformed, does not start with the province's plate code, or the row
    /// has no neighbourhood.
    pub invalid_rows: usize,
    /// Rows dropped because an identical district, locality and neighbourhood appeared again (the later one wins).
    pub duplicate_rows: usize,
    /// The number of rows read.
    pub total_rows: usize,
}

impl ImportPlan {
    /// How many rows were skipped because their names are unmatched.
    #[must_use]
    pub fn unmatched_rows(&self) -> usize {
        self.unmatched.iter().map(|name| name.rows).sum()
    }
}

/// Read the rows of a PTT postal code list. `bytes` is an `.xlsx` (or `.xls` / `.ods`) file, or a `.zip` archive that
/// holds one.
///
/// # Errors
///
/// Fails when the file is not a readable spreadsheet, is larger than [`MAX_FILE_BYTES`] or has no worksheet with the
/// five columns.
pub fn read_workbook(bytes: &[u8]) -> Result<Vec<PttRow>> {
    let sheet = spreadsheet_bytes(bytes)?;
    let mut workbook = open_workbook_auto_from_rs(Cursor::new(sheet.as_slice()))
        .map_err(|error| Error::Workbook(error.to_string()))?;
    let sheets = workbook.worksheets();

    let mut rows = Vec::new();
    let mut found = false;

    for (_, range) in &sheets {
        let cells: Vec<Vec<String>> = range.rows().map(|row| row.iter().map(cell_text).collect()).collect();

        if let Some((header_row, columns)) = find_header(&cells) {
            found = true;
            rows.extend(cells.iter().skip(header_row + 1).filter_map(|row| columns.row(row)));
        }
    }

    if !found {
        // No header: the documented layout, rows whose last column looks like a postal code.
        let positional = sheets.iter().find_map(|(_, range)| {
            let cells: Vec<Vec<String>> = range.rows().map(|row| row.iter().map(cell_text).collect()).collect();

            (cells.iter().any(|row| row.len() >= 5)).then_some(cells)
        });

        let Some(cells) = positional else {
            return Err(Error::MissingColumns);
        };
        let columns = Columns {
            province: 0,
            district: 1,
            locality: Some(2),
            neighbourhood: 3,
            postal_code: 4,
        };

        rows.extend(
            cells
                .iter()
                .filter(|row| row.get(4).is_some_and(|cell| normalize_postal_code(cell).is_some()))
                .filter_map(|row| columns.row(row)),
        );

        if rows.is_empty() {
            return Err(Error::MissingColumns);
        }
    }

    Ok(rows)
}

/// The spreadsheet bytes of a download: the file itself, or the spreadsheet inside a zip archive.
fn spreadsheet_bytes(bytes: &[u8]) -> Result<Vec<u8>> {
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err(Error::TooLarge { limit: MAX_FILE_BYTES });
    }

    if !bytes.starts_with(b"PK\x03\x04") {
        // Not a zip container: an old `.xls` file, for instance.
        return Ok(bytes.to_vec());
    }

    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|error| Error::Archive(error.to_string()))?;

    // An `.xlsx` or `.ods` file is itself a zip archive, with one of these entries at its root.
    if archive.by_name("[Content_Types].xml").is_ok() || archive.by_name("mimetype").is_ok() {
        return Ok(bytes.to_vec());
    }

    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .map_err(|error| Error::Archive(error.to_string()))?;
        let name = entry.name().map(|name| name.to_lowercase()).unwrap_or_default();

        if entry.is_dir() || !(name.ends_with(".xlsx") || name.ends_with(".xls") || name.ends_with(".ods")) {
            continue;
        }

        let mut contents = Vec::new();

        entry
            .by_ref()
            .take(MAX_FILE_BYTES + 1)
            .read_to_end(&mut contents)
            .map_err(|error| Error::Archive(error.to_string()))?;

        if contents.len() as u64 > MAX_FILE_BYTES {
            return Err(Error::TooLarge { limit: MAX_FILE_BYTES });
        }

        return Ok(contents);
    }

    Err(Error::NoSpreadsheet)
}

fn cell_text(cell: &Data) -> String {
    match cell {
        Data::String(text) => text.trim().to_owned(),
        Data::Int(number) => number.to_string(),
        Data::Float(number) if number.fract() == 0.0 && number.abs() < 1e15 => format!("{number:.0}"),
        Data::Float(number) => number.to_string(),
        Data::DateTimeIso(text) | Data::DurationIso(text) => text.trim().to_owned(),
        _ => String::new(),
    }
}

#[derive(Debug, Clone, Copy)]
struct Columns {
    province: usize,
    district: usize,
    locality: Option<usize>,
    neighbourhood: usize,
    postal_code: usize,
}

impl Columns {
    fn row(&self, cells: &[String]) -> Option<PttRow> {
        let cell = |index: usize| cells.get(index).map(|cell| cell.trim().to_owned()).unwrap_or_default();
        let row = PttRow {
            province: cell(self.province),
            district: cell(self.district),
            locality: self.locality.map(cell).unwrap_or_default(),
            neighbourhood: cell(self.neighbourhood),
            postal_code: cell(self.postal_code),
        };

        // A blank line, or a trailing note with no postal code and no names.
        (!(row.province.is_empty() && row.district.is_empty() && row.postal_code.is_empty())).then_some(row)
    }
}

/// Find the header row among the first rows of a sheet and the position of the five columns.
fn find_header(cells: &[Vec<String>]) -> Option<(usize, Columns)> {
    for (index, row) in cells.iter().enumerate().take(15) {
        let mut province = None;
        let mut district = None;
        let mut locality = None;
        let mut neighbourhood = None;
        let mut postal_code = None;

        for (position, cell) in row.iter().enumerate() {
            let key = text::search_key(cell);

            match key.as_str() {
                "il" | "iladi" | "sehir" => province = province.or(Some(position)),
                "ilce" | "ilceadi" => district = district.or(Some(position)),
                "mahalle" | "mahalleadi" | "mahalleadı" => neighbourhood = neighbourhood.or(Some(position)),
                "pk" | "postakodu" | "postakod" => postal_code = postal_code.or(Some(position)),
                _ if key.starts_with("semt") || key.starts_with("bucak") || key.starts_with("belde") => {
                    locality = locality.or(Some(position));
                }
                _ => {}
            }
        }

        if let (Some(province), Some(district), Some(neighbourhood), Some(postal_code)) =
            (province, district, neighbourhood, postal_code)
        {
            return Some((
                index,
                Columns {
                    province,
                    district,
                    locality,
                    neighbourhood,
                    postal_code,
                },
            ));
        }
    }

    None
}

/// Normalize a postal code cell: digits only, left-padded with zeros to five digits (a spreadsheet may have stored
/// `01100` as the number `1100`). `None` when the cell is empty, holds other characters or more than five digits.
#[must_use]
pub fn normalize_postal_code(cell: &str) -> Option<String> {
    let cell = cell.trim();
    let cell = cell.strip_suffix(".0").unwrap_or(cell);

    if cell.is_empty() || cell.len() > 5 || !cell.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }

    Some(format!("{cell:0>5}"))
}

/// Province names the PTT (or older lists) use that differ from the official name, as search keys.
fn province_alias(key: &str) -> Option<u8> {
    match key {
        "afyon" => Some(3),
        "icel" => Some(33),
        "kmaras" | "maras" => Some(46),
        "sanliurfa" | "urfa" => Some(63),
        _ => None,
    }
}

fn match_province(name: &str) -> Option<&'static Province> {
    find_province(name).or_else(|| province_alias(&text::search_key(name)).and_then(crate::data::province))
}

/// Map a district name of the file onto one of the province. The central district of a province that is not a
/// metropolitan municipality is named `Merkez`; some lists write the province's name instead, which is accepted.
fn match_district(province: &Province, name: &str) -> Option<&'static crate::District> {
    let key = text::search_key(name);

    if let Some(district) = province.district(name) {
        return Some(district);
    }

    let key = key.strip_suffix("ilcesi").unwrap_or(&key);

    if key == text::search_key(&province.name) || key == "merkezilce" {
        return province.district("Merkez");
    }

    if key == "ondokuzmayis" {
        return province.district("19 Mayıs");
    }

    province.district(key)
}

/// Normalize and map rows onto the embedded provinces and districts.
///
/// A row is skipped when its province or district cannot be mapped (listed in [`ImportPlan::unmatched`]), when its
/// postal code is malformed or does not start with the province's plate code, or when it has no neighbourhood and no
/// locality. A row without a neighbourhood but with a locality is stored with the locality as its name. Rows with the
/// same district, locality and neighbourhood are stored once, the last one wins.
#[must_use]
pub fn plan_import(rows: impl IntoIterator<Item = PttRow>) -> ImportPlan {
    let mut plan = ImportPlan::default();
    let mut unmatched: BTreeMap<(String, String), usize> = BTreeMap::new();
    let mut unique: BTreeMap<(u32, String, String), Neighbourhood> = BTreeMap::new();

    for row in rows {
        plan.total_rows += 1;

        let Some(province) = match_province(&row.province) else {
            *unmatched.entry((row.province.clone(), String::new())).or_default() += 1;
            continue;
        };
        let Some(district) = match_district(province, &row.district) else {
            *unmatched
                .entry((row.province.clone(), row.district.clone()))
                .or_default() += 1;
            continue;
        };

        let postal_code = normalize_postal_code(&row.postal_code)
            .filter(|code| crate::postal::postal_code_matches_province(code, &province.name));
        let locality = text::title_case_tr(row.locality.trim());
        let name = match row.neighbourhood.trim() {
            "" => locality.clone(),
            name => text::title_case_tr(name),
        };

        let Some(postal_code) = postal_code.filter(|_| !name.is_empty()) else {
            plan.invalid_rows += 1;
            continue;
        };

        let key = (district.id, text::search_key(&locality), text::search_key(&name));
        let record = Neighbourhood {
            province_id: province.id,
            district_id: district.id,
            locality,
            name,
            postal_code,
        };

        if unique.insert(key, record).is_some() {
            plan.duplicate_rows += 1;
        }
    }

    plan.neighbourhoods = unique.into_values().collect();
    plan.unmatched = unmatched
        .into_iter()
        .map(|((province, district), rows)| UnmatchedName {
            province,
            district,
            rows,
        })
        .collect();

    plan
}

/// Read a downloaded file and plan the import in one step.
///
/// # Errors
///
/// See [`read_workbook`].
pub fn parse(bytes: &[u8]) -> Result<ImportPlan> {
    read_workbook(bytes).map(plan_import)
}

/// The date in a file name such as `pk_20241031.xlsx` (`YYYYMMDD`), as `YYYY-MM-DD`.
#[must_use]
pub fn source_date_from_name(name: &str) -> Option<String> {
    let bytes = name.as_bytes();

    for start in 0..bytes.len().saturating_sub(7) {
        let window = &bytes[start..start + 8];
        let before = start.checked_sub(1).and_then(|index| bytes.get(index));
        let after = bytes.get(start + 8);

        if !window.iter().all(u8::is_ascii_digit)
            || before.is_some_and(u8::is_ascii_digit)
            || after.is_some_and(u8::is_ascii_digit)
        {
            continue;
        }

        let digits = std::str::from_utf8(window).ok()?;
        let (year, month, day): (u32, u32, u32) = (
            digits[0..4].parse().ok()?,
            digits[4..6].parse().ok()?,
            digits[6..8].parse().ok()?,
        );

        if (2000..=2100).contains(&year) && (1..=12).contains(&month) && (1..=31).contains(&day) {
            return Some(format!("{year:04}-{month:02}-{day:02}"));
        }
    }

    None
}
