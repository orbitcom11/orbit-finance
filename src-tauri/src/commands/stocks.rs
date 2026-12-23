//! Command Tauri untuk daftar & pencarian saham.
//! Lokasi file: src-tauri/src/commands/stocks.rs
use rusqlite::{
    types::ToSql, 
    Connection,
};
use tauri::State;

use crate::models::{
    ListStocksParams,
    QuoteRow,
    StockRow,
    Page,
    FilterOption,
    StockFilters
};
use crate::{
    core::AppError, 
    db::Db,
};

/// Baca 10 kolom kuotasi mulai dari indeks `first`. 
/// None jika belum ada kuotasi (hasil LEFT JOIN yang kosong).
pub fn read_quote(
    r: &rusqlite::Row<'_>,
    first: usize,
) -> rusqlite::Result<Option<QuoteRow>> {
    let Some(price) = r.get::<_, Option<f64>>(first)? else {
        return Ok(None);
    };
    Ok(Some(QuoteRow {
        price,
        change_abs: r.get(first + 1)?,
        change_pct: r.get(first + 2)?,
        volume: r.get(first + 3)?,
        as_of: r.get(first + 4)?,
        fetched_at: r.get(first + 5)?,
        is_delayed: r.get::<_, i64>(first + 6)? != 0,
        source: r.get(first + 7)?,
        day_high: r.get(first + 8)?,
        day_low: r.get(first + 9)?,
    }))
}

// ---------------------------------------------------------------
// Command
// ---------------------------------------------------------------
#[tauri::command]
pub fn list_stocks(
    db: State<'_, Db>,
    params: ListStocksParams,
) -> Result<Page<StockRow>, AppError> {
    let conn = db.0.lock().map_err(|e| AppError::Lock(e.to_string()))?;
    Ok(query_stocks(&conn, &params)?)
}

#[tauri::command]
pub fn list_filters(
    db: State<'_, Db>
) -> Result<StockFilters, AppError> {
    let conn = db.0.lock().map_err(|e| AppError::Lock(e.to_string()))?;
    Ok(query_filters(&conn)?)
}

// ---------------------------------------------------------------
// Query
// ---------------------------------------------------------------

/// Kolom kuotasi dari `quotes_latest` (alias `ql`). Urutannya harus sama dengan `read_quote`.
pub const QUOTE_COLUMNS: &str = "ql.price, ql.change_abs, ql.change_pct, ql.volume, \
     ql.as_of, ql.fetched_at, ql.is_delayed, ql.source, ql.day_high, ql.day_low";

/// Tanpa pencarian: daftar biasa, urut berdasarkan kode.
const FROM_BROWSE: &str = "
    FROM assets a
    JOIN stock_profiles sp ON sp.asset_id = a.id
    LEFT JOIN quotes_latest ql ON ql.asset_id = a.id
    WHERE a.asset_type = 'stock'
      AND (:sector IS NULL OR sp.sector_code = :sector)
      AND (:idx IS NULL OR EXISTS (
            SELECT 1 FROM asset_indices ai
            WHERE ai.asset_id = a.id AND ai.index_code = :idx))
";

/// Dengan pencarian: mulai dari indeks FTS5 (symbol, name, short_name, aliases, isin) agar `bm25()` bisa dipakai untuk mengurutkan berdasarkan relevansi.
const FROM_SEARCH: &str = "
    FROM assets_fts
    JOIN assets a ON a.id = assets_fts.rowid
    JOIN stock_profiles sp ON sp.asset_id = a.id
    LEFT JOIN quotes_latest ql ON ql.asset_id = a.id
    WHERE assets_fts MATCH :q
      AND a.asset_type = 'stock'
      AND (:sector IS NULL OR sp.sector_code = :sector)
      AND (:idx IS NULL OR EXISTS (
            SELECT 1 FROM asset_indices ai
            WHERE ai.asset_id = a.id AND ai.index_code = :idx))
";

/// Kode yang persis sama dengan yang diketik selalu di atas, lalu relevansi.
/// Bobot kolom FTS: symbol, name, short_name, aliases, isin (lebih besar = lebih penting).
const ORDER_SEARCH: &str = "ORDER BY (a.symbol = :exact) DESC, bm25(assets_fts, 10.0, 4.0, 6.0, 8.0, 10.0), a.symbol";
const ORDER_BROWSE: &str = "ORDER BY a.symbol";

pub fn query_stocks(conn: &Connection, p: &ListStocksParams) -> rusqlite::Result<Page<StockRow>> {
    let page = p.page.unwrap_or(1).max(1);
    let page_size = p.page_size.unwrap_or(50).clamp(1, 200);
    let offset = (page - 1).saturating_mul(page_size);

    let q = p.query.as_deref().and_then(fts_query);
    let exact = p
        .query
        .as_deref()
        .map(|s| s.trim().to_uppercase())
        .filter(|s| !s.is_empty());
    let sector = non_empty(p.sector.as_deref());
    let idx = non_empty(p.index.as_deref()).map(|s| s.to_uppercase());
    let searching = q.is_some();

    let (from, order) = if searching {
        (FROM_SEARCH, ORDER_SEARCH)
    } else {
        (FROM_BROWSE, ORDER_BROWSE)
    };

    // Parameter bernama yang tidak dipakai statement akan ditolak rusqlite, jadi daftar parameter disusun sesuai varian query.
    let mut count_params: Vec<(&str, &dyn ToSql)> = vec![(":sector", &sector), (":idx", &idx)];
    if searching {
        count_params.push((":q", &q));
    }

    let total: i64 = conn.query_row(
        &format!("SELECT COUNT(*) {from}"),
        count_params.as_slice(),
        |r| r.get(0),
    )?;

    let sql = format!(
        "SELECT a.id, a.symbol, a.name, a.short_name, a.aliases, a.isin,
                a.exchange_code, a.currency, a.status, a.verified_at,
                sp.sector_name, sp.sub_sector, sp.listing_board, sp.listing_date,
                (SELECT group_concat(index_code, ',')
                   FROM asset_indices WHERE asset_id = a.id) AS indices,
                {QUOTE_COLUMNS}
         {from}
         {order}
         LIMIT :limit OFFSET :offset"
    );

    let mut data_params = count_params;
    if searching {
        data_params.push((":exact", &exact));
    }
    data_params.push((":limit", &page_size));
    data_params.push((":offset", &offset));

    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(data_params.as_slice(), |r| {
        let verified_at: Option<String> = r.get(9)?;
        let aliases_json: String = r.get(4)?;
        let aliases: Vec<String> = serde_json::from_str(&aliases_json).unwrap_or_default();

        let indices_csv: Option<String> = r.get(14)?;
        let mut indices: Vec<String> = indices_csv
            .map(|s| s.split(',').map(String::from).collect())
            .unwrap_or_default();
        indices.sort();

        // Kolom 14..23 berasal dari LEFT JOIN: semuanya NULL jika belum ada kuotasi.
        let quote = read_quote(r, 15)?;

        Ok(StockRow {
            id: r.get(0)?,
            symbol: r.get(1)?,
            name: r.get(2)?,
            short_name: r.get(3)?,
            aliases,
            isin: r.get(5)?,
            exchange: r.get(6)?,
            currency: r.get(7)?,
            status: r.get(8)?,
            verified_at,
            sector: r.get(10)?,
            sub_sector: r.get(11)?,
            listing_board: r.get(12)?,
            listing_date: r.get(13)?,
            indices,
            quote,
        })
    })?;
    let items = rows.collect::<rusqlite::Result<Vec<_>>>()?;

    Ok(Page { items, total, page, page_size })
}

pub fn query_filters(conn: &Connection) -> rusqlite::Result<StockFilters> {
    let sectors = conn
        .prepare(
            "SELECT DISTINCT sector_code, COALESCE(sector_name, sector_code)
             FROM stock_profiles
             WHERE sector_code IS NOT NULL
             ORDER BY 2",
        )?
        .query_map([], |r| {
            Ok(FilterOption { value: r.get(0)?, label: r.get(1)? })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    // Dropdown indeks menampilkan kodenya (LQ45, IDX30, ...), bukan nama panjang, jadi nilai dan label sama-sama diambil dari kolom `code`.
    let indices = conn
        .prepare(
            "SELECT mi.code
             FROM market_indices mi
             WHERE EXISTS (SELECT 1 FROM asset_indices ai WHERE ai.index_code = mi.code)
             ORDER BY mi.code",
        )?
        .query_map([], |r| {
            let code: String = r.get(0)?;
            Ok(FilterOption { label: code.clone(), value: code })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok(StockFilters { sectors, indices })
}

// ---------------------------------------------------------------
// Helper
// ---------------------------------------------------------------
fn non_empty(s: Option<&str>) -> Option<String> {
    s.map(str::trim).filter(|v| !v.is_empty()).map(String::from)
}

/// Ubah input pengguna menjadi query FTS5 yang aman.
/// Hanya huruf/angka yang dipertahankan, tiap kata dibungkus tanda kutip dan diberi prefix match: "bank cen" -> "\"bank\"* \"cen\"*".
pub fn fts_query(input: &str) -> Option<String> {
    let tokens: Vec<String> = input
        .split_whitespace()
        .map(|t| t.chars().filter(|c| c.is_alphanumeric()).collect::<String>())
        .filter(|t| !t.is_empty())
        .map(|t| format!("\"{t}\"*"))
        .collect();
    if tokens.is_empty() {
        None
    } else {
        Some(tokens.join(" "))
    }
}