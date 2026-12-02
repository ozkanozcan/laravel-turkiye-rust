#![allow(dead_code)]

use std::io::Write;

use rust_xlsxwriter::Workbook;

/// A few hand-made rows in the layout of PTT's list. The names are real places but the postal codes and the
/// neighbourhoods are made up for the tests: this is not PTT data.
///
/// `(il, ilçe, semt/bucak/belde, mahalle, posta kodu)`
pub const ROWS: &[(&str, &str, &str, &str, &str)] = &[
    ("İSTANBUL", "ŞİŞLİ", "", "TESTTEPE MAH.", "34990"),
    ("İSTANBUL", "ŞİŞLİ", "", "ÖRNEKKÖY MAH.", "34991"),
    // Same district, locality and name again: the later row wins.
    ("İSTANBUL", "ŞİŞLİ", "", "ÖRNEKKÖY MAH.", "34992"),
    ("ANKARA", "ÇANKAYA", "DENEME", "IŞIKLAR MAH.", "06990"),
    // The province's name for its central district.
    ("AMASYA", "AMASYA", "", "ÖRNEK MAH.", "05990"),
    // An old short province name.
    ("AFYON", "MERKEZ", "", "SINAMA MAH.", "03990"),
    ("IĞDIR", "TUZLUCA", "", "IŞIKLI MAH.", "76990"),
    // No neighbourhood: the locality takes its place.
    ("İZMİR", "KONAK", "KURGU", "", "35990"),
    // Not matched.
    ("ATLANTIS", "FOO", "", "BAR MAH.", "99990"),
    ("ANKARA", "BİLİNMEYEN", "", "BAZ MAH.", "06991"),
    // The postal code does not start with the plate code of İzmir.
    ("İZMİR", "BORNOVA", "", "YANLIŞ MAH.", "34991"),
    // No postal code.
    ("İZMİR", "BORNOVA", "", "BOŞ MAH.", ""),
];

/// How many neighbourhoods [`ROWS`] yield: the 12 rows minus 2 unmatched, 2 invalid and 1 duplicate.
pub const USABLE: usize = 7;

/// The fixture as an `.xlsx` file with a header row. The postal code of the Ankara row is stored as a number, the way a
/// spreadsheet often does (`6990` for `06990`).
pub fn xlsx(header: bool) -> Vec<u8> {
    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet();
    let mut line = 0_u32;

    if header {
        for (column, title) in ["il", "ilçe", "semt_bucak_belde", "Mahalle", "PK"]
            .into_iter()
            .enumerate()
        {
            sheet.write_string(line, column as u16, title).expect("header cell");
        }
        line += 1;
    }

    for (province, district, locality, neighbourhood, code) in ROWS {
        sheet.write_string(line, 0, *province).expect("cell");
        sheet.write_string(line, 1, *district).expect("cell");
        sheet.write_string(line, 2, *locality).expect("cell");
        sheet.write_string(line, 3, *neighbourhood).expect("cell");

        if *code == "06990" {
            sheet.write_number(line, 4, 6990.0).expect("cell");
        } else if !code.is_empty() {
            sheet.write_string(line, 4, *code).expect("cell");
        }

        line += 1;
    }

    workbook.save_to_buffer().expect("the workbook should save")
}

/// A zip archive holding the spreadsheet, like `pk_list.zip`.
pub fn zipped(xlsx: &[u8], name: &str) -> Vec<u8> {
    let mut buffer = std::io::Cursor::new(Vec::new());

    {
        let mut archive = zip::ZipWriter::new(&mut buffer);

        archive
            .start_file(name, zip::write::SimpleFileOptions::default())
            .expect("zip entry");
        archive.write_all(xlsx).expect("zip contents");
        archive.finish().expect("zip finish");
    }

    buffer.into_inner()
}

/// A file that is removed when the value is dropped.
pub struct TempFile(pub std::path::PathBuf);

impl TempFile {
    pub fn new(name: &str, contents: &[u8]) -> Self {
        let directory = std::env::temp_dir().join(format!("laravel-turkiye-{}", std::process::id()));

        std::fs::create_dir_all(&directory).expect("a temporary directory");

        let path = directory.join(name);

        std::fs::write(&path, contents).expect("the temporary file should be writable");

        Self(path)
    }

    pub fn arg(&self) -> String {
        format!("'{}'", self.0.display())
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[cfg(feature = "database")]
pub mod app {
    use laravel::Application;
    use laravel::config::database::ConnectionConfig;
    use laravel::foundation::ApplicationBuilder;
    use laravel::testing::prelude::*;
    use laravel_turkiye::TurkiyeServiceProvider;

    /// A test application with the provider and an in-memory SQLite database.
    pub fn configure() -> ApplicationBuilder {
        Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_providers(|providers| {
                providers.add(TurkiyeServiceProvider);
            })
            .with_config(|config, _| {
                let mut connection = ConnectionConfig::new("sqlite::memory:");
                connection.max_connections = 1;
                config.database.default = "app".into();
                config.database.add_connection("app", connection);
            })
    }

    /// The application with the package's migrations run.
    pub async fn migrated(builder: ApplicationBuilder) -> Application {
        let app = builder.create();

        app.command("migrate").await.assert_successful();

        app
    }
}
