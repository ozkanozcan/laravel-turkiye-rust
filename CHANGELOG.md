# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project follows
[Semantic Versioning](https://semver.org/) (0.x releases may change the API between minor versions).

## [0.3.2] - 2026-12-25

### Changed

- Accept Laravel Rust 0.5 as well as 0.3 to 0.4 (`laravel-rust = ">=0.3, <0.6"`). No code changes; the package builds
  and its tests pass on 0.5.

## [0.3.1] - 2026-12-18

### Changed

- The `laravel` feature now accepts Laravel Rust 0.4 as well as 0.3 (`laravel-rust = ">=0.3, <0.5"`). No code
  changes; the package builds and its tests pass on 0.4.

## [0.3.0] - 2026-12-09

### Changed

- Requires Laravel Rust 0.3 (`laravel-rust = "0.3"`), which replaced sqlx with its own database drivers. The
  integration uses the renamed `laravel::db` types (`Transaction`, `Connection`, `Row`). Applications on Laravel
  Rust 0.2 or older stay on the previous release of this package.

## [0.2.0] - 2026-12-05

### Changed

- **Breaking:** the `laravel` feature now requires Laravel Rust 0.2 (`laravel-rust = "0.2"`). Laravel Rust
  0.2 changed how embedded migrations are declared, so this release no longer builds against 0.1. Applications
  on Laravel Rust 0.1 stay on the previous release. The framework-independent core is unchanged.

## [0.1.1] - 2026-12-02

### Changed

- The database backend is now chosen by the application: `database` enables only `laravel-rust/database`, and the new features `sqlite` (default), `postgres` and `mysql` enable the backend. `default-features = false, features = ["laravel", "postgres"]` builds without SQLite. `database-postgres` and `database-mysql` stay as aliases. The crate's tests keep using the in-memory SQLite through a dev-dependency.

## [0.1.0] - 2026-12-02

First release.

### Added

- Embedded data: the 81 provinces (plate code, name, slug, region, area codes) and the 973 districts, with lookups by
  plate code or name that ignore Turkish case and accents, region filters and JSON helpers for dependent dropdowns.
- Turkish text helpers: `upper_tr`, `lower_tr`, `title_case_tr`, `ascii_fold`, `ascii_slug`, `search_key`, `cmp_tr`.
- Postal code rule (five digits, first two are the plate code) and province/district consistency checks.
- PTT list reader (`ptt` module): `.xlsx` or `.zip` with the columns il, ilçe, semt/bucak/belde, mahalle, posta kodu,
  Turkish title casing, mapping onto the embedded ids and a report of unmatched names.
- `laravel` feature: `TurkiyeServiceProvider` and `TurkiyeConfig` (`TURKIYE_PTT_URL`, `TURKIYE_PTT_TIMEOUT`,
  `TURKIYE_PTT_MAX_BYTES`).
- `database` feature: migrations for `provinces`, `districts`, `neighbourhoods` and `ptt_imports`, models, the
  `turkiye:seed` and `turkiye:install` commands, query helpers and the `TurkishPostalCode` and `DistrictOfProvince`
  validation rules.
