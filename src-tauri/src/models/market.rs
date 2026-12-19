use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ProviderSymbol {
    pub provider: String,
    pub symbol: String,
}

// ---------------------------------------------------------------
// Laporan
// ---------------------------------------------------------------
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RefreshReport {
    pub updated: usize,
    pub skipped_fresh: usize,
    pub no_provider: usize,
    pub failed: Vec<FailedItem>,
    pub rate_limited: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FailedItem {
    pub asset_id: i64,
    pub symbol: String,
    pub reason: String,
}

#[derive(Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryReport {
    pub bars: usize,
    pub dividends: usize,
    pub splits: usize,
    pub first_date: Option<String>,
    pub last_date: Option<String>,
}

// ---------------------------------------------------------------
// Membaca riwayat yang sudah tersimpan
// ---------------------------------------------------------------
#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BarRow {
    pub date: String,
    pub open: Option<f64>,
    pub high: Option<f64>,
    pub low: Option<f64>,
    pub close: f64,
    pub adj_close: Option<f64>,
    pub volume: Option<f64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub capabilities: Capabilities,
}

// ---------------------------------------------------------------
// Kemampuan provider
// ---------------------------------------------------------------
//
/// Apa saja yang bisa disediakan sebuah provider. 
/// UI hanya menampilkan panel untuk data yang benar-benar tersedia.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Capabilities {
    pub quotes: bool,
    pub history: bool,
    pub corporate_actions: bool,
    pub foreign_flow: bool,
    pub order_book: bool,
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EnsureHistoryReport {
    pub synced: bool,
    pub range: Option<String>, /// Rentang yang diminta ke provider ("max" atau "1mo"); None jika dilewati.
    pub report: Option<HistoryReport>,
}