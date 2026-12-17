//! Lapisan penyedia data pasar (harga, riwayat, aksi korporasi).
//! Lokasi file: src-tauri/src/providers/mod.rs
//!
//! Semua sumber data (Yahoo, CoinGecko, Binance, ...) mengimplementasikan trait `MarketDataProvider`. 
//! Layer `services` hanya berbicara dengan trait ini, sehingga mengganti atau menambah sumber data tidak mengubah logika lain.

mod yahoo;

pub use yahoo::{
    bars_from,
    parse_chart,
    history_from,
    quote_from,
    ChartResult,
    YahooProvider
};

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use serde::Serialize;

use crate::core::error::ProviderError;

// ---------------------------------------------------------------
// Kemampuan provider
// ---------------------------------------------------------------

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

// ---------------------------------------------------------------
// Tipe data hasil provider (tidak bergantung pada format provider mana pun)
// ---------------------------------------------------------------
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryRange {
    OneMonth,
    SixMonths,
    OneYear,
    FiveYears,
    Max,
}

impl HistoryRange {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::OneMonth => "1mo",
            Self::SixMonths => "6mo",
            Self::OneYear => "1y",
            Self::FiveYears => "5y",
            Self::Max => "max",
        }
    }
}

impl FromStr for HistoryRange {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "1mo" => Ok(Self::OneMonth),
            "6mo" => Ok(Self::SixMonths),
            "1y" => Ok(Self::OneYear),
            "5y" => Ok(Self::FiveYears),
            "max" => Ok(Self::Max),
            other => Err(format!(
                "rentang tidak dikenal: '{other}' (pilihan: 1mo, 6mo, 1y, 5y, max)"
            )),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Quote {
    pub price: f64,
    pub previous_close: Option<f64>,
    pub day_high: Option<f64>,
    pub day_low: Option<f64>,
    pub volume: Option<f64>,
    pub as_of: DateTime<Utc>, // Waktu data menurut provider (UTC).
    pub currency: Option<String>,
    pub is_delayed: bool, // Data dari provider gratis umumnya tertunda; tandai agar UI jujur.
}

impl Quote {
    pub fn change_abs(&self) -> Option<f64> {
        self.previous_close.map(|p| self.price - p)
    }

    pub fn change_pct(&self) -> Option<f64> {
        self.previous_close
            .filter(|p| *p > 0.0)
            .map(|p| (self.price - p) / p * 100.0)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Bar {
    pub date: NaiveDate,
    pub open: Option<f64>,
    pub high: Option<f64>,
    pub low: Option<f64>,
    pub close: f64,
    pub adj_close: Option<f64>, /// Harga ter-adjust (split/dividen) menurut provider.
    pub volume: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DividendEvent {
    pub ex_date: NaiveDate,
    pub amount: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SplitEvent {
    pub date: NaiveDate,
    pub numerator: f64,
    pub denominator: f64,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct History {
    pub bars: Vec<Bar>,
    pub dividends: Vec<DividendEvent>,
    pub splits: Vec<SplitEvent>,
    pub currency: Option<String>,
}

// ---------------------------------------------------------------
// Trait
// ---------------------------------------------------------------
#[async_trait]
pub trait MarketDataProvider: Send + Sync {
    /// Pengenal singkat, sama dengan kunci di tabel `provider_symbols` (misalnya "yahoo").
    fn id(&self) -> &'static str;
    fn display_name(&self) -> &'static str;
    fn capabilities(&self) -> Capabilities;

    /// `symbol` adalah simbol milik provider untuk saat ini yaitu yahoofinance (misalnya "BBCA.JK"), bukan kode internal.
    async fn fetch_quote(&self, symbol: &str) -> Result<Quote, ProviderError>;
    async fn fetch_history(
        &self,
        symbol: &str,
        range: HistoryRange,
    ) -> Result<History, ProviderError>;
}

// ---------------------------------------------------------------
// Registry
// ---------------------------------------------------------------

/// Kumpulan provider yang aktif. 
/// Urutan = prioritas: untuk satu aset, provider pertama yang punya simbol untuk aset itu yang dipakai.
pub struct Providers {
    list: Vec<Arc<dyn MarketDataProvider>>,
}

impl Providers {
    pub fn new(list: Vec<Arc<dyn MarketDataProvider>>) -> Self {
        Self { list }
    }

    fn get(&self, id: &str) -> Option<Arc<dyn MarketDataProvider>> {
        self.list.iter().find(|p| p.id() == id).cloned()
    }

    /// Provider berurutan sesuai prioritas.
    pub fn iter(&self) -> impl Iterator<Item = &Arc<dyn MarketDataProvider>> {
        self.list.iter()
    }
}