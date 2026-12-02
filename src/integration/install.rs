use ::laravel::db::{self, values};

use crate::ptt::ImportPlan;

/// What [`import_plan`] wrote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallSummary {
    /// Rows upserted into `neighbourhoods`.
    pub imported: usize,
    /// The date of the list that was recorded (`YYYY-MM-DD`), when known.
    pub source_date: Option<String>,
}

/// Store a planned PTT import (see [`crate::ptt::plan_import`]) in the `neighbourhoods` table and record the run in
/// `ptt_imports`.
///
/// Rows are upserted on `(district_id, locality, name)`, so running it again with a newer list updates postal codes
/// and adds new neighbourhoods; neighbourhoods that are no longer in the list stay unless `fresh` is `true`, which
/// deletes every neighbourhood first. All of it runs in one transaction. The embedded provinces and districts must be
/// in the database already (`turkiye:seed`).
///
/// `source` is a file name or URL (it is stored, so leave query strings out); `source_date` is `YYYY-MM-DD`.
///
/// # Errors
///
/// Fails when the tables are missing, the provinces and districts were not seeded, or the database fails. A failure
/// leaves the tables as they were.
pub async fn import_plan(
    plan: &ImportPlan,
    source: Option<&str>,
    source_date: Option<&str>,
    fresh: bool,
) -> ::laravel::Result<InstallSummary> {
    let now = ::laravel::now().timestamp();

    db::transaction(async |_| {
        if fresh {
            db::table("neighbourhoods").delete().await?;
        }

        for chunk in plan.neighbourhoods.chunks(1000) {
            let rows: Vec<_> = chunk
                .iter()
                .map(|row| {
                    values! {
                        province_id: i64::from(row.province_id),
                        district_id: i64::from(row.district_id),
                        locality: row.locality.clone(),
                        name: row.name.clone(),
                        postal_code: row.postal_code.clone(),
                        created_at: now,
                        updated_at: now,
                    }
                })
                .collect();

            db::table("neighbourhoods")
                .upsert(
                    rows,
                    ["district_id", "locality", "name"],
                    ["province_id", "postal_code", "updated_at"],
                )
                .await?;
        }

        db::table("ptt_imports")
            .insert(values! {
                source: source.map(str::to_owned),
                source_date: source_date.map(str::to_owned),
                rows_read: plan.total_rows as i64,
                imported: plan.neighbourhoods.len() as i64,
                unmatched_rows: plan.unmatched_rows() as i64,
                invalid_rows: plan.invalid_rows as i64,
                duplicate_rows: plan.duplicate_rows as i64,
                created_at: now,
                updated_at: now,
            })
            .await?;

        Ok(InstallSummary {
            imported: plan.neighbourhoods.len(),
            source_date: source_date.map(str::to_owned),
        })
    })
    .await
}
