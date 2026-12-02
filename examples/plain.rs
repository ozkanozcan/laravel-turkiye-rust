//! The framework-independent core: provinces, districts, Turkish text helpers and the postal code rule.
//!
//! ```shell
//! cargo run --example plain --no-default-features
//! ```

use laravel_turkiye::text::{ascii_slug, title_case_tr, upper_tr};
use laravel_turkiye::{
    Region, district_in_province, districts, find_district, find_province, is_valid_postal_code, json,
    postal_code_matches_province, provinces, provinces_in,
};

fn main() {
    println!("{} provinces, {} districts", provinces().len(), districts().len());

    // Lookups ignore Turkish case and accents.
    for query in ["istanbul", "İSTANBUL", "Istanbul", "34"] {
        if let Some(province) = find_province(query) {
            println!(
                "{query:>9} -> {:02} {} ({}), {} districts, area codes {:?}",
                province.id,
                province.name,
                province.region,
                province.districts().len(),
                province.area_codes
            );
        }
    }

    if let Some(district) = find_district(6, "CANKAYA") {
        println!("{} is a district of {}", district.name, district.province().name);
    }

    println!(
        "Marmara: {:?}",
        provinces_in(Region::Marmara)
            .map(|p| p.name.as_str())
            .collect::<Vec<_>>()
    );

    // Text helpers with the Turkish i rules.
    println!(
        "{} / {} / {}",
        upper_tr("diyarbakır"),
        title_case_tr("ÇANKAYA MAHALLESİ"),
        ascii_slug("Şanlıurfa")
    );

    // The postal code rule.
    println!("34710 valid: {}", is_valid_postal_code("34710"));
    println!("00100 valid: {}", is_valid_postal_code("00100"));
    println!("06420 in Ankara: {}", postal_code_matches_province("06420", "Ankara"));
    println!("Çankaya in İzmir: {}", district_in_province("İzmir", "Çankaya"));

    // JSON for a dependent dropdown: provinces first, then the districts of the chosen one.
    println!(
        "{}",
        json::districts_json(34)
            .to_string()
            .chars()
            .take(100)
            .collect::<String>()
    );
}
