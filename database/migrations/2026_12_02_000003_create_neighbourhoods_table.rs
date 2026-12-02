use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("neighbourhoods", |table| {
            table.id();
            table.foreign_id("province_id").constrained().cascade_on_delete();
            table.foreign_id("district_id").constrained().cascade_on_delete();
            // The semt, bucak or belde of the PTT list. Empty (not null) when the row has none, so it can be part
            // of the unique index.
            table.string("locality").length(150).default("");
            // The mahalle.
            table.string("name").length(150);
            // The five-digit postal code. A string, because it can start with 0.
            table.string("postal_code").length(5);
            table.timestamps();

            table.unique(["district_id", "locality", "name"]);
            table.index("postal_code");
        })
        .await
}
