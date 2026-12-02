use thiserror::Error;

/// Result alias of the crate's core.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Failures of the framework-independent core: reading a PTT postal code file.
#[derive(Debug, Error)]
pub enum Error {
    /// The file is a zip archive that could not be read.
    #[error("the archive could not be read: {0}")]
    Archive(String),
    /// The spreadsheet could not be opened or read.
    #[error("the spreadsheet could not be read: {0}")]
    Workbook(String),
    /// The archive holds no spreadsheet (`.xlsx`, `.xls`, `.ods`).
    #[error("the archive contains no spreadsheet")]
    NoSpreadsheet,
    /// No worksheet has the il, ilçe, mahalle and posta kodu columns.
    #[error("no worksheet has the columns il, ilçe, mahalle and posta kodu")]
    MissingColumns,
    /// The file (or a file inside the archive) is larger than the limit.
    #[error("the file is larger than the allowed {limit} bytes")]
    TooLarge {
        /// The limit in bytes.
        limit: u64,
    },
}
