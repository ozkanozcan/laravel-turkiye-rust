# laravel-turkiye

> Part of **OzSuite**, open-source packages for Laravel Rust by Özkan Özcan. A community package, not an official Laravel package. See [all OzSuite packages](https://github.com/ozkanozcan/laravel-rust-packages).

Turkish administrative address data for [Laravel Rust](https://laravel.com/rust): provinces (il), districts (ilçe),
neighbourhoods (mahalle) and postal codes (posta kodu). It is the Rust counterpart of PHP packages such as
[`cuneytyuksel/turkey-cities`](https://packagist.org/packages/cuneytyuksel/turkey-cities) and
[`hakanispirli/laravel-turkey-geo-database`](https://packagist.org/packages/hakanispirli/laravel-turkey-geo-database).

> **Beta.** Laravel Rust is pre-1.0 and its API still changes. This crate follows it closely and may need updates
> between framework releases.

- The 81 provinces (plate code, name, slug, region, area codes) and 973 districts are **built into the crate**.
- Lookups ignore Turkish case and accents: `"istanbul"`, `"İSTANBUL"` and `"Istanbul"` all find İstanbul.
- Turkish text helpers (`İ`/`ı` rules, title case, ASCII slugs, alphabetical order).
- Postal code rule (five digits, first two digits = plate code) and province/district consistency checks, also as
  validation rules.
- `turkiye:install` imports neighbourhoods and postal codes from PTT's official list into your database. That data is
  **not** part of the crate (see [Data and licenses](#data-and-licenses)).
- JSON helpers for dependent dropdowns (il -> ilçe -> mahalle).

## Installation

```shell
cargo add laravel-turkiye
```

Register the provider in `src/app.rs`:

```rust
Application::configure().with_providers(|providers| {
    providers.add(laravel_turkiye::TurkiyeServiceProvider);
})
```

```shell
laravel migrate
laravel turkiye:seed      # embedded provinces and districts into the database
laravel turkiye:install   # optional: neighbourhoods and postal codes from PTT
```

The `database` feature needs a database backend: the default `sqlite` feature, or `postgres` / `mysql`. A PostgreSQL
application builds without SQLite:

```toml
laravel-turkiye = { version = "0.1", default-features = false, features = ["laravel", "postgres"] }
```

`laravel-rust` 0.1.4 does not compile its `database` feature without a backend, so one of the three must be on (or
enable a backend on `laravel-rust` yourself).

## Configuration

| Variable | Default | Meaning |
| --- | --- | --- |
| `TURKIYE_PTT_URL` | `https://www.ptt.gov.tr/posta-kodu` | Where `turkiye:install` downloads from: the file itself, or a page that links to a `.zip` / `.xlsx` file on the same host. |
| `TURKIYE_PTT_TIMEOUT` | `300` | Seconds to wait for the download. |
| `TURKIYE_PTT_MAX_BYTES` | `209715200` | Largest accepted download (200 MiB). |

## Usage without a database

```rust
use laravel_turkiye::{find_district, find_province, is_valid_postal_code, provinces_in, Region};
use laravel_turkiye::text::{title_case_tr, upper_tr};

let istanbul = find_province("ISTANBUL").unwrap();
assert_eq!(istanbul.id, 34);                    // plate code
assert_eq!(istanbul.districts().len(), 39);
assert_eq!(istanbul.area_codes, [212, 216]);

assert_eq!(find_district(6, "CANKAYA").unwrap().name, "Çankaya");
assert_eq!(provinces_in(Region::Marmara).count(), 11);

assert_eq!(upper_tr("diyarbakır"), "DİYARBAKIR");
assert_eq!(title_case_tr("ÇANKAYA MAHALLESİ"), "Çankaya Mahallesi");
assert!(is_valid_postal_code("34710"));
assert!(!is_valid_postal_code("00100"));
```

`District::id` is the plate code times 1000 plus the position in the province's alphabetical list (`34001` is
Adalar). `laravel_turkiye::json::{provinces_json, districts_json}` return arrays for dropdowns.

## Usage with the database

```rust
use laravel_turkiye::{find_by_postal_code, find_district, neighbourhoods_json, neighbourhoods_of};

let cankaya = find_district(6, "Çankaya").unwrap();
let rows = neighbourhoods_of(cankaya.id).await?;      // after turkiye:install
let by_code = find_by_postal_code("06420").await?;
let dropdown = neighbourhoods_json(cankaya.id).await?; // [{"id", "name", "locality", "postal_code"}]
```

Validation rules, usable in any `#[laravel::input]`:

```rust
#[laravel::input]
#[validate(anyone)]
pub struct Address {
    #[validate(required)]
    pub province: String,
    #[validate(required, DistrictOfProvince::new("province"))]
    pub district: String,
    #[validate(required, TurkishPostalCode::in_province("province"))]
    pub postal_code: String,
}
```

`province` may be a name or a plate code (`"Ankara"`, `"06"`, `6`).

## turkiye:install

```shell
laravel turkiye:install                          # download from TURKIYE_PTT_URL
laravel turkiye:install --file=pk_20241031.xlsx  # a file you downloaded (.xlsx, or a .zip holding one)
laravel turkiye:install --dry-run                # parse and report only
laravel turkiye:install --fresh                  # delete all neighbourhoods first
laravel turkiye:install --source-date=2024-10-31
```

The file needs the columns **il, ilçe, semt/bucak/belde, mahalle, posta kodu** (found by header name; without a header
that order is assumed). Names are uppercase in the source; they are stored in Turkish title case (`ÇANKAYA MAHALLESİ`
becomes `Çankaya Mahallesi`) and mapped onto the embedded provinces and districts. Rows are never guessed: a province
or district that cannot be matched is skipped and listed in the report with its row count, as are rows whose postal
code is malformed or does not start with the province's plate code. Repeated rows are stored once. The run, with its
source and source date (from the file name `pk_YYYYMMDD`, the option, or none), is recorded in `ptt_imports`
(`last_import()`). Running it again updates postal codes in place.

> **Unverified live download.** When this crate was written, PTT's posta kodu page offered only an interactive lookup
> and no downloadable file, and a guessed file URL answered 404. The download code (follow a link to a `.zip` or
> `.xlsx` on the page, size cap, per-chunk timeout) is tested against a mock server only. If the live download fails,
> download the list from PTT yourself and use `--file`. The column layout is the documented one of PTT's `pk_list`
> file and is also tested only against a made-up fixture.

## Feature flags

- `laravel` (default): config section and service provider.
- `database` (default): tables, models, commands, queries, validation rules (enables `laravel-rust/database`, no backend).
- `sqlite` (default), `postgres`, `mysql`: `database` on that backend of `laravel-rust`. `database-postgres` and
  `database-mysql` still work as aliases.
- `--no-default-features`: the framework-independent core.

## Testing

`cargo test` needs no network. The PTT import is tested with a spreadsheet built in the tests from made-up rows (not PTT
data), served by `wiremock` and read with `--file`. Database tests use in-memory SQLite.

## Data and licenses

- The embedded provinces and districts were compiled by the author from public sources and checked against Wikidata
  (CC0). How is documented in [`data/SOURCES.md`](data/SOURCES.md). No third-party dataset was copied.
- Neighbourhood and postal code data is downloaded by the user from PTT (ptt.gov.tr) at install time and is **not
  distributed with this crate**. Check PTT's terms for your use.
- This crate is not affiliated with PTT.

The code is licensed under the MIT license.

## Türkçe özet

`laravel-turkiye`, Laravel Rust için il, ilçe, mahalle ve posta kodu verisi sağlar. 81 il (plaka kodu, bölge, alan
kodu) ve 973 ilçe pakete gömülüdür; "istanbul", "İSTANBUL" ve "Istanbul" aynı ili bulur. Mahalle ve posta kodları pakete
dahil değildir: `laravel turkiye:install` komutu PTT'nin resmi posta kodu listesini sizin sunucunuzda indirip veritabanına
aktarır (`--file=yol` ile elle indirdiğiniz dosya da okunur). Canlı indirme doğrulanmamıştır. Posta kodu kuralı (5
hane, ilk iki hane plaka kodu) ve il/ilçe tutarlılığı doğrulama kuralı olarak da vardır. PTT ile bir bağlantımız yoktur.

## OzSuite packages

OzSuite is a family of open-source packages for Laravel Rust, maintained by Özkan Özcan. The full, up-to-date list lives at [ozkanozcan/laravel-rust-packages](https://github.com/ozkanozcan/laravel-rust-packages).

## Support and custom work

This package is built and maintained by [Özkan Özcan](https://ozkanozcan.com). See it running in the
[live demo](https://rustdemo.ozkanozcan.com).

Need a fix sooner, a custom feature, a port of another Laravel package, or a project moved to Laravel Rust?
[Hire me](https://ozkanozcan.com/laravel-rust/?utm_source=github&utm_medium=readme&utm_campaign=laravel-turkiye-rust): I reply within one working day.
