//! Provider Yahoo Finance (endpoint chart v8).
//! Lokasi file: src-tauri/src/providers/yahoo.rs
//!
//! PERHATIAN: ini API tidak resmi. 
//! Bentuk respons atau aturan aksesnya bisa berubah kapan saja tanpa pemberitahuan, dan penggunaannya tunduk pada syarat layanan Yahoo. 
//! Oleh Karena itu semua pengetahuan tentang format Yahoo dikurung di file ini; 
//! bagian lain aplikasi hanya melihat trait `MarketDataProvider`.
use std::collections::{
    BTreeMap, 
    HashMap,
};
use std::time::Duration;

use async_trait::async_trait;
use chrono::{
    DateTime, 
    NaiveDate, 
    Utc,
};
use reqwest::{
    StatusCode, 
    Url,
};
use serde::Deserialize;

use super::{
    Bar, 
    Capabilities, 
    DividendEvent, 
    History, 
    HistoryRange, 
    MarketDataProvider,
    Quote, 
    SplitEvent,
};

use crate::core::error::ProviderError;

const DEFAULT_BASE_URL: &str = "https://query1.finance.yahoo.com";
const USER_AGENT: &str = "OrbitFinance/0.1";
const TIMEOUT: Duration = Duration::from_secs(15);

pub struct YahooProvider {
    client: reqwest::Client,
    base_url: Url,
}

impl YahooProvider {
    pub fn new() -> Self {
        Self::with_base_url(DEFAULT_BASE_URL)
    }

    /// Dipakai untuk mengarahkan ke server tiruan saat pengujian.
    fn with_base_url(base: &str) -> Self {
        let client = reqwest::Client::builder()
            .user_agent(USER_AGENT)
            .timeout(TIMEOUT)
            .build()
            .expect("gagal membuat HTTP client");
        let base_url = Url::parse(base).expect("base URL tidak valid");
        Self { client, base_url }
    }

    async fn chart(
        &self,
        symbol: &str,
        range: &str,
        with_events: bool,
    ) -> Result<ChartResult, ProviderError> {
        let mut url = self.base_url.clone();
        url.path_segments_mut()
            .map_err(|_| ProviderError::Parse("base URL tidak valid".into()))?
            .pop_if_empty()
            .extend(["v8", "finance", "chart", symbol]);
        {
            let mut q = url.query_pairs_mut();
            q.append_pair("range", range)
                .append_pair("interval", "1d")
                .append_pair("includeAdjustedClose", "true");
            if with_events {
                q.append_pair("events", "div,splits");
            }
        }

        let resp = self
            .client
            .get(url)
            .send()
            .await
            .map_err(|e| ProviderError::Network(e.to_string()))?;

        match resp.status() {
            StatusCode::TOO_MANY_REQUESTS => return Err(ProviderError::RateLimited),
            StatusCode::NOT_FOUND => return Err(ProviderError::NotFound(symbol.to_string())),
            s if !s.is_success() => return Err(ProviderError::Network(format!("HTTP {s}"))),
            _ => {}
        }

        let body = resp
            .text()
            .await
            .map_err(|e| ProviderError::Network(e.to_string()))?;
        parse_chart(&body, symbol)
    }
}

impl Default for YahooProvider {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl MarketDataProvider for YahooProvider {
    fn id(&self) -> &'static str { "yahoo" }

    fn display_name(&self) -> &'static str { "Yahoo Finance" }

    fn capabilities(&self) -> Capabilities {
        Capabilities {
            quotes: true,
            history: true,
            corporate_actions: true,
            foreign_flow: false,
            order_book: false,
        }
    }

    async fn fetch_quote(&self, symbol: &str) -> Result<Quote, ProviderError> {
        // 5 hari terakhir: cukup untuk mendapatkan penutupan sebelumnya, termasuk setelah akhir pekan dan hari libur bursa.
        let result = self.chart(symbol, "5d", false).await?;
        quote_from(&result, symbol)
    }

    async fn fetch_history(
        &self,
        symbol: &str,
        range: HistoryRange,
    ) -> Result<History, ProviderError> {
        let result = self.chart(symbol, range.as_str(), true).await?;
        history_from(&result, symbol)
    }
}

// ---------------------------------------------------------------
// Bentuk JSON respons Yahoo (hanya field yang dipakai; semuanya toleran)
// ---------------------------------------------------------------
#[derive(Debug, Deserialize)]
struct Envelope {
    chart: Chart,
}

#[derive(Debug, Deserialize)]
struct Chart {
    result: Option<Vec<ChartResult>>,
    error: Option<ChartError>,
}

#[derive(Debug, Deserialize)]
struct ChartError {
    code: Option<String>,
    description: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ChartResult {
    #[serde(default)]
    meta: Meta,
    #[serde(default)]
    timestamp: Vec<i64>,
    #[serde(default)]
    indicators: Indicators,
    #[serde(default)]
    events: Events,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Meta {
    currency: Option<String>,
    gmtoffset: Option<i64>, /// Selisih zona waktu bursa terhadap UTC dalam detik (Jakarta = 25200).
    regular_market_price: Option<f64>,
    regular_market_time: Option<i64>,
    regular_market_day_high: Option<f64>,
    regular_market_day_low: Option<f64>,
    regular_market_volume: Option<f64>,
    previous_close: Option<f64>,
    chart_previous_close: Option<f64>,
}

#[derive(Debug, Default, Deserialize)]
struct Indicators {
    #[serde(default)]
    quote: Vec<QuoteSeries>,
    #[serde(default)]
    adjclose: Vec<AdjSeries>,
}

/// Nilai `null` muncul untuk hari tanpa perdagangan, makanya `Option`.
#[derive(Debug, Default, Deserialize)]
struct QuoteSeries {
    #[serde(default)]
    open: Vec<Option<f64>>,
    #[serde(default)]
    high: Vec<Option<f64>>,
    #[serde(default)]
    low: Vec<Option<f64>>,
    #[serde(default)]
    close: Vec<Option<f64>>,
    #[serde(default)]
    volume: Vec<Option<f64>>,
}

#[derive(Debug, Default, Deserialize)]
struct AdjSeries {
    #[serde(default)]
    adjclose: Vec<Option<f64>>,
}

#[derive(Debug, Default, Deserialize)]
struct Events {
    #[serde(default)]
    dividends: HashMap<String, DividendRaw>,
    #[serde(default)]
    splits: HashMap<String, SplitRaw>,
}

#[derive(Debug, Deserialize)]
struct DividendRaw {
    amount: f64,
    date: i64,
}

#[derive(Debug, Deserialize)]
struct SplitRaw {
    date: i64,
    numerator: f64,
    denominator: f64,
}

// ---------------------------------------------------------------
// Parsing (fungsi murni, mudah diuji tanpa jaringan)
// ---------------------------------------------------------------
pub fn parse_chart(body: &str, symbol: &str) -> Result<ChartResult, ProviderError> {
    let env: Envelope =
        serde_json::from_str(body).map_err(|e| ProviderError::Parse(e.to_string()))?;

    if let Some(err) = env.chart.error {
        let code = err.code.unwrap_or_default();
        let desc = err.description.unwrap_or_default();
        return Err(if code.eq_ignore_ascii_case("not found") {
            ProviderError::NotFound(symbol.to_string())
        } else {
            ProviderError::Parse(format!("{code}: {desc}"))
        });
    }

    env.chart
        .result
        .and_then(|mut r| if r.is_empty() { None } else { Some(r.remove(0)) })
        .ok_or_else(|| ProviderError::NoData(symbol.to_string()))
}

/// Unix timestamp -> tanggal kalender di zona waktu bursa.
fn local_date(ts: i64, gmtoffset: i64) -> Option<NaiveDate> {
    DateTime::from_timestamp(ts + gmtoffset, 0).map(|dt| dt.date_naive())
}

pub fn bars_from(r: &ChartResult) -> Vec<Bar> {
    let offset = r.meta.gmtoffset.unwrap_or(0);
    let q = r.indicators.quote.first();
    let adj = r.indicators.adjclose.first();

    let mut by_date: BTreeMap<NaiveDate, Bar> = BTreeMap::new(); // BTreeMap: urut menurut tanggal, dan duplikat tanggal ditimpa yang terakhir.
    for (i, &ts) in r.timestamp.iter().enumerate() {
        let (Some(q), Some(date)) = (q, local_date(ts, offset)) else {
            continue;
        };
        let at = |v: &Vec<Option<f64>>| v.get(i).copied().flatten();
        let Some(close) = at(&q.close) else {
            continue; // hari tanpa data penutupan dilewati
        };
        by_date.insert(
            date,
            Bar {
                date,
                open: at(&q.open),
                high: at(&q.high),
                low: at(&q.low),
                close,
                adj_close: adj.and_then(|a| at(&a.adjclose)),
                volume: at(&q.volume),
            },
        );
    }
    by_date.into_values().collect()
}

pub fn quote_from(r: &ChartResult, symbol: &str) -> Result<Quote, ProviderError> {
    let bars = bars_from(r);
    let last = bars.last();

    let price = r
        .meta
        .regular_market_price
        .or(last.map(|b| b.close))
        .ok_or_else(|| ProviderError::NoData(symbol.to_string()))?;

    // Penutupan sebelumnya diambil dari bar sebelum bar terakhir; 
    // field meta hanya cadangan karena maknanya berbeda tergantung rentang yang diminta.
    let previous_close = if bars.len() >= 2 {
        Some(bars[bars.len() - 2].close)
    } else {
        r.meta.previous_close.or(r.meta.chart_previous_close)
    };

    let as_of = r
        .meta
        .regular_market_time
        .and_then(|t| DateTime::from_timestamp(t, 0))
        .unwrap_or_else(Utc::now);

    Ok(Quote {
        price,
        previous_close,
        day_high: r.meta.regular_market_day_high.or(last.and_then(|b| b.high)),
        day_low: r.meta.regular_market_day_low.or(last.and_then(|b| b.low)),
        volume: r.meta.regular_market_volume.or(last.and_then(|b| b.volume)),
        as_of,
        currency: r.meta.currency.clone(),
        is_delayed: true, // data gratis Yahoo untuk bursa Indonesia tertunda
    })
}

pub fn history_from(r: &ChartResult, symbol: &str) -> Result<History, ProviderError> {
    let bars = bars_from(r);
    if bars.is_empty() {
        return Err(ProviderError::NoData(symbol.to_string()));
    }
    let offset = r.meta.gmtoffset.unwrap_or(0);

    let mut dividends: Vec<DividendEvent> = r
        .events
        .dividends
        .values()
        .filter_map(|d| {
            Some(DividendEvent { ex_date: local_date(d.date, offset)?, amount: d.amount })
        })
        .collect();
    dividends.sort_by_key(|d| d.ex_date);

    let mut splits: Vec<SplitEvent> = r
        .events
        .splits
        .values()
        .filter_map(|s| {
            Some(SplitEvent {
                date: local_date(s.date, offset)?,
                numerator: s.numerator,
                denominator: s.denominator,
            })
        })
        .collect();
    splits.sort_by_key(|s| s.date);

    Ok(History { bars, dividends, splits, currency: r.meta.currency.clone() })
}