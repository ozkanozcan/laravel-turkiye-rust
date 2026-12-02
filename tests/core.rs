//! The embedded data and the framework-independent helpers.

use std::collections::HashSet;

use laravel_turkiye::text::{ascii_slug, cmp_tr, lower_tr, search_key, title_case_tr, upper_tr};
use laravel_turkiye::{
    Region, district, district_in_province, districts, districts_of, find_district, find_districts, find_province,
    is_valid_postal_code, json, postal_code_matches_province, postal_code_province, province, provinces, provinces_in,
};

#[test]
fn there_are_81_provinces_with_unique_plate_codes_01_to_81() {
    let all = provinces();

    assert_eq!(all.len(), 81);

    let ids: HashSet<u8> = all.iter().map(|province| province.id).collect();

    assert_eq!(ids.len(), 81);
    assert_eq!(ids, (1..=81).collect::<HashSet<u8>>());
    assert!(
        all.windows(2).all(|pair| pair[0].id < pair[1].id),
        "ordered by plate code"
    );
}

#[test]
fn names_slugs_and_area_codes_are_unique_and_well_formed() {
    let names: HashSet<&str> = provinces().iter().map(|province| province.name.as_str()).collect();
    let slugs: HashSet<&str> = provinces().iter().map(|province| province.slug.as_str()).collect();

    assert_eq!(names.len(), 81);
    assert_eq!(slugs.len(), 81);

    for province in provinces() {
        assert!(!province.area_codes.is_empty(), "{} has no area code", province.name);
        assert!(
            province.area_codes.iter().all(|code| (200..=499).contains(code)),
            "{} has a strange area code {:?}",
            province.name,
            province.area_codes
        );
        assert!(province.slug.chars().all(|c| c.is_ascii_lowercase() || c == '-'));
    }

    assert_eq!(province(34).map(|p| p.area_codes.clone()), Some(vec![212, 216]));
    assert_eq!(province(6).map(|p| p.area_codes.clone()), Some(vec![312]));
}

#[test]
fn well_known_provinces() {
    let expected = [
        (1, "Adana"),
        (6, "Ankara"),
        (7, "Antalya"),
        (16, "Bursa"),
        (34, "İstanbul"),
        (35, "İzmir"),
        (42, "Konya"),
        (46, "Kahramanmaraş"),
        (63, "Şanlıurfa"),
        (76, "Iğdır"),
        (81, "Düzce"),
    ];

    for (plate, name) in expected {
        assert_eq!(province(plate).map(|p| p.name.as_str()), Some(name));
    }

    assert!(province(0).is_none());
    assert!(province(82).is_none());
}

#[test]
fn the_district_total_is_973_and_known_counts_hold() {
    assert_eq!(districts().len(), 973);
    assert_eq!(districts_of(34).len(), 39, "İstanbul");
    assert_eq!(districts_of(6).len(), 25, "Ankara");
    assert_eq!(districts_of(35).len(), 30, "İzmir");
    assert_eq!(districts_of(42).len(), 31, "Konya");
    assert_eq!(districts_of(69).len(), 3, "Bayburt");
    assert_eq!(districts_of(99).len(), 0);

    // Metropolitan municipalities have no "Merkez" district: 30 provinces, 519 districts.
    let metropolitan: usize = provinces()
        .iter()
        .filter(|province| province.district("Merkez").is_none())
        .map(|province| province.districts().len())
        .sum();
    let without_merkez = provinces().iter().filter(|p| p.district("Merkez").is_none()).count();

    assert_eq!(without_merkez, 30);
    assert_eq!(metropolitan, 519);
}

#[test]
fn every_province_has_districts_and_district_data_is_consistent() {
    for province in provinces() {
        assert!(!province.districts().is_empty(), "{} has no districts", province.name);

        let slugs: HashSet<&str> = province.districts().iter().map(|d| d.slug.as_str()).collect();

        assert_eq!(
            slugs.len(),
            province.districts().len(),
            "{} repeats a district",
            province.name
        );
        assert!(
            province
                .districts()
                .windows(2)
                .all(|pair| cmp_tr(&pair[0].name, &pair[1].name).is_le()),
            "{}'s districts are not in Turkish alphabetical order",
            province.name
        );
    }

    let ids: HashSet<u32> = districts().iter().map(|district| district.id).collect();

    assert_eq!(ids.len(), 973);

    for district in districts() {
        assert_eq!(district.province().id, district.province_id);
        assert_eq!(district.id / 1000, u32::from(district.province_id));
        assert_eq!(laravel_turkiye::district(district.id), Some(district));
    }

    assert_eq!(district(34001).map(|d| d.name.as_str()), Some("Adalar"));
    assert!(district(34040).is_none());
    assert!(district(99001).is_none());
}

#[test]
fn provinces_are_found_by_name_ignoring_case_and_accents() {
    for query in ["istanbul", "İSTANBUL", "Istanbul", "ISTANBUL", " İstanbul ", "34"] {
        assert_eq!(find_province(query).map(|p| p.id), Some(34), "query {query:?}");
    }

    assert_eq!(find_province("IĞDIR").map(|p| p.id), Some(76));
    assert_eq!(find_province("igdir").map(|p| p.id), Some(76));
    assert_eq!(find_province("sanliurfa").map(|p| p.id), Some(63));
    assert_eq!(find_province("ŞANLIURFA").map(|p| p.id), Some(63));
    assert_eq!(find_province("afyon karahisar").map(|p| p.id), Some(3));
    assert_eq!(find_province("06").map(|p| p.id), Some(6));
    assert_eq!(find_province("6").map(|p| p.id), Some(6));
    assert_eq!(find_province("81").map(|p| p.id), Some(81));
    assert!(find_province("00").is_none());
    assert!(find_province("82").is_none());
    assert!(find_province("").is_none());
    assert!(find_province("Atlantis").is_none());
}

#[test]
fn districts_are_found_by_name() {
    let cankaya = find_district(6, "CANKAYA");

    assert_eq!(cankaya.map(|d| d.name.as_str()), Some("Çankaya"));
    assert_eq!(find_district(6, "çankaya").map(|d| d.id), cankaya.map(|d| d.id));
    assert!(find_district(35, "Çankaya").is_none());
    assert_eq!(find_district(34, "sisli").map(|d| d.name.as_str()), Some("Şişli"));
    assert_eq!(find_district(55, "19 mayis").map(|d| d.name.as_str()), Some("19 Mayıs"));

    let istanbul = find_province("istanbul").expect("istanbul");

    assert!(istanbul.has_district("KADIKOY"));
    assert_eq!(
        istanbul.district("Kadıköy").map(|d| d.id),
        find_district(34, "kadikoy").map(|d| d.id)
    );

    let golbasi = find_districts("gölbaşı");

    assert_eq!(golbasi.iter().map(|d| d.province_id).collect::<Vec<_>>(), [2, 6]);
    assert!(find_districts("Merkez").len() > 40);
}

#[test]
fn regions_have_the_expected_provinces() {
    let sizes: Vec<usize> = Region::ALL.iter().map(|region| provinces_in(*region).count()).collect();

    assert_eq!(sizes, [11, 8, 8, 13, 18, 14, 9]);
    assert_eq!(sizes.iter().sum::<usize>(), 81);

    assert_eq!(province(34).map(|p| p.region), Some(Region::Marmara));
    assert_eq!(province(6).map(|p| p.region), Some(Region::CentralAnatolia));
    assert_eq!(province(63).map(|p| p.region), Some(Region::SoutheasternAnatolia));
    assert_eq!(Region::find("ic anadolu"), Some(Region::CentralAnatolia));
    assert_eq!(Region::find("İÇ-ANADOLU"), Some(Region::CentralAnatolia));
    assert_eq!(Region::find("güneydoğu anadolu"), Some(Region::SoutheasternAnatolia));
    assert_eq!(Region::find("Atlantis"), None);
    assert_eq!(Region::CentralAnatolia.slug(), "ic-anadolu");
    assert_eq!(Region::BlackSea.to_string(), "Karadeniz");
}

#[test]
fn turkish_casing_edge_cases() {
    assert_eq!(upper_tr("istanbul"), "İSTANBUL");
    assert_eq!(upper_tr("ılık"), "ILIK");
    assert_eq!(lower_tr("ILIK"), "ılık");
    assert_eq!(lower_tr("İzmir"), "izmir");
    assert_eq!(upper_tr("çğiş öü"), "ÇĞİŞ ÖÜ");
    assert_eq!(lower_tr("ÇĞİŞ ÖÜ"), "çğiş öü");

    // The default Unicode rules would get these wrong.
    assert_ne!("istanbul".to_uppercase(), "İSTANBUL");
    assert_ne!("ILIK".to_lowercase(), "ılık");

    assert_eq!(title_case_tr("KADIKÖY"), "Kadıköy");
    assert_eq!(title_case_tr("DİYARBAKIR"), "Diyarbakır");
    assert_eq!(title_case_tr("ISPARTA"), "Isparta");
    assert_eq!(title_case_tr("İÇEL"), "İçel");
    assert_eq!(title_case_tr("GÜMÜŞHANE"), "Gümüşhane");
    assert_eq!(title_case_tr("atatürk mah."), "Atatürk Mah.");
    assert_eq!(title_case_tr("YENİ  MAHALLE"), "Yeni  Mahalle");
    assert_eq!(title_case_tr(""), "");

    assert_eq!(ascii_slug("Şanlıurfa"), "sanliurfa");
    assert_eq!(ascii_slug("Iğdır"), "igdir");
    assert_eq!(ascii_slug("Afyonkarahisar"), "afyonkarahisar");
    assert_eq!(ascii_slug("İç Anadolu"), "ic-anadolu");
    assert_eq!(ascii_slug("--Ç--"), "c");

    assert_eq!(search_key("İSTANBUL"), search_key("Istanbul"));
    assert_eq!(search_key("İSTANBUL"), search_key("istanbul"));
}

#[test]
fn postal_code_rule() {
    for valid in ["01000", "06420", "34710", "81000", "76100"] {
        assert!(is_valid_postal_code(valid), "{valid}");
    }

    for invalid in [
        "",
        "3471",
        "347100",
        "00100",
        "82000",
        "99999",
        "3471a",
        "34 710",
        " 34710",
        "٣٤٧١٠",
        "34.10",
    ] {
        assert!(!is_valid_postal_code(invalid), "{invalid:?}");
    }

    assert_eq!(postal_code_province("34710").map(|p| p.name.as_str()), Some("İstanbul"));
    assert_eq!(postal_code_province("06100").map(|p| p.id), Some(6));
    assert!(postal_code_province("12").is_none());

    assert!(postal_code_matches_province("06420", "Ankara"));
    assert!(postal_code_matches_province("06420", "ANKARA"));
    assert!(postal_code_matches_province("06420", "06"));
    assert!(postal_code_matches_province("06420", "6"));
    assert!(!postal_code_matches_province("34420", "Ankara"));
    assert!(!postal_code_matches_province("0642", "Ankara"));
    assert!(!postal_code_matches_province("06420", "Atlantis"));
}

#[test]
fn province_and_district_consistency() {
    assert!(district_in_province("Ankara", "Çankaya"));
    assert!(district_in_province("ankara", "CANKAYA"));
    assert!(district_in_province("06", "Çankaya"));
    assert!(!district_in_province("İzmir", "Çankaya"));
    assert!(!district_in_province("Atlantis", "Çankaya"));
    assert!(!district_in_province("Ankara", ""));
    assert!(district_in_province("Amasya", "Merkez"));
    assert!(!district_in_province("İstanbul", "Merkez"));
}

#[test]
fn json_helpers_are_shaped_for_dropdowns() {
    let all = json::provinces_json();
    let list = all.as_array().expect("an array");

    assert_eq!(list.len(), 81);
    assert_eq!(
        list[0],
        serde_json::json!({ "id": 1, "name": "Adana", "slug": "adana" })
    );

    let districts = json::districts_json(34);

    assert_eq!(districts.as_array().map(Vec::len), Some(39));
    assert_eq!(districts[0]["name"], "Adalar");
    assert_eq!(districts[0]["id"], 34001);
    assert_eq!(json::districts_json(99), serde_json::json!([]));

    let istanbul = json::province_with_districts_json(34).expect("istanbul");

    assert_eq!(istanbul["region"], "Marmara");
    assert_eq!(istanbul["area_codes"], serde_json::json!([212, 216]));
    assert_eq!(istanbul["districts"].as_array().map(Vec::len), Some(39));
    assert!(json::province_with_districts_json(0).is_none());

    // Serde output of the types themselves.
    let value = serde_json::to_value(province(6).expect("ankara")).expect("serializes");

    assert_eq!(value["id"], 6);
    assert_eq!(value["region"], "İç Anadolu");
    assert!(value.get("district_range").is_none());
}
