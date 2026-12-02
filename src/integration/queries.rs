use serde_json::{Value, json};

use crate::integration::models::{DistrictRecord, Neighbourhood, ProvinceRecord, PttImport};

/// The seeded provinces, ordered by plate code.
///
/// # Errors
///
/// Fails when the database fails.
pub async fn provinces_of_db() -> ::laravel::Result<Vec<ProvinceRecord>> {
    ProvinceRecord::query().order_by(ProvinceRecord::id.asc()).get().await
}

/// The seeded districts of a province (by plate code), in Turkish alphabetical order.
///
/// # Errors
///
/// Fails when the database fails.
pub async fn districts_of_province(plate_code: u8) -> ::laravel::Result<Vec<DistrictRecord>> {
    DistrictRecord::query()
        .filter(DistrictRecord::province_id.eq(i64::from(plate_code)))
        .order_by(DistrictRecord::id.asc())
        .get()
        .await
}

/// The neighbourhoods of a district ([`crate::District::id`]) in the imported PTT list, ordered by name. Empty until
/// `turkiye:install` has run.
///
/// # Errors
///
/// Fails when the database fails.
pub async fn neighbourhoods_of(district_id: u32) -> ::laravel::Result<Vec<Neighbourhood>> {
    Neighbourhood::query()
        .filter(Neighbourhood::district_id.eq(i64::from(district_id)))
        .order_by(Neighbourhood::name.asc())
        .order_by(Neighbourhood::id.asc())
        .get()
        .await
}

/// The neighbourhoods that have this postal code in the imported list. One postal code can cover several
/// neighbourhoods, and a neighbourhood can appear under several codes in different districts, so the result is a
/// list. Empty when the code is unknown or malformed.
///
/// # Errors
///
/// Fails when the database fails.
pub async fn find_by_postal_code(code: &str) -> ::laravel::Result<Vec<Neighbourhood>> {
    if !crate::is_valid_postal_code(code) {
        return Ok(Vec::new());
    }

    Neighbourhood::query()
        .filter(Neighbourhood::postal_code.eq(code.to_owned()))
        .order_by(Neighbourhood::district_id.asc())
        .order_by(Neighbourhood::name.asc())
        .get()
        .await
}

/// The neighbourhoods of a district as JSON for a dependent dropdown:
/// `[{"id": 1, "name": "Esentepe Mah.", "locality": "", "postal_code": "34394"}, ...]`.
///
/// # Errors
///
/// Fails when the database fails.
pub async fn neighbourhoods_json(district_id: u32) -> ::laravel::Result<Value> {
    Ok(Value::Array(
        neighbourhoods_of(district_id)
            .await?
            .into_iter()
            .map(|row| {
                json!({
                    "id": row.id,
                    "name": row.name,
                    "locality": row.locality,
                    "postal_code": row.postal_code,
                })
            })
            .collect(),
    ))
}

/// The most recent `turkiye:install` run, which says where the data came from and from which date.
///
/// # Errors
///
/// Fails when the database fails.
pub async fn last_import() -> ::laravel::Result<Option<PttImport>> {
    PttImport::query().order_by(PttImport::id.desc()).first().await
}
