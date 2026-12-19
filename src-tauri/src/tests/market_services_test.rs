// test untuk file market.rs -> src-tauri/src/services/market.rs
//
// ---------------------------------------------------------------
// Test (dengan menggunakan provider palsu, tanpa jaringan)
// ---------------------------------------------------------------
use async_trait::async_trait;
use chrono::{
    NaiveDate, 
    TimeZone, 
    Utc,
};
use std::sync::atomic::{
    AtomicUsize, 
    Ordering,
};
use std::sync::{
    Arc,
    Mutex,
};
use rusqlite::params;

use crate::core::ProviderError;
use crate::db::Db;
use crate::models::{
    HistoryReport,
    Capabilities,
    EnsureHistoryReport,
};
use crate::importer::import_idx_stocks_str;
use crate::providers::{
    MarketDataProvider,
    Quote,
    History,
    HistoryRange,
    Providers,
    Bar,
    DividendEvent, 
    SplitEvent,
};
use crate::services::{
    refresh_quotes,
    sync_history,
    read_history,
    ensure_history,
};

const DATA: &str = r#"{ "schema_version": 4, "stocks": [
    { "code": "BBCA", "name": "A", "exchange": "IDX", "currency": "IDR",
    "provider_symbols": {"yahoo": "BBCA.JK"}, "sector": {"code":"IDXFINANCE","name":"Keuangan"} },
    { "code": "BBRI", "name": "B", "exchange": "IDX", "currency": "IDR",
    "provider_symbols": {"yahoo": "BBRI.JK"}, "sector": {"code":"IDXFINANCE","name":"Keuangan"} },
    { "code": "BMRI", "name": "C", "exchange": "IDX", "currency": "IDR",
    "provider_symbols": {"yahoo": "BMRI.JK"}, "sector": {"code":"IDXFINANCE","name":"Keuangan"} },
    { "code": "TLKM", "name": "D", "exchange": "IDX", "currency": "IDR",
    "sector": {"code":"IDXINFRA","name":"Infrastruktur"} }
]}"#;

/// Provider palsu: harga = 1000 + panjang simbol; simbol tertentu dibuat gagal.
struct Fake {
    calls: AtomicUsize,
    ranges: Mutex<Vec<&'static str>>,
    fail_symbol: Option<&'static str>,
    rate_limit_symbol: Option<&'static str>,
}

impl Fake {
    fn ok() -> Arc<Self> {
        Arc::new(Self { calls: AtomicUsize::new(0), ranges: Mutex::new(vec![]), fail_symbol: None, rate_limit_symbol: None })
    }
}

#[async_trait]
impl MarketDataProvider for Fake {
    fn id(&self) -> &'static str { "yahoo" }
    fn display_name(&self) -> &'static str { "Fake" }
    fn capabilities(&self) -> Capabilities {
        Capabilities { quotes: true, history: true, corporate_actions: true, ..Default::default() }
    }
    async fn fetch_quote(&self, symbol: &str) -> Result<Quote, ProviderError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if Some(symbol) == self.rate_limit_symbol { return Err(ProviderError::RateLimited); }
        if Some(symbol) == self.fail_symbol { return Err(ProviderError::NotFound(symbol.into())); }
        Ok(Quote {
            price: 1000.0 + symbol.len() as f64,
            previous_close: Some(1000.0),
            day_high: Some(1100.0), day_low: Some(990.0), volume: Some(500.0),
            as_of: Utc.with_ymd_and_hms(2026, 12, 10, 8, 49, 50).unwrap(),
            currency: Some("IDR".into()),
            is_delayed: true,
        })
    }
    async fn fetch_history(&self, _s: &str, r: HistoryRange) -> Result<History, ProviderError> {
        self.ranges.lock().unwrap().push(r.as_str());
        let d = |day| NaiveDate::from_ymd_opt(2026, 12, day).unwrap();
        Ok(History {
            bars: vec![
                Bar { date: d(8), open: Some(1.0), high: Some(2.0), low: Some(0.5), close: 1.5, adj_close: Some(1.4), volume: Some(10.0) },
                Bar { date: d(9), open: None, high: None, low: None, close: 1.6, adj_close: None, volume: None },
            ],
            dividends: vec![DividendEvent { ex_date: d(9), amount: 120.0 }],
            splits: vec![SplitEvent { date: d(8), numerator: 2.0, denominator: 1.0 }],
            currency: Some("IDR".into()),
        })
    }
}

fn setup() -> (Db, Vec<i64>) {
    let mut conn = crate::db::open_in_memory().unwrap();
    let r = import_idx_stocks_str(&mut conn, DATA).unwrap();
    assert!(r.failed.is_empty());
    let ids = ["BBCA", "BBRI", "BMRI", "TLKM"]
        .iter()
        .map(|s| conn.query_row("SELECT id FROM assets WHERE symbol=?1", [s], |r| r.get(0)).unwrap())
        .collect();
    (Db(Mutex::new(conn)), ids)
}

fn providers(p: Arc<Fake>) -> Providers {
    Providers::new(vec![p])
}

fn count(db: &Db, sql: &str) -> i64 {
    db.0.lock().unwrap().query_row(sql, [], |r| r.get(0)).unwrap()
}

#[tokio::test]
async fn refresh_stores_quotes_and_reports_missing_provider_symbol() {
    let (db, ids) = setup();
    let fake = Fake::ok();
    let rep = refresh_quotes(&db, &providers(fake.clone()), &ids, false).await.unwrap();

    assert_eq!(rep.updated, 3);
    assert_eq!(rep.no_provider, 1); // TLKM tanpa simbol Yahoo
    assert!(rep.failed.is_empty() && !rep.rate_limited);
    assert_eq!(count(&db, "SELECT COUNT(*) FROM quotes_latest"), 3);

    let (price, abs, pct, delayed, as_of): (f64, f64, f64, i64, String) = db.0.lock().unwrap()
        .query_row(
            "SELECT q.price, q.change_abs, q.change_pct, q.is_delayed, q.as_of
                FROM quotes_latest q JOIN assets a ON a.id=q.asset_id WHERE a.symbol='BBCA'",
            [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        ).unwrap();
    assert_eq!(price, 1007.0); // 1000 + len("BBCA.JK")
    assert_eq!(abs, 7.0);
    assert!((pct - 0.7).abs() < 1e-9);
    assert_eq!(delayed, 1);
    assert_eq!(as_of, "2026-12-10T08:49:50Z");
}

#[tokio::test]
async fn fresh_quotes_are_skipped_unless_forced() {
    let (db, ids) = setup();
    let fake = Fake::ok();
    let p = providers(fake.clone());

    refresh_quotes(&db, &p, &ids, false).await.unwrap();
    assert_eq!(fake.calls.load(Ordering::SeqCst), 3);

    let again = refresh_quotes(&db, &p, &ids, false).await.unwrap();
    assert_eq!((again.updated, again.skipped_fresh), (0, 3));
    assert_eq!(fake.calls.load(Ordering::SeqCst), 3); // tidak memanggil provider lagi

    let forced = refresh_quotes(&db, &p, &ids, true).await.unwrap();
    assert_eq!(forced.updated, 3);
    assert_eq!(fake.calls.load(Ordering::SeqCst), 6);
}

#[tokio::test]
async fn one_failure_does_not_block_the_others() {
    let (db, ids) = setup();
    let fake = Arc::new(Fake {
        calls: AtomicUsize::new(0),
        ranges: Mutex::new(vec![]),
        fail_symbol: Some("BBRI.JK"),
        rate_limit_symbol: None,
    });
    let rep = refresh_quotes(&db, &providers(fake), &ids, false).await.unwrap();

    assert_eq!(rep.updated, 2);
    assert_eq!(rep.failed.len(), 1);
    assert_eq!(rep.failed[0].symbol, "BBRI.JK");
    assert!(rep.failed[0].reason.contains("tidak ditemukan"));
    assert_eq!(count(&db, "SELECT COUNT(*) FROM quotes_latest"), 2);
}

#[tokio::test]
async fn rate_limit_is_flagged() {
    let (db, ids) = setup();
    let fake = Arc::new(Fake {
        calls: AtomicUsize::new(0),
        ranges: Mutex::new(vec![]),
        fail_symbol: None,
        rate_limit_symbol: Some("BMRI.JK"),
    });
    let rep = refresh_quotes(&db, &providers(fake), &ids, false).await.unwrap();
    assert!(rep.rate_limited);
    assert_eq!(rep.updated, 2);
}

#[tokio::test]
async fn duplicate_ids_are_fetched_once() {
    let (db, ids) = setup();
    let fake = Fake::ok();
    let dup = vec![ids[0], ids[0], ids[0]];
    let rep = refresh_quotes(&db, &providers(fake.clone()), &dup, false).await.unwrap();
    assert_eq!(rep.updated, 1);
    assert_eq!(fake.calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn sync_history_stores_bars_dividends_and_splits_idempotently() {
    let (db, ids) = setup();
    let p = providers(Fake::ok());

    let rep = sync_history(&db, &p, ids[0], HistoryRange::OneYear).await.unwrap();
    assert_eq!(
        rep,
        HistoryReport {
            bars: 2, dividends: 1, splits: 1,
            first_date: Some("2026-12-08".into()),
            last_date: Some("2026-12-09".into()),
        }
    );
    // sinkron ulang tidak menggandakan data
    sync_history(&db, &p, ids[0], HistoryRange::OneYear).await.unwrap();
    assert_eq!(count(&db, "SELECT COUNT(*) FROM prices_daily"), 2);
    assert_eq!(count(&db, "SELECT COUNT(*) FROM corporate_actions"), 2);

    let (amount, currency): (f64, String) = db.0.lock().unwrap()
        .query_row("SELECT amount, currency FROM corporate_actions WHERE action_type='dividend'", [], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap();
    assert_eq!((amount, currency.as_str()), (120.0, "IDR"));
    let ratio: String = db.0.lock().unwrap()
        .query_row("SELECT ratio FROM corporate_actions WHERE action_type='split'", [], |r| r.get(0))
        .unwrap();
    assert_eq!(ratio, "2:1");
}

#[tokio::test]
async fn sync_history_without_provider_symbol_gives_clear_error() {
    let (db, ids) = setup();
    let err = sync_history(&db, &providers(Fake::ok()), ids[3], HistoryRange::OneYear)
        .await
        .unwrap_err();
    assert!(err.contains("tidak punya simbol"));
}

#[tokio::test]
async fn read_history_returns_latest_bars_oldest_first() {
    let (db, ids) = setup();
    sync_history(&db, &providers(Fake::ok()), ids[0], HistoryRange::OneYear).await.unwrap();

    let all = read_history(&db.0.lock().unwrap(), ids[0], 10).unwrap();
    assert_eq!(all.iter().map(|b| b.date.as_str()).collect::<Vec<_>>(), ["2026-12-08", "2026-12-09"]);
    let last_only = read_history(&db.0.lock().unwrap(), ids[0], 1).unwrap();
    assert_eq!(last_only[0].date, "2026-12-09");
    assert_eq!(all[1].adj_close, None);
}

/// Mengisi `n` bar harian palsu untuk satu aset (langsung ke database).
fn seed_bars(db: &Db, asset_id: i64, n: i64) {
    db.0.lock().unwrap().execute(
        "WITH RECURSIVE s(i) AS (SELECT 0 UNION ALL SELECT i + 1 FROM s WHERE i < ?2 - 1)
            INSERT INTO prices_daily (asset_id, date, close, source)
            SELECT ?1, date('2026-01-01', '+' || i || ' days'), 100 + i, 'test' FROM s",
        params![asset_id, n],
    ).unwrap();
}

fn make_stale(db: &Db) {
    db.0.lock().unwrap()
        .execute("UPDATE prices_daily SET fetched_at = datetime('now', '-1 hour')", [])
        .unwrap();
}

#[tokio::test]
async fn ensure_history_first_open_fetches_everything_then_skips_while_fresh() {
    let (db, ids) = setup();
    let fake = Fake::ok();
    let p = providers(fake.clone());

    let first = ensure_history(&db, &p, ids[0], false).await.unwrap();
    assert!(first.synced);
    assert_eq!(first.range.as_deref(), Some("max"));
    assert_eq!(first.report.unwrap().bars, 2);

    let second = ensure_history(&db, &p, ids[0], false).await.unwrap();
    assert_eq!(second, EnsureHistoryReport { synced: false, range: None, report: None });
    assert_eq!(fake.ranges.lock().unwrap().as_slice(), ["max"]); // tidak memanggil provider lagi
}

#[tokio::test]
async fn ensure_history_refreshes_only_the_last_month_once_history_is_long_enough() {
    let (db, ids) = setup();
    let fake = Fake::ok();
    let p = providers(fake.clone());
    seed_bars(&db, ids[0], 100);

    // masih segar -> dilewati
    assert!(!ensure_history(&db, &p, ids[0], false).await.unwrap().synced);
    // dipaksa -> sebulan terakhir saja
    let forced = ensure_history(&db, &p, ids[0], true).await.unwrap();
    assert_eq!(forced.range.as_deref(), Some("1mo"));
    // sudah basi -> sebulan terakhir
    make_stale(&db);
    let stale = ensure_history(&db, &p, ids[0], false).await.unwrap();
    assert_eq!(stale.range.as_deref(), Some("1mo"));
    assert_eq!(fake.ranges.lock().unwrap().as_slice(), ["1mo", "1mo"]);
}

#[tokio::test]
async fn ensure_history_refetches_everything_when_the_stored_history_is_short() {
    let (db, ids) = setup();
    let fake = Fake::ok();
    let p = providers(fake.clone());
    seed_bars(&db, ids[0], 10); // contoh: pernah mencoba sync riwayat pendek
    make_stale(&db);

    let r = ensure_history(&db, &p, ids[0], false).await.unwrap();
    assert_eq!(r.range.as_deref(), Some("max"));
}

#[tokio::test]
async fn ensure_history_propagates_the_missing_symbol_error() {
    let (db, ids) = setup();
    let err = ensure_history(&db, &providers(Fake::ok()), ids[3], false).await.unwrap_err();
    assert!(err.contains("tidak punya simbol"));
}

/// Future harus `Send` agar bisa dipakai di command async Tauri. 
/// Kalau ada kunci database yang tertahan melewati `.await`, test ini gagal dikompilasi.
#[test]
fn service_futures_are_send() {
    fn assert_send<T: Send>(_: T) {}
    let (db, _) = setup();
    let p = providers(Fake::ok());
    assert_send(refresh_quotes(&db, &p, &[], false));
    assert_send(sync_history(&db, &p, 1, HistoryRange::OneYear));
    assert_send(ensure_history(&db, &p, 1, false));
}