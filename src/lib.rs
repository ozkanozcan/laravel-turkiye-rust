//! Turkish administrative address data for [Laravel Rust](https://laravel.com/rust): provinces (il), districts
//! (ilçe), neighbourhoods (mahalle) and postal codes (posta kodu).
//!
//! The crate has two layers:
//!
//! - The **core** (compiles with `--no-default-features`) embeds the 81 provinces with plate code, region and phone
//!   area codes and the 973 districts. It has lookups that ignore Turkish case and accents, Turkish text helpers
//!   ([`text`]), the postal code rule ([`is_valid_postal_code`]), JSON for dependent dropdowns ([`json`]) and a reader
//!   for the PTT postal code list ([`ptt`]).
//! - The **`laravel` feature** adds the config section and the service provider; the **`database` feature** adds the
//!   tables, models, the `turkiye:seed` and `turkiye:install` commands, query helpers and validation rules in
//!   [`integration`].
//!
//! Neighbourhoods and postal codes are **not** part of the crate. `turkiye:install` downloads PTT's official list on
//! your own server.
//!
//! ```
//! use laravel_turkiye::{districts_of, find_province, is_valid_postal_code};
//!
//! let istanbul = find_province("ISTANBUL").unwrap_or_else(|| unreachable!());
//! assert_eq!(istanbul.id, 34);
//! assert_eq!(istanbul.districts().len(), 39);
//! assert_eq!(districts_of(6).len(), 25);
//! assert!(is_valid_postal_code("34710"));
//! ```

mod data;
mod error;
pub mod json;
mod postal;
pub mod ptt;
mod region;
pub mod text;

#[cfg(feature = "laravel")]
pub mod integration;

pub use data::{
    District, Province, district, districts, districts_of, find_district, find_districts, find_province, province,
    provinces, provinces_in,
};
pub use error::{Error, Result};
pub use postal::{district_in_province, is_valid_postal_code, postal_code_matches_province, postal_code_province};
pub use region::Region;

#[cfg(feature = "database")]
pub use integration::{
    DistrictOfProvince, DistrictRecord, Neighbourhood, ProvinceRecord, PttImport, TurkishPostalCode,
    districts_of_province, find_by_postal_code, last_import, neighbourhoods_json, neighbourhoods_of, provinces_of_db,
};
#[cfg(feature = "laravel")]
pub use integration::{TurkiyeConfig, TurkiyeServiceProvider};
