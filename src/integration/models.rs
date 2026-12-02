use ::laravel::model::model;
use ::laravel::time::Timestamp;

/// A row of the `provinces` table, written by `turkiye:seed`. The id is the plate code.
#[model(table = "provinces")]
pub struct ProvinceRecord {
    /// The plate code, `1` to `81`.
    pub id: i64,
    pub name: String,
    pub slug: String,
    /// The geographical region, for example `"İç Anadolu"`.
    pub region: String,
    /// Telephone area codes, comma separated: `"212,216"`.
    pub area_codes: String,
}

/// A row of the `districts` table, written by `turkiye:seed`. The id is [`crate::District::id`].
#[model(table = "districts")]
pub struct DistrictRecord {
    pub id: i64,
    /// The plate code of the province.
    pub province_id: i64,
    pub name: String,
    pub slug: String,
}

/// A neighbourhood (mahalle) with its postal code, written by `turkiye:install` from the PTT list.
#[model(table = "neighbourhoods")]
pub struct Neighbourhood {
    pub id: i64,
    /// The plate code of the province.
    pub province_id: i64,
    /// The id of the district ([`crate::District::id`]).
    pub district_id: i64,
    /// The semt, bucak or belde. Empty when the PTT row has none.
    pub locality: String,
    /// The mahalle, in Turkish title case.
    pub name: String,
    /// The five-digit postal code.
    pub postal_code: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// One run of `turkiye:install`: where the list came from and what happened to its rows.
#[model(table = "ptt_imports")]
pub struct PttImport {
    pub id: i64,
    /// A file name or a URL without its query string.
    pub source: Option<String>,
    /// The date of the PTT list (`YYYY-MM-DD`), when known.
    pub source_date: Option<String>,
    pub rows_read: i64,
    pub imported: i64,
    pub unmatched_rows: i64,
    pub invalid_rows: i64,
    pub duplicate_rows: i64,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
