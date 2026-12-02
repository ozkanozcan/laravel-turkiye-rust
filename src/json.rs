//! JSON for dependent dropdowns (il -> ilçe -> mahalle). The shapes are small and stable: every item has an `id`
//! and a `name`.

use serde_json::{Value, json};

use crate::data::{districts_of, province, provinces};

/// All provinces as `[{"id": 1, "name": "Adana", "slug": "adana"}, ...]`.
#[must_use]
pub fn provinces_json() -> Value {
    Value::Array(
        provinces()
            .iter()
            .map(|province| json!({ "id": province.id, "name": province.name, "slug": province.slug }))
            .collect(),
    )
}

/// The districts of one province as `[{"id": 34001, "name": "Adalar", "slug": "adalar"}, ...]`. An unknown plate code
/// gives an empty array.
#[must_use]
pub fn districts_json(plate_code: u8) -> Value {
    Value::Array(
        districts_of(plate_code)
            .iter()
            .map(|district| json!({ "id": district.id, "name": district.name, "slug": district.slug }))
            .collect(),
    )
}

/// One province with its districts: `{"id": 34, "name": "İstanbul", ..., "districts": [...]}`. `None` for an unknown
/// plate code.
#[must_use]
pub fn province_with_districts_json(plate_code: u8) -> Option<Value> {
    let province = province(plate_code)?;

    Some(json!({
        "id": province.id,
        "name": province.name,
        "slug": province.slug,
        "region": province.region,
        "area_codes": province.area_codes,
        "districts": districts_json(plate_code),
    }))
}
