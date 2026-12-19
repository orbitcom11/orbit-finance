//! Layanan data pasar: mengambil dari provider lalu menyimpannya ke SQLite.
//! Lokasi file: src-tauri/src/services/market.rs
//!
//! Aturan penting: kunci database TIDAK pernah dipegang selama menunggu jaringan.
//! Alurnya selalu: 
//! (1) kunci sebentar untuk membaca, 
//! (2) lepas kunci lalu panggil provider, 
//! (3) kunci lagi sebentar untuk menulis hasilnya dalam satu transaksi.
use std::sync::Arc;

use futures::stream::{
    self, 
    StreamExt,
};
use rusqlite::{
    params, 
    Connection,
};

use crate::db::Db;
use crate::core::ProviderError;
use crate::models::{
    RefreshReport,
    HistoryReport,
    BarRow,
    FailedItem,
    EnsureHistoryReport,
};
use crate::providers::{
    History, 
    HistoryRange, 
    MarketDataProvider, 
    Providers, 
    Quote,
};

const FRESH_SECS: i64 = 60; /// Kuotasi yang diambil kurang dari ini lalu dianggap masih segar (kecuali `force`).
const CONCURRENCY: usize = 4; /// Jumlah permintaan paralel ke provider; kecil agar tidak terkena rate limit.
const MAX_ASSETS_PER_CALL: usize = 200; /// Batas jumlah aset per panggilan, untuk mencegah ledakan permintaan.

// ---------------------------------------------------------------
// Laporan
// ---------------------------------------------------------------
struct Target {
    asset_id: i64,
    symbol: String,
    provider: Arc<dyn MarketDataProvider>,
}

fn lock<'a>(db: &'a Db) -> Result<std::sync::MutexGuard<'a, Connection>, String> {
    db.0.lock().map_err(|e| e.to_string())
}

// ---------------------------------------------------------------
// Kuotasi
// ---------------------------------------------------------------
pub async fn refresh_quotes(
    db: &Db,
    providers: &Providers,
    asset_ids: &[i64],
    force: bool,
) -> Result<RefreshReport, String> {
    // (1) Baca: menententukan aset mana yang perlu diambil dan dari provider apa.
    let (targets, mut report) = {
        let conn = lock(db)?;
        select_targets(&conn, providers, asset_ids, force).map_err(|e| e.to_string())?
    };

    // (2) Ambil dari jaringan tanpa memegang kunci database.
    let results: Vec<(Target, Result<Quote, ProviderError>)> = stream::iter(targets)
        .map(|t| async move {
            let r = t.provider.fetch_quote(&t.symbol).await;
            (t, r)
        })
        .buffer_unordered(CONCURRENCY)
        .collect()
        .await;

    // (3) Tulis semua hasil dalam satu transaksi.
    let mut conn = lock(db)?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    for (t, result) in results {
        match result {
            Ok(q) => match store_quote(&tx, t.asset_id, &q, t.provider.id()) {
                Ok(()) => report.updated += 1,
                Err(e) => report.failed.push(FailedItem {
                    asset_id: t.asset_id,
                    symbol: t.symbol,
                    reason: format!("gagal menyimpan: {e}"),
                }),
            },
            Err(e) => {
                if matches!(e, ProviderError::RateLimited) {
                    report.rate_limited = true;
                }
                report.failed.push(FailedItem {
                    asset_id: t.asset_id,
                    symbol: t.symbol,
                    reason: e.to_string(),
                });
            }
        }
    }
    tx.commit().map_err(|e| e.to_string())?;
    Ok(report)
}

fn select_targets(
    conn: &Connection,
    providers: &Providers,
    asset_ids: &[i64],
    force: bool,
) -> rusqlite::Result<(Vec<Target>, RefreshReport)> {
    let mut report = RefreshReport::default();
    let mut targets = Vec::new();
    let mut seen = std::collections::HashSet::new();

    for &id in asset_ids.iter().take(MAX_ASSETS_PER_CALL) {
        if !seen.insert(id) {
            continue;
        }

        if !force {
            let fresh: bool = conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM quotes_latest
                               WHERE asset_id = ?1 AND fetched_at > datetime('now', ?2))",
                params![id, format!("-{FRESH_SECS} seconds")],
                |r| r.get(0),
            )?;
            if fresh {
                report.skipped_fresh += 1;
                continue;
            }
        }

        match pick_provider(conn, providers, id, |p| p.capabilities().quotes)? {
            Some((provider, symbol)) => targets.push(Target { asset_id: id, symbol, provider }),
            None => report.no_provider += 1,
        }
    }
    Ok((targets, report))
}

/// Provider pertama (menurut prioritas) yang punya simbol untuk aset ini dan mendukung kemampuan yang diminta.
fn pick_provider(
    conn: &Connection,
    providers: &Providers,
    asset_id: i64,
    supports: impl Fn(&Arc<dyn MarketDataProvider>) -> bool,
) -> rusqlite::Result<Option<(Arc<dyn MarketDataProvider>, String)>> {
    let mut stmt = conn.prepare("SELECT symbol FROM provider_symbols WHERE asset_id = ?1 AND provider = ?2")?;
    for p in providers.iter().filter(|p| supports(p)) {
        let symbol: Option<String> = stmt
            .query_row(params![asset_id, p.id()], |r| r.get(0))
            .map(Some)
            .or_else(|e| match e {
                rusqlite::Error::QueryReturnedNoRows => Ok(None),
                other => Err(other),
            })?;
        if let Some(symbol) = symbol {
            return Ok(Some((p.clone(), symbol)));
        }
    }
    Ok(None)
}

pub fn store_quote(
    conn: &Connection,
    asset_id: i64,
    q: &Quote,
    source: &str,
) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO quotes_latest
             (asset_id, price, change_abs, change_pct, day_high, day_low, volume,
              is_delayed, as_of, source, fetched_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, datetime('now'))
         ON CONFLICT (asset_id) DO UPDATE SET
             price      = excluded.price,
             change_abs = excluded.change_abs,
             change_pct = excluded.change_pct,
             day_high   = excluded.day_high,
             day_low    = excluded.day_low,
             volume     = excluded.volume,
             is_delayed = excluded.is_delayed,
             as_of      = excluded.as_of,
             source     = excluded.source,
             fetched_at = excluded.fetched_at",
        params![
            asset_id,
            q.price,
            q.change_abs(),
            q.change_pct(),
            q.day_high,
            q.day_low,
            q.volume,
            q.is_delayed as i64,
            q.as_of.format("%Y-%m-%dT%H:%M:%SZ").to_string(),
            source,
        ],
    )?;
    Ok(())
}

// ---------------------------------------------------------------
// Riwayat harga + dividen + split
// ---------------------------------------------------------------
pub async fn sync_history(
    db: &Db,
    providers: &Providers,
    asset_id: i64,
    range: HistoryRange,
) -> Result<HistoryReport, String> {
    let picked = {
        let conn = lock(db)?;
        pick_provider(&conn, providers, asset_id, |p| p.capabilities().history)
            .map_err(|e| e.to_string())?
    };
    let Some((provider, symbol)) = picked else {
        return Err("aset ini tidak punya simbol di provider yang mendukung riwayat harga".into());
    };

    let history = provider
        .fetch_history(&symbol, range)
        .await
        .map_err(|e| format!("{symbol}: {e}"))?;

    let mut conn = lock(db)?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let report = store_history(&tx, asset_id, &history, provider.id()).map_err(|e| e.to_string())?;
    tx.commit().map_err(|e| e.to_string())?;
    Ok(report)
}

const HISTORY_FRESH_SECS: i64 = 600; /// Riwayat yang diambil kurang dari ini dianggap masih segar.
const MIN_BARS_FOR_INCREMENTAL: i64 = 60; /// Di bawah jumlah bar ini riwayat dianggap belum lengkap, sehingga yang diambil kembali seluruhnya.

/// Mengatur kapan riwayat perlu diambil, agar membuka halaman detail berulang kali tidak membanjiri request ke provider:
/// 
///  - baru saja diambil (< 10 menit) dan tidak dipaksa  -> dilewati
///  - riwayat kosong atau pendek (< 60 bar)             -> ambil seluruh riwayat ("max")
///  - selain itu                                        -> segarkan sebulan terakhir ("1mo")
pub async fn ensure_history(
    db: &Db,
    providers: &Providers,
    asset_id: i64,
    force: bool,
) -> Result<EnsureHistoryReport, String> {
    let (count, fresh): (i64, bool) = {
        let conn = lock(db)?;
        conn.query_row(
            "SELECT COUNT(*),
                    COALESCE(MAX(fetched_at) > datetime('now', ?2), 0)
             FROM prices_daily WHERE asset_id = ?1",
            params![asset_id, format!("-{HISTORY_FRESH_SECS} seconds")],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(|e| e.to_string())?
    };

    let range = if fresh && !force {
        None
    } else if count < MIN_BARS_FOR_INCREMENTAL {
        Some(HistoryRange::Max)
    } else {
        Some(HistoryRange::OneMonth)
    };

    match range {
        None => Ok(EnsureHistoryReport { synced: false, range: None, report: None }),
        Some(r) => {
            let report = sync_history(db, providers, asset_id, r).await?;
            Ok(EnsureHistoryReport {
                synced: true,
                range: Some(r.as_str().to_string()),
                report: Some(report),
            })
        }
    }
}

pub fn store_history(
    conn: &Connection,
    asset_id: i64,
    h: &History,
    source: &str,
) -> rusqlite::Result<HistoryReport> {
    let mut bar_stmt = conn.prepare(
        "INSERT INTO prices_daily
             (asset_id, date, open, high, low, close, adj_close, volume, source, fetched_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, datetime('now'))
         ON CONFLICT (asset_id, date) DO UPDATE SET
             open       = excluded.open,
             high       = excluded.high,
             low        = excluded.low,
             close      = excluded.close,
             adj_close  = excluded.adj_close,
             volume     = excluded.volume,
             source     = excluded.source,
             fetched_at = excluded.fetched_at",
    )?;
    for b in &h.bars {
        bar_stmt.execute(params![
            asset_id,
            b.date.to_string(),
            b.open,
            b.high,
            b.low,
            b.close,
            b.adj_close,
            b.volume,
            source,
        ])?;
    }

    for d in &h.dividends {
        conn.execute(
            "INSERT INTO corporate_actions (asset_id, action_type, ex_date, amount, currency, source)
             VALUES (?1, 'dividend', ?2, ?3, ?4, ?5)
             ON CONFLICT (asset_id, action_type, ex_date) DO UPDATE SET
                 amount = excluded.amount, currency = excluded.currency, source = excluded.source",
            params![asset_id, d.ex_date.to_string(), d.amount, h.currency, source],
        )?;
    }

    for s in &h.splits {
        let ratio = format!("{}:{}", plain(s.numerator), plain(s.denominator));
        conn.execute(
            "INSERT INTO corporate_actions (asset_id, action_type, ex_date, ratio, source)
             VALUES (?1, 'split', ?2, ?3, ?4)
             ON CONFLICT (asset_id, action_type, ex_date) DO UPDATE SET
                 ratio = excluded.ratio, source = excluded.source",
            params![asset_id, s.date.to_string(), ratio, source],
        )?;
    }

    Ok(HistoryReport {
        bars: h.bars.len(),
        dividends: h.dividends.len(),
        splits: h.splits.len(),
        first_date: h.bars.first().map(|b| b.date.to_string()),
        last_date: h.bars.last().map(|b| b.date.to_string()),
    })
}

/// 2.0 -> "2", 0.5 -> "0.5"
fn plain(v: f64) -> String {
    if v.fract() == 0.0 {
        format!("{}", v as i64)
    } else {
        v.to_string()
    }
}

// ---------------------------------------------------------------
// Membaca riwayat yang sudah tersimpan
// ---------------------------------------------------------------
//
/// `limit` bar terbaru, dikembalikan berurutan dari lama ke baru (siap digambar).
pub fn read_history(conn: &Connection, asset_id: i64, limit: u32) -> rusqlite::Result<Vec<BarRow>> {
    let mut stmt = conn.prepare(
        "SELECT date, open, high, low, close, adj_close, volume
         FROM prices_daily WHERE asset_id = ?1 ORDER BY date DESC LIMIT ?2",
    )?;
    let mut rows = stmt
        .query_map(params![asset_id, limit], |r| {
            Ok(BarRow {
                date: r.get(0)?,
                open: r.get(1)?,
                high: r.get(2)?,
                low: r.get(3)?,
                close: r.get(4)?,
                adj_close: r.get(5)?,
                volume: r.get(6)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    rows.reverse();
    Ok(rows)
}