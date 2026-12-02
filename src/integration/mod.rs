//! The Laravel Rust integration, behind the `laravel` feature (config and provider) and the `database` feature
//! (tables, commands, queries and validation rules).
//!
//! Everything that touches the framework's API lives in this module so beta changes stay local. The core
//! ([`crate::find_province`], [`crate::text`], [`crate::ptt`]) never depends on it.

mod config;
mod provider;

#[cfg(feature = "database")]
mod commands;
#[cfg(feature = "database")]
mod download;
#[cfg(feature = "database")]
mod install;
#[cfg(feature = "database")]
mod models;
#[cfg(feature = "database")]
mod queries;
#[cfg(feature = "database")]
mod rules;
#[cfg(feature = "database")]
mod seed;

pub use config::{DEFAULT_PTT_URL, TurkiyeConfig};
pub use provider::TurkiyeServiceProvider;

#[cfg(feature = "database")]
pub use commands::{install_addresses, seed_geography};
#[cfg(feature = "database")]
pub use download::{Download, download_list};
#[cfg(feature = "database")]
pub use install::{InstallSummary, import_plan};
#[cfg(feature = "database")]
pub use models::{DistrictRecord, Neighbourhood, ProvinceRecord, PttImport};
#[cfg(feature = "database")]
pub use queries::{
    districts_of_province, find_by_postal_code, last_import, neighbourhoods_json, neighbourhoods_of, provinces_of_db,
};
#[cfg(feature = "database")]
pub use rules::{DistrictOfProvince, TurkishPostalCode};
#[cfg(feature = "database")]
pub use seed::{SeedSummary, seed_provinces_and_districts};
