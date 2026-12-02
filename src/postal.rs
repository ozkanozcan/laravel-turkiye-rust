//! The structure of a Turkish postal code (posta kodu): five digits, the first two being the province's plate code.

use crate::data::{Province, find_province, province};

/// Whether the text is shaped like a Turkish postal code: exactly five ASCII digits whose first two digits are the
/// plate code of a province (`01` to `81`). Surrounding spaces are not allowed.
///
/// This checks the structure only. It does not tell whether the code is assigned: that needs the PTT data imported
/// by `turkiye:install`.
///
/// ```
/// use laravel_turkiye::is_valid_postal_code;
///
/// assert!(is_valid_postal_code("34010"));
/// assert!(!is_valid_postal_code("3401"));
/// assert!(!is_valid_postal_code("00100"));
/// assert!(!is_valid_postal_code("82000"));
/// ```
#[must_use]
pub fn is_valid_postal_code(code: &str) -> bool {
    postal_code_province(code).is_some()
}

/// The province a postal code belongs to, by its first two digits. `None` when the code is not shaped like a postal
/// code (see [`is_valid_postal_code`]).
#[must_use]
pub fn postal_code_province(code: &str) -> Option<&'static Province> {
    let bytes = code.as_bytes();

    if bytes.len() != 5 || !bytes.iter().all(u8::is_ascii_digit) {
        return None;
    }

    let plate = (bytes[0] - b'0') * 10 + (bytes[1] - b'0');

    province(plate)
}

/// Whether the postal code's first two digits are the plate code of this province. The province may be given by name
/// or by plate code (`"Ankara"`, `"06"`, `"6"`). `false` when the code is malformed or the province is unknown.
///
/// ```
/// use laravel_turkiye::postal_code_matches_province;
///
/// assert!(postal_code_matches_province("06420", "Ankara"));
/// assert!(postal_code_matches_province("06420", "6"));
/// assert!(!postal_code_matches_province("34420", "Ankara"));
/// ```
#[must_use]
pub fn postal_code_matches_province(code: &str, province: &str) -> bool {
    match (postal_code_province(code), find_province(province)) {
        (Some(from_code), Some(given)) => from_code.id == given.id,
        _ => false,
    }
}

/// Whether the province (name or plate code) has a district of this name. Case and accents are ignored. The pair
/// `("Ankara", "Çankaya")` is consistent, `("İzmir", "Çankaya")` is not.
///
/// ```
/// use laravel_turkiye::district_in_province;
///
/// assert!(district_in_province("ankara", "CANKAYA"));
/// assert!(!district_in_province("İzmir", "Çankaya"));
/// ```
#[must_use]
pub fn district_in_province(province: &str, district: &str) -> bool {
    find_province(province).is_some_and(|province| province.has_district(district))
}
