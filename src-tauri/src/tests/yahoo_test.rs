// test untuk file yahoo.rs -> src-tauri/src/providers/yahoo.rs
use crate::core::error::ProviderError;
use crate::providers::{
    parse_chart,
    bars_from,
    history_from,
    quote_from,
    ChartResult,
    YahooProvider,
    HistoryRange,
    MarketDataProvider,
};

/// Contoh SINTETIS yang meniru struktur respons Yahoo (angkanya karangan).
/// Lima hari bursa; hari ke-3 tanpa data (null), seperti hari libur.
const SAMPLE: &str = r#"{
    "chart": {
        "result": [{
            "meta": {
            "currency": "IDR", "symbol": "BBCA.JK", "gmtoffset": 25200,
            "regularMarketPrice": 9050.0, "regularMarketTime": 1796892590,
            "regularMarketDayHigh": 9100.0, "regularMarketDayLow": 8975.0,
            "regularMarketVolume": 81234500, "chartPreviousClose": 8900.0
            },
            "timestamp": [1796349600, 1796608800, 1796695200, 1796781600, 1796868000],
            "events": {
            "dividends": { "1796781600": { "amount": 120.0, "date": 1796781600 } },
            "splits": { "1796608800": { "date": 1796608800, "numerator": 2, "denominator": 1, "splitRatio": "2:1" } }
            },
            "indicators": {
            "quote": [{
                "open":   [8900.0, 8950.0, null, 9000.0, 8990.0],
                "high":   [8980.0, 9010.0, null, 9060.0, 9100.0],
                "low":    [8850.0, 8920.0, null, 8970.0, 8975.0],
                "close":  [8950.0, 9000.0, null, 9020.0, 9050.0],
                "volume": [70000000, 65000000, null, 72000000, 81234500]
            }],
            "adjclose": [{ "adjclose": [8700.5, 8750.0, null, 8800.25, 9050.0] }]
            }
        }],
        "error": null
        }
    }"#;

const NOT_FOUND: &str = r#"{
    "chart":{
        "result":null,
        "error":{"code":"Not Found","description":"No data found, symbol may be delisted"}
        }
    }"#;

fn parsed() -> ChartResult {
    parse_chart(SAMPLE, "BBCA.JK").unwrap()
}

#[test]
fn bars_skip_null_days_and_use_exchange_dates() {
    let bars = bars_from(&parsed());
    let dates: Vec<String> = bars.iter().map(|b| b.date.to_string()).collect();
    assert_eq!(dates, ["2026-12-04", "2026-12-07", "2026-12-09", "2026-12-10"]); // 02:00 UTC + 7 jam = 09:00 WIB: harinya sama, tidak bergeser.
    assert_eq!(bars[0].close, 8950.0);
    assert_eq!(bars[0].adj_close, Some(8700.5));
    assert_eq!(bars[3].volume, Some(81234500.0));
}

#[test]
fn quote_uses_previous_bar_for_previous_close() {
    let q = quote_from(&parsed(), "BBCA.JK").unwrap();
    assert_eq!(q.price, 9050.0);
    assert_eq!(q.previous_close, Some(9020.0)); // bar sebelum bar terakhir
    assert_eq!(q.change_abs(), Some(30.0));
    assert!((q.change_pct().unwrap() - 0.3326).abs() < 0.001);
    assert_eq!(q.volume, Some(81234500.0));
    assert_eq!(q.currency.as_deref(), Some("IDR"));
    assert!(q.is_delayed);
    assert_eq!(q.as_of.to_rfc3339(), "2026-12-10T08:49:50+00:00");
}

#[test]
fn history_includes_dividends_and_splits() {
    let h = history_from(&parsed(), "BBCA.JK").unwrap();
    assert_eq!(h.bars.len(), 4);
    assert_eq!(h.dividends.len(), 1);
    assert_eq!(h.dividends[0].ex_date.to_string(), "2026-12-09");
    assert_eq!(h.dividends[0].amount, 120.0);
    assert_eq!(h.splits.len(), 1);
    assert_eq!(h.splits[0].date.to_string(), "2026-12-07");
    assert_eq!((h.splits[0].numerator, h.splits[0].denominator), (2.0, 1.0));
}

#[test]
fn unknown_symbol_maps_to_not_found() {
    assert!(matches!(
        parse_chart(NOT_FOUND, "XXXX.JK"),
        Err(ProviderError::NotFound(s)) if s == "XXXX.JK"
    ));
}

#[test]
fn garbage_and_empty_results_are_errors_not_panics() {
    assert!(matches!(parse_chart("<html>", "X"), Err(ProviderError::Parse(_))));
    assert!(matches!(
        parse_chart(r#"{"chart":{"result":[],"error":null}}"#, "X"),
        Err(ProviderError::NoData(_))
    ));
}

#[test]
fn tolerates_missing_optional_sections() {
    // Tanpa events, tanpa adjclose, tanpa meta lengkap.
    let json = r#"{
    "chart":{
        "result":[{
            "meta": {"currency":"IDR","gmtoffset":25200},
            "timestamp":[1796349600,1796608800],
            "indicators":{"quote":[{"open":[1,2],"high":[1,2],"low":[1,2],"close":[10,12],"volume":[5,6]}]}
        }]
    }}"#;
    let r = parse_chart(json, "X").unwrap();
    let h = history_from(&r, "X").unwrap();
    assert_eq!(h.bars.len(), 2);
    assert!(h.dividends.is_empty() && h.splits.is_empty());
    assert_eq!(h.bars[0].adj_close, None);

    // harga diambil dari bar terakhir bila meta tidak menyertakannya
    let q = quote_from(&r, "X").unwrap();
    assert_eq!((q.price, q.previous_close), (12.0, Some(10.0)));
}

#[test]
fn duplicate_dates_keep_the_last_bar() {
    let json = r#"{
    "chart":{
        "result":[{
            "meta": {"gmtoffset":25200},
            "timestamp":[1796349600,1796349600],
            "indicators":{"quote":[{"open":[1,1],"high":[1,1],"low":[1,1],"close":[10,11],"volume":[1,1]}]}
        }]
    }}"#;
    let bars = bars_from(&parse_chart(json, "X").unwrap());
    assert_eq!(bars.len(), 1);
    assert_eq!(bars[0].close, 11.0);
}

/// Uji langsung ke server Yahoo.
#[tokio::test]
#[ignore = "memerlukan koneksi internet ke Yahoo Finance"]
async fn live_quote_and_history_for_bbca() {
    let y = YahooProvider::new();
    let q = y.fetch_quote("BBCA.JK").await.expect("quote");
    println!("{q:#?}");
    assert!(q.price > 0.0);

    let h = y.fetch_history("BBCA.JK", HistoryRange::OneMonth).await.expect("history");
    println!("{} bar, {} dividen, {} split", h.bars.len(), h.dividends.len(), h.splits.len());
    assert!(!h.bars.is_empty());
}