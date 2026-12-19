use rusqlite::Connection;

use crate::importer::import_idx_stocks_str;
use crate::models::stocks::{
    ListStocksParams,
    StockRow,
};
use crate::commands::{
    query_stocks,
    fts_query,
    query_filters,
};

const DATA: &str = r#"{
    "schema_version": 4,
    "stocks": [
    { "code": "BBCA", "name": "PT Bank Central Asia Tbk", "short_name": "Bank Central Asia",
        "aliases": ["BCA"], "isin": "ID1000109507", "verified_at": "2026-12-13", "exchange": "IDX", "currency": "IDR",
        "sector": { "code": "IDXFINANCE", "name": "Keuangan" }, "sub_sector": "Bank",
        "catalog": ["IHSG", "LQ45"] },
    { "code": "BMRI", "name": "PT Bank Mandiri (Persero) Tbk", "short_name": "Bank Mandiri",
        "aliases": ["Mandiri"], "exchange": "IDX", "currency": "IDR",
        "sector": { "code": "IDXFINANCE", "name": "Keuangan" }, "sub_sector": "Bank",
        "catalog": ["IHSG", "LQ45"] },
    { "code": "BCAF", "name": "PT Contoh Finance Tbk", "exchange": "IDX", "currency": "IDR",
        "sector": { "code": "IDXFINANCE", "name": "Keuangan" }, "sub_sector": "Pembiayaan",
        "catalog": ["IHSG"] },
    { "code": "TLKM", "name": "PT Telkom Indonesia (Persero) Tbk", "short_name": "Telkom Indonesia",
        "aliases": ["Telkom"], "exchange": "IDX", "currency": "IDR",
        "sector": { "code": "IDXINFRA", "name": "Infrastruktur" },
        "catalog": ["IHSG", "LQ45"] }
    ]
}"#;

const TAGS: &str = r#"{ "tags": [
    {"tag": "IHSG", "kind": "index"},
    {"tag": "LQ45", "kind": "index"},
    {"tag": "IDX30", "kind": "index"}
] }"#;

fn db() -> Connection {
    let mut conn = crate::db::open_in_memory().unwrap();
    crate::importer::import_catalog_tags_str(&mut conn, TAGS).unwrap();
    let r = import_idx_stocks_str(&mut conn, DATA).unwrap();
    assert!(r.failed.is_empty(), "{:?}", r.failed);
    conn
}

fn search_rows(conn: &Connection, q: &str) -> Vec<StockRow> {
    let p = ListStocksParams { query: Some(q.into()), ..Default::default() };
    query_stocks(conn, &p).unwrap().items
}

fn search(conn: &Connection, q: &str) -> Vec<String> {
    let p = ListStocksParams { query: Some(q.into()), ..Default::default() };
    query_stocks(conn, &p).unwrap().items.into_iter().map(|s| s.symbol).collect()
}

#[test]
fn fts_query_is_sanitized() {
    assert_eq!(fts_query("bank cen").as_deref(), Some("\"bank\"* \"cen\"*"));
    assert_eq!(fts_query("  \"; DROP --  ").as_deref(), Some("\"DROP\"*"));
    assert_eq!(fts_query("***"), None);
}

#[test]
fn browse_lists_everything_sorted_by_code() {
    let conn = db();
    let page = query_stocks(&conn, &ListStocksParams::default()).unwrap();
    let codes: Vec<_> = page.items.iter().map(|s| s.symbol.as_str()).collect();
    assert_eq!(codes, ["BBCA", "BCAF", "BMRI", "TLKM"]);
    assert_eq!(page.total, 4);
}

#[test]
fn rows_expose_new_fields() {
    let conn = db();
    let p = ListStocksParams { query: Some("BBCA".into()), ..Default::default() };
    let row = query_stocks(&conn, &p).unwrap().items.remove(0);
    assert_eq!(row.short_name.as_deref(), Some("Bank Central Asia"));
    assert_eq!(row.aliases, ["BCA"]);
    assert_eq!(row.isin.as_deref(), Some("ID1000109507"));
    assert_eq!(row.verified_at.as_deref(), Some("2026-12-13"));
}

#[test]
fn finds_by_alias_short_name_isin_and_name() {
    let conn = db();
    assert_eq!(search(&conn, "mandiri"), ["BMRI"]); // alias & nama
    assert_eq!(search(&conn, "telkom"), ["TLKM"]); // short_name
    assert_eq!(search(&conn, "id1000109507"), ["BBCA"]); // ISIN
    assert_eq!(search(&conn, "bank cen"), ["BBCA"]); // beberapa kata + prefix
    assert!(search(&conn, "tidakada").is_empty());
}

#[test]
fn exact_code_ranks_first() {
    let conn = db();

    // "BCA" adalah alias BBCA dan awalan kode BCAF; keduanya muncul.
    let hits = search(&conn, "bca");

    assert!(hits.contains(&"BBCA".to_string()) && hits.contains(&"BCAF".to_string()));

    // Mengetik kode persis harus menaruh kode itu paling atas.
    assert_eq!(search(&conn, "BCAF")[0], "BCAF");
    assert_eq!(search(&conn, "tlkm")[0], "TLKM");
}

#[test]
fn search_combines_with_filters_and_total_matches() {
    let conn = db();
    let p = ListStocksParams {
        query: Some("bank".into()),
        sector: Some("IDXFINANCE".into()),
        index: Some("lq45".into()), // huruf kecil dinormalisasi
        ..Default::default()
    };
    let page = query_stocks(&conn, &p).unwrap();
    assert_eq!(page.total, 2);
    assert_eq!(page.items.len(), 2);

    let none = ListStocksParams {
        query: Some("bank".into()),
        sector: Some("IDXINFRA".into()),
        ..Default::default()
    };
    assert_eq!(query_stocks(&conn, &none).unwrap().total, 0);
}

#[test]
fn rows_carry_latest_quote_when_available() {
    let conn = db();
    conn.execute(
        "INSERT INTO quotes_latest
                (asset_id, price, change_abs, change_pct, volume, is_delayed, as_of, source, day_high, day_low)
            SELECT id, 9050, 30, 0.33, 81234500, 1, '2026-12-10T08:49:50Z', 'yahoo', 9100, 8975
            FROM assets WHERE symbol = 'BBCA'",
        [],
    )
    .unwrap();

    let page = query_stocks(&conn, &ListStocksParams::default()).unwrap();
    assert_eq!(page.total, 4); // LEFT JOIN tidak menggandakan atau membuang baris
    let bbca = page.items.iter().find(|s| s.symbol == "BBCA").unwrap();
    let q = bbca.quote.as_ref().expect("BBCA punya kuotasi");
    assert_eq!((q.price, q.change_abs, q.volume), (9050.0, Some(30.0), Some(81234500.0)));
    assert!(q.is_delayed && q.source == "yahoo" && q.as_of == "2026-12-10T08:49:50Z");
    assert!(!q.fetched_at.is_empty());
    assert_eq!((q.day_high, q.day_low), (Some(9100.0), Some(8975.0)));

    let bmri = page.items.iter().find(|s| s.symbol == "BMRI").unwrap();
    assert!(bmri.quote.is_none()); // belum pernah diambil

    // Pencarian + kuotasi bekerja bersama pada varian query FTS.
    let hit = search_rows(&conn, "bca");
    assert!(hit.iter().any(|s| s.symbol == "BBCA" && s.quote.is_some()));
}

#[test]
fn pagination_reports_total_and_slices() {
    let conn = db();
    let p = ListStocksParams { page: Some(2), page_size: Some(3), ..Default::default() };
    let page = query_stocks(&conn, &p).unwrap();
    assert_eq!(page.total, 4);
    assert_eq!(page.items.len(), 1);
    assert_eq!(page.items[0].symbol, "TLKM");
}

#[test]
fn filters_list_only_populated_options() {
    let conn = db();
    let f = query_filters(&conn).unwrap();
    let sectors: Vec<_> = f.sectors.iter().map(|s| s.value.as_str()).collect();
    
    // Diurutkan berdasarkan label tampilan: "Infrastruktur" < "Keuangan".
    assert_eq!(sectors, ["IDXINFRA", "IDXFINANCE"]);
    assert!(f.indices.iter().any(|i| i.value == "LQ45"));

    // Label indeks = kodenya sendiri (bukan nama panjang).
    assert!(f.indices.iter().all(|i| i.label == i.value));
    assert!(!f.indices.iter().any(|i| i.value == "IDX30")); // tanpa anggota
}