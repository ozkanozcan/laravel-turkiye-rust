//! The validation rules, used the way an application uses them: in a `#[laravel::input]` struct.
#![cfg(feature = "database")]

mod common;

use laravel::testing::prelude::*;
use laravel::validation::Valid;
use laravel_turkiye::{DistrictOfProvince, TurkishPostalCode};
use serde_json::json;

#[laravel::input]
#[validate(anyone)]
struct Address {
    #[validate(required)]
    province: String,
    #[validate(required, DistrictOfProvince::new("province"))]
    district: String,
    #[validate(required, TurkishPostalCode::in_province("province"))]
    postal_code: String,
}

#[laravel::input]
#[validate(anyone)]
struct Postal {
    #[validate(required, TurkishPostalCode::new())]
    postal_code: String,
}

#[laravel::input]
#[validate(anyone)]
struct PlateAddress {
    province: u32,
    #[validate(DistrictOfProvince::new("province"), required)]
    district: String,
}

async fn store_address(Valid(_address): Valid<Address>) -> &'static str {
    "ok"
}

async fn store_postal(Valid(_postal): Valid<Postal>) -> &'static str {
    "ok"
}

async fn store_plate(Valid(_address): Valid<PlateAddress>) -> &'static str {
    "ok"
}

fn app() -> laravel::Application {
    common::app::configure()
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.post("/address", store_address);
                route.post("/postal", store_postal);
                route.post("/plate", store_plate);
            });
        })
        .create()
}

#[tokio::test]
async fn a_consistent_address_passes() {
    let app = app();

    app.post("/address")
        .json(json!({ "province": "ANKARA", "district": "cankaya", "postal_code": "06420" }))
        .await
        .assert_ok();
    app.post("/address")
        .json(json!({ "province": "06", "district": "Çankaya", "postal_code": "06420" }))
        .await
        .assert_ok();
}

#[tokio::test]
async fn a_district_of_another_province_is_rejected() {
    let app = app();

    app.post("/address")
        .json(json!({ "province": "İzmir", "district": "Çankaya", "postal_code": "35100" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["district"])
        .assert_valid(&["postal_code", "province"])
        .assert_invalid_messages(&[("district", "not a district of the selected province")]);
}

#[tokio::test]
async fn a_postal_code_of_another_province_is_rejected() {
    let app = app();

    app.post("/address")
        .json(json!({ "province": "Ankara", "district": "Çankaya", "postal_code": "34420" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["postal_code"])
        .assert_invalid_messages(&[("postal_code", "does not belong to the selected province")]);
}

#[tokio::test]
async fn a_malformed_postal_code_is_rejected() {
    let app = app();

    for code in ["3401", "340100", "00100", "82000", "abcde", "34 010"] {
        app.post("/postal")
            .json(json!({ "postal_code": code }))
            .await
            .assert_unprocessable()
            .assert_invalid(&["postal_code"]);
    }

    app.post("/postal")
        .json(json!({ "postal_code": "34010" }))
        .await
        .assert_ok();
    app.post("/postal")
        .json(json!({ "postal_code": "01000" }))
        .await
        .assert_ok();
}

#[tokio::test]
async fn an_unknown_province_is_left_to_the_provinces_own_rules() {
    let app = app();

    // The district rule passes when the province is unknown; the postal code rule only checks its structure then.
    app.post("/address")
        .json(json!({ "province": "Atlantis", "district": "Çankaya", "postal_code": "06420" }))
        .await
        .assert_ok();
}

#[tokio::test]
async fn a_plate_code_sent_as_a_number_names_the_province() {
    let app = app();

    app.post("/plate")
        .json(json!({ "province": 6, "district": "Çankaya" }))
        .await
        .assert_ok();
    app.post("/plate")
        .json(json!({ "province": 35, "district": "Çankaya" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["district"]);
}
