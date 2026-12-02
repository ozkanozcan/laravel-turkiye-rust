use std::collections::HashMap;
use std::sync::OnceLock;

use serde::Serialize;

use crate::region::Region;
use crate::text;

const PROVINCES: &str = include_str!("../data/provinces.tsv");
const DISTRICTS: &str = include_str!("../data/districts.tsv");

/// One of the 81 provinces (il) of Türkiye.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Province {
    /// The plate code, `1` to `81`. It is the province's identity everywhere in this crate.
    pub id: u8,
    /// The name with Turkish letters, for example `"İstanbul"`.
    pub name: String,
    /// The ASCII slug of the name, for example `"istanbul"`.
    pub slug: String,
    /// The geographical region.
    pub region: Region,
    /// The telephone area codes without the leading zero. İstanbul has two (`212` Europe, `216` Asia).
    pub area_codes: Vec<u16>,
    #[serde(skip)]
    district_range: std::ops::Range<usize>,
}

impl Province {
    /// The plate code as the two-digit text used by postal codes and licence plates: `"01"`, `"34"`.
    #[must_use]
    pub fn plate_code(&self) -> String {
        format!("{:02}", self.id)
    }

    /// The districts (ilçe) of the province, in Turkish alphabetical order.
    #[must_use]
    pub fn districts(&self) -> &'static [District] {
        dataset().districts.get(self.district_range.clone()).unwrap_or_default()
    }

    /// Find one of the province's districts by name, ignoring case and accents.
    #[must_use]
    pub fn district(&self, name: &str) -> Option<&'static District> {
        let key = text::search_key(name);

        self.districts()
            .iter()
            .find(|district| text::search_key(&district.name) == key)
    }

    /// Whether the province has a district of this name.
    #[must_use]
    pub fn has_district(&self, name: &str) -> bool {
        self.district(name).is_some()
    }
}

/// A district (ilçe) of a province.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct District {
    /// A stable id: the plate code times 1000 plus the position (from 1) of the district in the province's Turkish
    /// alphabetical list, so İstanbul's first district, Adalar, is `34001`. A new district can change the ids of the
    /// ones after it, so store the plate code and the name if you need to survive data updates.
    pub id: u32,
    /// The name with Turkish letters, for example `"Çankaya"`. `"Merkez"` is the central district of a province
    /// that is not a metropolitan municipality.
    pub name: String,
    /// The ASCII slug of the name.
    pub slug: String,
    /// The plate code of the province.
    pub province_id: u8,
}

impl District {
    /// The province the district belongs to.
    #[must_use]
    pub fn province(&self) -> &'static Province {
        // The data is validated by the crate's tests, so the province always exists.
        &dataset().provinces[usize::from(self.province_id) - 1]
    }
}

pub(crate) struct Dataset {
    provinces: Vec<Province>,
    districts: Vec<District>,
    province_keys: HashMap<String, u8>,
}

fn dataset() -> &'static Dataset {
    static DATASET: OnceLock<Dataset> = OnceLock::new();

    DATASET.get_or_init(load)
}

fn data_lines(source: &str) -> impl Iterator<Item = &str> {
    source
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
}

fn parse_region(name: &str) -> Option<Region> {
    Region::find(name)
}

fn load() -> Dataset {
    let mut provinces: Vec<Province> = Vec::with_capacity(81);

    for line in data_lines(PROVINCES) {
        let mut fields = line.split('\t');
        let (Some(plate), Some(name), Some(region), Some(codes)) =
            (fields.next(), fields.next(), fields.next(), fields.next())
        else {
            continue;
        };
        let (Ok(id), Some(region)) = (plate.parse::<u8>(), parse_region(region)) else {
            continue;
        };

        provinces.push(Province {
            id,
            name: name.to_owned(),
            slug: text::ascii_slug(name),
            region,
            area_codes: codes.split(',').filter_map(|code| code.trim().parse().ok()).collect(),
            district_range: 0..0,
        });
    }

    provinces.sort_by_key(|province| province.id);

    let mut names: HashMap<u8, Vec<&str>> = HashMap::new();

    for line in data_lines(DISTRICTS) {
        if let Some((plate, list)) = line.split_once('\t')
            && let Ok(id) = plate.parse::<u8>()
        {
            names
                .entry(id)
                .or_default()
                .extend(list.split(',').map(str::trim).filter(|name| !name.is_empty()));
        }
    }

    let mut districts = Vec::with_capacity(973);

    for province in &mut provinces {
        let mut list = names.remove(&province.id).unwrap_or_default();

        list.sort_by(|a, b| text::cmp_tr(a, b));
        list.dedup();

        let start = districts.len();

        for (index, name) in list.into_iter().enumerate() {
            districts.push(District {
                id: u32::from(province.id) * 1000 + index as u32 + 1,
                name: name.to_owned(),
                slug: text::ascii_slug(name),
                province_id: province.id,
            });
        }

        province.district_range = start..districts.len();
    }

    let province_keys = provinces
        .iter()
        .map(|province| (text::search_key(&province.name), province.id))
        .collect();

    Dataset {
        provinces,
        districts,
        province_keys,
    }
}

/// All 81 provinces, ordered by plate code.
#[must_use]
pub fn provinces() -> &'static [Province] {
    &dataset().provinces
}

/// All districts of all provinces, ordered by plate code and then Turkish alphabetically.
#[must_use]
pub fn districts() -> &'static [District] {
    &dataset().districts
}

/// The province with this plate code (`1` to `81`).
#[must_use]
pub fn province(plate_code: u8) -> Option<&'static Province> {
    plate_code
        .checked_sub(1)
        .and_then(|index| dataset().provinces.get(usize::from(index)))
}

/// Find a province by name or plate code. The name is compared ignoring case and accents, so `"istanbul"`,
/// `"İSTANBUL"` and `"Istanbul"` all find İstanbul. A plate code may be given as text: `"34"`, `"06"` or `"6"`.
///
/// ```
/// use laravel_turkiye::find_province;
///
/// assert_eq!(find_province("IĞDIR").map(|p| p.id), Some(76));
/// assert_eq!(find_province("06").map(|p| p.name.as_str()), Some("Ankara"));
/// assert!(find_province("Atlantis").is_none());
/// ```
#[must_use]
pub fn find_province(query: &str) -> Option<&'static Province> {
    let query = query.trim();

    if !query.is_empty() && query.len() <= 2 && query.bytes().all(|byte| byte.is_ascii_digit()) {
        return query.parse().ok().and_then(province);
    }

    dataset()
        .province_keys
        .get(&text::search_key(query))
        .and_then(|id| province(*id))
}

/// The provinces of a region, ordered by plate code.
pub fn provinces_in(region: Region) -> impl Iterator<Item = &'static Province> {
    provinces().iter().filter(move |province| province.region == region)
}

/// The districts of the province with this plate code, or an empty slice when there is no such province.
#[must_use]
pub fn districts_of(plate_code: u8) -> &'static [District] {
    province(plate_code).map_or(&[], Province::districts)
}

/// The district with this id (see [`District::id`]).
#[must_use]
pub fn district(id: u32) -> Option<&'static District> {
    let plate = u8::try_from(id / 1000).ok()?;

    districts_of(plate).iter().find(|district| district.id == id)
}

/// Find a district of the province with this plate code by name, ignoring case and accents.
#[must_use]
pub fn find_district(plate_code: u8, name: &str) -> Option<&'static District> {
    province(plate_code).and_then(|province| province.district(name))
}

/// Every district with this name, across all provinces. District names repeat (`Merkez`, `Gölbaşı`, `Yenişehir`), so
/// the result can hold several.
#[must_use]
pub fn find_districts(name: &str) -> Vec<&'static District> {
    let key = text::search_key(name);

    districts()
        .iter()
        .filter(|district| text::search_key(&district.name) == key)
        .collect()
}
