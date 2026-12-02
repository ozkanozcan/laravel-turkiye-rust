use ::laravel::validation::{Field, RuleError, ValidationRule};

use crate::{district_in_province, find_province, is_valid_postal_code, postal_code_matches_province};

/// The text of a submitted field: a string, or a number written as a string (a plate code sent as JSON `34`).
fn field_text(value: Option<&::laravel::validation::InputValue>) -> Option<String> {
    let value = value?;

    value
        .as_str()
        .map(str::to_owned)
        .or_else(|| value.as_number().map(ToString::to_string))
}

/// A validation rule for a Turkish postal code: exactly five digits whose first two digits are the plate code of a
/// province (`01` to `81`). It checks the structure only, so it needs no data and no database.
///
/// With [`in_province`](Self::in_province) the code must also belong to the province named by another field of the
/// same input (a name such as `"Ankara"`, or a plate code such as `"06"` or `6`).
///
/// ```ignore
/// use laravel_turkiye::integration::TurkishPostalCode;
///
/// #[laravel::input]
/// #[validate(anyone)]
/// pub struct Address {
///     #[validate(required)]
///     pub province: String,
///     #[validate(required, TurkishPostalCode::in_province("province"))]
///     pub postal_code: String,
/// }
/// ```
#[derive(Debug, Clone, Default)]
pub struct TurkishPostalCode {
    province_field: Option<String>,
}

impl TurkishPostalCode {
    /// The structure rule.
    #[must_use]
    pub const fn new() -> Self {
        Self { province_field: None }
    }

    /// The structure rule, plus: the first two digits must be the plate code of the province in `field`.
    #[must_use]
    pub fn in_province(field: impl Into<String>) -> Self {
        Self {
            province_field: Some(field.into()),
        }
    }
}

impl ValidationRule for TurkishPostalCode {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(code) = field_text(field.value) else {
            return Err(field.reject("The :attribute must be a Turkish postal code of five digits."));
        };

        if !is_valid_postal_code(&code) {
            return Err(field.reject(
                "The :attribute must be a Turkish postal code: five digits starting with the plate code of a province.",
            ));
        }

        if let Some(province_field) = &self.province_field {
            // A missing or unknown province is the province field's own validation error.
            if let Some(province) = field_text(field.get(province_field))
                && find_province(&province).is_some()
                && !postal_code_matches_province(&code, &province)
            {
                return Err(field.reject("The :attribute does not belong to the selected province."));
            }
        }

        Ok(())
    }
}

/// A validation rule for a district name: it must be a district of the province named by another field of the same
/// input (a province name or plate code). Case and accents are ignored, so `"CANKAYA"` is a district of `"ankara"`.
/// When the province field is missing or is not a known province, the rule passes: the province field's own rules
/// report that.
///
/// ```ignore
/// use laravel_turkiye::integration::DistrictOfProvince;
///
/// #[laravel::input]
/// #[validate(anyone)]
/// pub struct Address {
///     #[validate(required)]
///     pub province: String,
///     #[validate(required, DistrictOfProvince::new("province"))]
///     pub district: String,
/// }
/// ```
#[derive(Debug, Clone)]
pub struct DistrictOfProvince {
    province_field: String,
}

impl DistrictOfProvince {
    /// The district must belong to the province in `province_field`.
    #[must_use]
    pub fn new(province_field: impl Into<String>) -> Self {
        Self {
            province_field: province_field.into(),
        }
    }
}

impl ValidationRule for DistrictOfProvince {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(district) = field_text(field.value) else {
            return Err(field.reject("The :attribute must be a district name."));
        };
        let Some(province) = field_text(field.get(&self.province_field)) else {
            return Ok(());
        };

        if find_province(&province).is_none() || district_in_province(&province, &district) {
            return Ok(());
        }

        Err(field.reject("The :attribute is not a district of the selected province."))
    }
}
