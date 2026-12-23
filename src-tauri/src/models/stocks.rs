use serde::{
    Deserialize,
    Serialize,
};

use crate::models::{
    ProviderSymbol,
    CatalogTagRef,
};

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ListStocksParams {
    pub query: Option<String>,
    pub sector: Option<String>,
    pub index: Option<String>,
    pub page: Option<u32>,      // mulai dari 1
    pub page_size: Option<u32>, // default 50, maks 200
}

/// Kuotasi terbaru dari tabel `quotes_latest` (null jika belum pernah diambil).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuoteRow {
    pub price: f64,
    pub change_abs: Option<f64>,
    pub change_pct: Option<f64>,
    pub volume: Option<f64>,
    pub as_of: String, /// Waktu data menurut provider (ISO 8601, UTC).
    pub fetched_at: String,/// Waktu aplikasi mengambil data (UTC, "YYYY-MM-DD HH:MM:SS").
    pub is_delayed: bool,
    pub source: String,
    pub day_high: Option<f64>,
    pub day_low: Option<f64>,
}

// Struct buat nampilin data yang ada di list stock dashboard (tabel)
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockRow {
    pub id: i64,
    pub symbol: String,
    pub name: String,
    pub short_name: Option<String>,
    pub aliases: Vec<String>,
    pub isin: Option<String>,
    pub exchange: String,
    pub currency: String,
    pub status: String,
    pub verified_at: Option<String>,
    pub sector: Option<String>,
    pub sub_sector: Option<String>,
    pub listing_board: Option<String>,
    pub listing_date: Option<String>,
    pub indices: Vec<String>,
    pub quote: Option<QuoteRow>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Page<T> {
    pub items: Vec<T>,
    pub total: i64,
    pub page: u32,
    pub page_size: u32,
}

#[derive(Debug, Serialize)]
pub struct FilterOption {
    pub value: String,
    pub label: String,
}

#[derive(Debug, Serialize)]
pub struct StockFilters {
    pub sectors: Vec<FilterOption>,
    pub indices: Vec<FilterOption>,
}

/// Satu label `catalog` beserta klasifikasinya di file referensi. 
/// Label yang punya beberapa jenis (misalnya "Bank") muncul sebagai beberapa entri; yang belum terdaftar punya `kind` = None.
#[derive(Debug, Serialize)]
pub struct SectorRef {
    pub code: String,
    pub name: Option<String>,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AddressInfo {
    pub street: Option<String>,
    pub city: Option<String>,
    pub province: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
}

// Struct buat nampilin data yang ada di company detail (code stock detail)
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockDetail {
    pub id: i64,
    pub symbol: String,
    pub name: String,
    pub short_name: Option<String>,
    pub aliases: Vec<String>,
    pub isin: Option<String>,
    pub exchange: String,
    pub currency: String,
    pub status: String,
    pub verified_at: Option<String>,
    pub sector: Option<SectorRef>,
    pub sub_sector: Option<String>,
    pub industry: Option<String>,
    pub sub_industry: Option<String>,
    pub underwriters: Vec<String>,
    pub listing_board: Option<String>,
    pub listing_date: Option<String>,
    pub address: AddressInfo,
    pub emails: Vec<String>,
    pub website: Option<String>,
    pub indices: Vec<String>, /// Kode indeks yang diturunkan dari `catalog` (lihat importer).
    pub catalog: Vec<String>, /// Label katalog apa adanya dari sumber.
    pub catalog_tags: Vec<CatalogTagRef>, /// Setiap label `catalog` dengan klasifikasinya (jenis, nama, tanggal peluncuran, deskripsi).
    pub provider_symbols: Vec<ProviderSymbol>,
    pub quote: Option<QuoteRow>,
}