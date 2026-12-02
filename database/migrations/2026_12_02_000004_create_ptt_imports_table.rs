use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("ptt_imports", |table| {
            table.id();
            // Where the list came from: a file name or a URL (without a query string).
            table.string("source").length(500).nullable();
            // The date of the PTT list (YYYY-MM-DD), from the file name or the `--source-date` option.
            table.string("source_date").length(10).nullable();
            table.big_integer("rows_read").default(0);
            table.big_integer("imported").default(0);
            table.big_integer("unmatched_rows").default(0);
            table.big_integer("invalid_rows").default(0);
            table.big_integer("duplicate_rows").default(0);
            table.timestamps();
        })
        .await
}
