use ::laravel::db::{self, values};

/// What [`seed_provinces_and_districts`] wrote.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeedSummary {
    /// Rows written to `provinces`.
    pub provinces: usize,
    /// Rows written to `districts`.
    pub districts: usize,
}

/// Write the embedded provinces and districts to the `provinces` and `districts` tables. Existing rows (same id) are
/// updated, so it is safe to run again after upgrading the crate.
///
/// # Errors
///
/// Fails when the tables do not exist (run `laravel migrate`) or the database fails.
pub async fn seed_provinces_and_districts() -> ::laravel::Result<SeedSummary> {
    db::transaction(async |_| {
        let provinces: Vec<_> = crate::provinces()
            .iter()
            .map(|province| {
                values! {
                    id: i64::from(province.id),
                    name: province.name.clone(),
                    slug: province.slug.clone(),
                    region: province.region.name(),
                    area_codes: province
                        .area_codes
                        .iter()
                        .map(u16::to_string)
                        .collect::<Vec<_>>()
                        .join(","),
                }
            })
            .collect();
        let count = provinces.len();

        db::table("provinces")
            .upsert(provinces, ["id"], ["name", "slug", "region", "area_codes"])
            .await?;

        let districts: Vec<_> = crate::districts()
            .iter()
            .map(|district| {
                values! {
                    id: i64::from(district.id),
                    province_id: i64::from(district.province_id),
                    name: district.name.clone(),
                    slug: district.slug.clone(),
                }
            })
            .collect();
        let district_count = districts.len();

        for chunk in districts.chunks(250) {
            db::table("districts")
                .upsert(chunk.to_vec(), ["id"], ["province_id", "name", "slug"])
                .await?;
        }

        Ok(SeedSummary {
            provinces: count,
            districts: district_count,
        })
    })
    .await
}
