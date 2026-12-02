use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("provinces", |table| {
            // The plate code (1 to 81), written explicitly by `turkiye:seed`.
            table.id();
            table.string("name").length(100);
            table.string("slug").length(100).unique();
            // The geographical region, for example "İç Anadolu".
            table.string("region").length(50);
            // Telephone area codes without the leading zero, comma separated ("212,216").
            table.string("area_codes").length(50);
        })
        .await
}
