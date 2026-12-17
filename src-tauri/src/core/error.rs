use std::fmt::{
    Display,
    Formatter,
    Result,
};
use serde::{
    Serialize,
    Serializer,
};

// AppError -> Jika operasinya gagal, maka seluruh impor akan dibatalkan dan pesannya akan diteruskan ke frontend UI
#[derive(Debug)]
pub enum AppError{
    Lock(String), // Mutex state beracun (thread lain panik saat memegang kunci).
    Window(String), // Gagal membuat atau mengelola window (jendela).
    Storage(String), // Gagal membaca atau menulis penyimpanan di disk.
    Json(String), // File JSON tidak valid
    Database(String), // Gagal dalam menjalankan query atau transaksi SQLite
    UnsupportedVersion(u32), // Versi dari skema file JSON tidak di dukung
    InvalidReference(String), // File referensi dari label tidak valid
    Provider(String), // Gagal mengambil data dari provider
}

impl Display for AppError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::Lock(message) => write!(f, "Gagal mengunci state: {message}"),
            Self::Window(message) => write!(f, "Gagal mengelola jendela: {message}"),
            Self::Storage(message) => write!(f, "Gagal mengakses penyimpanan: {message}"),
            Self::Json(message) => write!(f, "JSON tidak valid: {message}"),
            Self::Database(message) => write!(f, "Gagal mengakses database: {message}"),
            Self::UnsupportedVersion(version) => write!(f, "schema_version {version} tidak didukung importer ini (hanya versi 3; konversi file lama dengan scripts/migrate_idx_stocks_v2_to_v3.py)"),
            Self::InvalidReference(message) => write!(f, "File referensi label tidak valid: {message}"),
            Self::Provider(message) => write!(f, "Gagal mengambil data: {message}"),
        }
    }
}

impl std::error::Error for AppError {}

impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

impl From<tauri::Error> for AppError {
    fn from(error: tauri::Error) -> Self {
        Self::Window(error.to_string())
    }
}

impl From<std::io::Error> for AppError {
    fn from(error: std::io::Error) -> Self {
        Self::Storage(error.to_string())
    }
}

impl From<serde_json::Error> for AppError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error.to_string())
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Database(error.to_string())
    }
}

// RecordError -> hanya terdapat satu record yang bermasalah, jadi record yang bermasalah tersebut akan dilewati dan impor akan tetap dilanjutkan.
#[derive(Debug)]
pub(crate) enum RecordError {
    Invalid(String),
    Db(rusqlite::Error),
}

impl Display for RecordError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::Invalid(message) => write!(f, "{message}"),
            Self::Db(error) => write!(f, "database: {error}"),
        }
    }
}

impl std::error::Error for RecordError {}

impl From<rusqlite::Error> for RecordError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Db(error)
    }
}

pub(crate) fn invalid(message: impl Into<String>) -> RecordError {
    RecordError::Invalid(message.into())
}

// ProviderError -> error dari provider data (yahoofinance.com untuk saat ini).
#[derive(Debug)]
pub enum ProviderError {
    RateLimited,
    NotFound(String),
    NoData(String),
    Network(String),
    Parse(String),
    Unsupported,
}

impl Display for ProviderError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::RateLimited => write!(f, "provider membatasi permintaan (rate limit)"),
            Self::NotFound(symbol) => write!(f, "simbol tidak ditemukan: {symbol}"),
            Self::NoData(target) => write!(f, "tidak ada data untuk {target}"),
            Self::Network(message) => write!(f, "gangguan jaringan: {message}"),
            Self::Parse(message) => write!(f, "respons tidak bisa dibaca: {message}"),
            Self::Unsupported => write!(f, "fitur ini tidak didukung provider"),
        }
    }
}

impl std::error::Error for ProviderError {}

impl From<ProviderError> for AppError {
    fn from(error: ProviderError) -> Self {
        Self::Provider(error.to_string())
    }
}