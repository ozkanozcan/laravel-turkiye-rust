use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("districts", |table| {
            // The plate code times 1000 plus the position in the province's alphabetical list (34001 is Adalar).
            table.id();
            table.foreign_id("province_id").constrained().cascade_on_delete();
            table.string("name").length(100);
            table.string("slug").length(100);

            table.unique(["province_id", "slug"]);
        })
        .await
}
