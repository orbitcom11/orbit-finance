use rusqlite::Connection;

use crate::commands::query_detail;
use crate::importer::{
    import_catalog_tags_str, 
    import_idx_stocks_str,
};

const TAGS: &str = r#"{ "schema_version": 3, "tags": [
    {"tag": "IHSG", "kind": "index", "name": "Indeks Harga Saham Gabungan (IHSG)",
        "tanggal peluncuran": "01-04-1983", "description": "Indeks gabungan"},
    {"tag": "LQ45", "kind": "index"},
    {"tag": "Bank", "kind": "sub_sector"}, {"tag": "Bank", "kind": "industry"} ] }"#;

const DATA: &str = r#"{ "schema_version": 4, "stocks": [
    { "code": "BBCA", "name": "PT Bank Central Asia Tbk", "short_name": "Bank Central Asia",
    "aliases": ["BCA"], "isin": "ID1000109507", "exchange": "IDX", "currency": "IDR",
    "provider_symbols": {"yahoo": "BBCA.JK"},
    "sector": {"code": "IDXFINANCE", "name": "Keuangan"}, "sub_sector": "Bank",
    "industry": "Bank", "sub_industry": "Bank",
    "underwriter": ["PT. Bahana Securities", "PT. Danareksa Sekuritas"],
    "listing_board": "Utama", "listing_date": "2000-05-31",
    "address": {"street": "Menara BCA", "city": "Jakarta Pusat", "province": "DKI Jakarta",
                "postal_code": "10310", "country": "ID"},
    "emails": ["ir@bca.co.id"], "website": "https://www.bca.co.id",
    "catalog": ["Bank", "LQ45", "IHSG", "Day Trade"],
    "verified_at": "2026-12-13", "updated_at": "2026-12-13" },
    { "code": "TLKM", "name": "PT Telkom Indonesia Tbk", "exchange": "IDX", "currency": "IDR" }
]}"#;

fn db() -> Connection {
    let mut conn = crate::db::open_in_memory().unwrap();
    import_catalog_tags_str(&mut conn, TAGS).unwrap();

    // TLKM sengaja tanpa sektor: dokumen minimal tetap harus bisa dibaca.
    let r = import_idx_stocks_str(&mut conn, &DATA.replace(
        r#""currency": "IDR" }]}"#,
        r#""currency": "IDR", "sector": {"code": "IDXINFRA", "name": "Infrastruktur"} }]}"#,
    ))
    .unwrap();
    assert!(r.failed.is_empty(), "{:?}", r.failed);
    conn
}

fn id_of(conn: &Connection, sym: &str) -> i64 {
    conn.query_row("SELECT id FROM assets WHERE symbol = ?1", [sym], |r| r.get(0)).unwrap()
}

#[test]
fn detail_contains_the_full_profile() {
    let conn = db();
    let d = query_detail(&conn, id_of(&conn, "BBCA")).unwrap().expect("ada");

    assert_eq!((d.symbol.as_str(), d.short_name.as_deref()), ("BBCA", Some("Bank Central Asia")));
    assert_eq!(d.aliases, ["BCA"]);
    assert_eq!(d.isin.as_deref(), Some("ID1000109507"));
    let s = d.sector.expect("sektor");
    assert_eq!((s.code.as_str(), s.name.as_deref()), ("IDXFINANCE", Some("Keuangan")));
    assert_eq!(d.sub_sector.as_deref(), Some("Bank"));
    assert_eq!((d.industry.as_deref(), d.sub_industry.as_deref()), (Some("Bank"), Some("Bank")));
    assert_eq!(d.underwriters, ["PT. Bahana Securities", "PT. Danareksa Sekuritas"]);
    assert_eq!((d.listing_board.as_deref(), d.listing_date.as_deref()), (Some("Utama"), Some("2000-05-31")));
    assert_eq!(d.address.city.as_deref(), Some("Jakarta Pusat"));
    assert_eq!(d.address.postal_code.as_deref(), Some("10310"));
    assert_eq!(d.emails, ["ir@bca.co.id"]);
    assert_eq!(d.website.as_deref(), Some("https://www.bca.co.id"));
    assert_eq!(d.verified_at.as_deref(), Some("2026-12-13"));
    // catalog apa adanya; indeks diturunkan (Bank & Day Trade bukan indeks)
    assert_eq!(d.catalog, ["Bank", "LQ45", "IHSG", "Day Trade"]);
    assert_eq!(d.indices, ["IHSG", "LQ45"]);
    assert_eq!(d.provider_symbols.len(), 1);
    assert_eq!((d.provider_symbols[0].provider.as_str(), d.provider_symbols[0].symbol.as_str()), ("yahoo", "BBCA.JK"));
    assert!(d.quote.is_none());
}

#[test]
fn catalog_labels_are_resolved_against_the_reference() {
    let conn = db();
    let d = query_detail(&conn, id_of(&conn, "BBCA")).unwrap().unwrap();
    let of = |tag: &str| -> Vec<(Option<String>, Option<String>)> {
        d.catalog_tags
            .iter()
            .filter(|t| t.tag == tag)
            .map(|t| (t.kind.clone(), t.name.clone()))
            .collect()
    };

    // "Bank" punya dua jenis di referensi -> dua entri (diurutkan menurut jenis)
    let bank: Vec<_> = of("Bank").into_iter().map(|(k, _)| k.unwrap()).collect();
    assert_eq!(bank, ["industry", "sub_sector"]);

    // metadata indeks: nama, tanggal peluncuran (ISO), deskripsi
    let ihsg = d.catalog_tags.iter().find(|t| t.tag == "IHSG").unwrap();
    assert_eq!(ihsg.kind.as_deref(), Some("index"));
    assert_eq!(ihsg.name.as_deref(), Some("Indeks Harga Saham Gabungan (IHSG)"));
    assert_eq!(ihsg.launched_at.as_deref(), Some("1983-04-01"));
    assert_eq!(ihsg.description.as_deref(), Some("Indeks gabungan"));

    // label yang belum diklasifikasikan tetap tampil, dengan kind = None
    let dt = d.catalog_tags.iter().find(|t| t.tag == "Day Trade").unwrap();
    assert!(dt.kind.is_none() && dt.name.is_none());

    // 4 label katalog -> Bank x2 + LQ45 + IHSG + Day Trade = 5 entri
    assert_eq!(d.catalog_tags.len(), 5);
}

#[test]
fn detail_includes_the_latest_quote_with_day_range() {
    let conn = db();
    let id = id_of(&conn, "BBCA");
    conn.execute(
        "INSERT INTO quotes_latest (asset_id, price, change_abs, change_pct, volume, is_delayed,
                                    as_of, source, day_high, day_low)
            VALUES (?1, 9050, 30, 0.33, 81234500, 1, '2026-12-10T08:49:50Z', 'yahoo', 9100, 8975)",
        [id],
    )
    .unwrap();

    let q = query_detail(&conn, id).unwrap().unwrap().quote.expect("kuotasi");
    assert_eq!((q.price, q.day_high, q.day_low), (9050.0, Some(9100.0), Some(8975.0)));
    assert!(q.is_delayed);
}

#[test]
fn missing_optional_fields_do_not_break_the_query() {
    let conn = db();
    let d = query_detail(&conn, id_of(&conn, "TLKM")).unwrap().expect("ada");
    assert!(d.short_name.is_none() && d.isin.is_none() && d.verified_at.is_none());
    assert!(d.aliases.is_empty() && d.emails.is_empty() && d.catalog.is_empty() && d.indices.is_empty());
    assert!(d.catalog_tags.is_empty() && d.underwriters.is_empty());
    assert!(d.industry.is_none() && d.sub_industry.is_none());
    assert!(d.provider_symbols.is_empty());
    assert!(d.address.street.is_none());
}

#[test]
fn unknown_id_and_non_stock_assets_are_not_found() {
    let conn = db();
    assert!(query_detail(&conn, 999_999).unwrap().is_none());
    
    // aset bertipe crypto tidak boleh muncul di halaman detail saham
    conn.execute(
        "INSERT INTO assets (asset_type, symbol, name, exchange_code, currency)
            VALUES ('crypto', 'BTC', 'Bitcoin', 'CRYPTO', 'USD')",
        [],
    )
    .unwrap();
    let btc: i64 = conn.query_row("SELECT id FROM assets WHERE symbol='BTC'", [], |r| r.get(0)).unwrap();
    assert!(query_detail(&conn, btc).unwrap().is_none());
}