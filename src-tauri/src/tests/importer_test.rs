// test untuk module importer -> src-tauri/src/importer
use rusqlite::Connection;

use crate::core::AppError;
use crate::importer::{
    import_catalog_tags_str,
    import_idx_stocks_str,
};

/// Referensi label untuk test (6 label).
const TAGS: &str = r#"{ "schema_version": 3, "tags": [
    {"tag": "IHSG", "kind": "index", "name": "IHSG (IDX Composite)"},
    {"tag": "LQ45", "kind": "index"},
    {"tag": "IDX30", "kind": "index"},
    {"tag": "Investor33", "kind": "index"},
    {"tag": "Bank", "kind": "sub_sector"},
    {"tag": "Day Trade", "kind": "feature"}
]}"#;

const SAMPLE: &str = r#"{
    "schema_version": 4,
    "total": 3,
    "stocks": [
    {
        "code": "BBCA", "name": "PT Bank Central Asia Tbk",
        "short_name": "Bank Central Asia", "aliases": ["BCA", " bca ", ""],
        "isin": "id1000109507",
        "industry": "Bank", "sub_industry": "Bank",
        "underwriter": ["PT. Bahana Securities", " pt. bahana securities ", ""],
        "verified_at": "2026-12-13",
        "emails": ["IR@BCA.co.id", " ir@bca.co.id ", ""],
        "catalog": ["Bank", "LQ45", "Bank", " ", "ihsg", "Day Trade", "Mystery Tag"],
        "exchange": "IDX", "currency": "IDR",
        "provider_symbols": { "yahoo": "BBCA.JK" },
        "sector": { "code": "IDXFINANCE", "name": "Keuangan" },
        "sub_sector": "Bank", "listing_board": "Utama", "listing_date": "2000-05-31",
        "address": {
        "street": "Menara BCA", "city": "Jakarta Pusat",
        "province": "DKI Jakarta", "postal_code": "10310", "country": "ID"
        },
        "website": "https://www.bca.co.id",
        "status": "active", "updated_at": "2026-12-05"
    },
    {
        "code": "BBRI", "name": "PT Bank Rakyat Indonesia (Persero) Tbk",
        "exchange": "IDX", "currency": "IDR",
        "provider_symbols": { "yahoo": "BBRI.JK" },
        "sector": { "code": "IDXFINANCE", "name": "Keuangan" },
        "sub_sector": "Bank", "listing_board": "Utama", "listing_date": "2003-11-10",
        "catalog": ["LQ45", "IDX30", "IHSG", "Investor33", "Mystery Tag"],
        "status": "active", "updated_at": "2026-12-05"
    },
    {
        "code": "XXXX", "name": "Record Rusak",
        "exchange": "IDX", "currency": "IDR", "status": "bogus"
    }
    ]
}"#;

/// Database baru yang sudah berisi referensi label (seperti saat app berjalan).
fn fresh_db() -> Connection {
    let mut conn = crate::db::open_in_memory().unwrap();
    import_catalog_tags_str(&mut conn, TAGS).unwrap();
    conn
}

fn count(conn: &Connection, table: &str) -> i64 {
    conn.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))
        .unwrap()
}

#[test]
fn imports_valid_records_and_reports_bad_ones() {
    let mut conn = fresh_db();
    let report = import_idx_stocks_str(&mut conn, SAMPLE).unwrap();

    assert_eq!(report.inserted, 2);
    assert_eq!(report.updated, 0);
    assert_eq!(report.failed.len(), 1);
    assert_eq!(report.failed[0].code, "XXXX");
    assert_eq!(report.warnings.len(), 1); // satu label tak dikenal, dilaporkan sekali

    // Record rusak tidak meninggalkan sisa di database.
    assert_eq!(count(&conn, "assets"), 2);
    assert_eq!(count(&conn, "stock_profiles"), 2);
    assert_eq!(count(&conn, "provider_symbols"), 2);
    assert_eq!(count(&conn, "asset_indices"), 2 + 4); // BBCA: IHSG, LQ45 | BBRI: IDX30, IHSG, INVESTOR33, LQ45
}

#[test]
fn is_idempotent() {
    let mut conn = fresh_db();
    import_idx_stocks_str(&mut conn, SAMPLE).unwrap();
    let second = import_idx_stocks_str(&mut conn, SAMPLE).unwrap();

    assert_eq!(second.inserted, 0);
    assert_eq!(second.updated, 2);
    assert_eq!(count(&conn, "assets"), 2);
    assert_eq!(count(&conn, "asset_indices"), 6);
}

#[test]
fn verified_at_follows_the_json() {
    let mut conn = fresh_db();
    import_idx_stocks_str(&mut conn, SAMPLE).unwrap();

    assert_eq!(one(&conn, "SELECT verified_at FROM assets WHERE symbol='BBCA'"), "2026-12-13");
    let unverified = |conn: &Connection| -> i64 {
        conn.query_row("SELECT COUNT(*) FROM assets WHERE verified_at IS NULL", [], |r| r.get(0))
            .unwrap()
    };
    assert_eq!(unverified(&conn), 1); // BBRI: tanpa verified_at = belum diverifikasi

    // JSON adalah sumber kebenaran: hapus verified_at dari JSON -> kembali belum diverifikasi.
    let stripped = SAMPLE.replace(r#""verified_at": "2026-12-13","#, "");
    import_idx_stocks_str(&mut conn, &stripped).unwrap();
    assert_eq!(unverified(&conn), 2);
}

#[test]
fn full_text_search_works_after_import() {
    let mut conn = fresh_db();
    import_idx_stocks_str(&mut conn, SAMPLE).unwrap();

    let hits: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM assets_fts WHERE assets_fts MATCH 'central'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(hits, 1);
}

fn one(conn: &Connection, sql: &str) -> String {
    conn.query_row(sql, [], |r| r.get(0)).unwrap()
}

#[test]
fn stores_short_name_aliases_and_isin() {
    let mut conn = fresh_db();
    import_idx_stocks_str(&mut conn, SAMPLE).unwrap();

    assert_eq!(
        one(&conn, "SELECT short_name FROM assets WHERE symbol='BBCA'"),
        "Bank Central Asia"
    );
    // dirapikan: trim, buang kosong, buang duplikat beda huruf
    assert_eq!(one(&conn, "SELECT aliases FROM assets WHERE symbol='BBCA'"), r#"["BCA"]"#);
    // dinormalisasi ke huruf kapital
    assert_eq!(one(&conn, "SELECT isin FROM assets WHERE symbol='BBCA'"), "ID1000109507");
    // saham tanpa field baru tetap valid
    assert_eq!(one(&conn, "SELECT aliases FROM assets WHERE symbol='BBRI'"), "[]");
}

#[test]
fn new_fields_are_searchable() {
    let mut conn = fresh_db();
    import_idx_stocks_str(&mut conn, SAMPLE).unwrap();

    let find = |q: &str| -> Vec<String> {
        let mut stmt = conn
            .prepare(
                "SELECT a.symbol FROM assets_fts f JOIN assets a ON a.id = f.rowid
                    WHERE assets_fts MATCH ?1",
            )
            .unwrap();
        stmt.query_map([q], |r| r.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    };
    assert_eq!(find("\"bca\"*"), vec!["BBCA"]); // alias
    assert_eq!(find("\"id1000109507\"*"), vec!["BBCA"]); // ISIN
    assert_eq!(find("\"asia\"*"), vec!["BBCA"]); // short_name / name
}

#[test]
fn removed_alias_is_no_longer_searchable() {
    let mut conn = fresh_db();
    import_idx_stocks_str(&mut conn, SAMPLE).unwrap();

    let changed = SAMPLE.replace(r#""aliases": ["BCA", " bca ", ""],"#, r#""aliases": ["Grup Djarum"],"#);
    import_idx_stocks_str(&mut conn, &changed).unwrap();

    let count = |q: &str| -> i64 {
        conn.query_row(
            "SELECT COUNT(*) FROM assets_fts WHERE assets_fts MATCH ?1",
            [q],
            |r| r.get(0),
        )
        .unwrap()
    };
    assert_eq!(count("aliases:\"bca\""), 0); // alias lama hilang dari indeks
    assert_eq!(count("\"djarum\"*"), 1); // alias baru ada
}

#[test]
fn rejects_malformed_isin_without_touching_other_records() {
    let mut conn = fresh_db();
    let bad = SAMPLE.replace("id1000109507", "BUKAN-ISIN");
    let report = import_idx_stocks_str(&mut conn, &bad).unwrap();

    let reasons: Vec<_> = report.failed.iter().map(|f| f.code.as_str()).collect();
    assert!(reasons.contains(&"BBCA"));
    assert_eq!(count(&conn, "assets"), 1); // hanya BBRI yang masuk
}

#[test]
fn duplicate_isin_fails_only_the_second_record() {
    let mut conn = fresh_db();
    let dup = SAMPLE.replace(
        r#""code": "BBRI", "name": "PT Bank Rakyat Indonesia (Persero) Tbk","#,
        r#""code": "BBRI", "name": "PT Bank Rakyat Indonesia (Persero) Tbk", "isin": "ID1000109507","#,
    );
    let report = import_idx_stocks_str(&mut conn, &dup).unwrap();

    assert_eq!(report.inserted, 1);
    assert!(report.failed.iter().any(|f| f.code == "BBRI"));
    assert_eq!(count(&conn, "assets"), 1);
}

#[test]
fn old_and_future_schema_versions_are_rejected() {
    let mut conn = fresh_db();
    for v in [3u32, 5] {
        let json = SAMPLE.replace("\"schema_version\": 4", &format!("\"schema_version\": {v}"));
        assert!(matches!(
            import_idx_stocks_str(&mut conn, &json),
            Err(AppError::UnsupportedVersion(x)) if x == v
        ));
    }
    assert_eq!(count(&conn, "assets"), 0);
}

#[test]
fn emails_and_catalog_are_normalized_and_stored() {
    let mut conn = fresh_db();
    import_idx_stocks_str(&mut conn, SAMPLE).unwrap();

    let profile = |sym: &str, col: &str| -> String {
        conn.query_row(
            &format!("SELECT sp.{col} FROM stock_profiles sp JOIN assets a ON a.id = sp.asset_id WHERE a.symbol = ?1"),
            [sym],
            |r| r.get(0),
        )
        .unwrap()
    };
    assert_eq!(profile("BBCA", "emails"), r#"["ir@bca.co.id"]"#); // huruf kecil, duplikat & kosong dibuang
    assert_eq!(profile("BBCA", "catalog"), r#"["Bank","LQ45","ihsg","Day Trade","Mystery Tag"]"#); // apa adanya, urutan asli, duplikat dibuang
    assert_eq!(profile("BBRI", "emails"), "[]");
    assert_eq!(profile("BBRI", "catalog"), r#"["LQ45","IDX30","IHSG","Investor33","Mystery Tag"]"#);
}

#[test]
fn rejects_bad_email_and_bad_verified_at_per_record() {
    let mut conn = fresh_db();
    let bad_email = SAMPLE.replace("IR@BCA.co.id", "bukan-email");
    let r = import_idx_stocks_str(&mut conn, &bad_email).unwrap();
    assert!(r.failed.iter().any(|f| f.code == "BBCA" && f.reason.contains("email")));
    assert_eq!(count(&conn, "assets"), 1);

    let mut conn = fresh_db();
    let bad_date = SAMPLE.replace("2026-12-13", "13-12-2026");
    let r = import_idx_stocks_str(&mut conn, &bad_date).unwrap();
    assert!(r.failed.iter().any(|f| f.code == "BBCA" && f.reason.contains("verified_at")));
}

fn members(conn: &Connection, sym: &str) -> Vec<String> {
    let mut stmt = conn
        .prepare(
            "SELECT ai.index_code FROM asset_indices ai JOIN assets a ON a.id = ai.asset_id
                WHERE a.symbol = ?1 ORDER BY 1",
        )
        .unwrap();
    stmt.query_map([sym], |r| r.get(0)).unwrap().collect::<Result<_, _>>().unwrap()
}

#[test]
fn index_memberships_are_derived_from_catalog_by_tag_kind() {
    let mut conn = fresh_db();
    import_idx_stocks_str(&mut conn, SAMPLE).unwrap();

    // "Bank" (sub-sektor), "Day Trade" (fitur) dan "Mystery Tag" (tak dikenal) bukan indeks;
    // "ihsg" cocok dengan IHSG walau beda huruf.
    assert_eq!(members(&conn, "BBCA"), ["IHSG", "LQ45"]);
    // Kode indeks dinormalisasi ke huruf besar: Investor33 -> INVESTOR33.
    assert_eq!(members(&conn, "BBRI"), ["IDX30", "IHSG", "INVESTOR33", "LQ45"]);
    // Nama tampilan dari referensi; tanpa nama dipakai kodenya.
    assert_eq!(one(&conn, "SELECT name FROM market_indices WHERE code='IHSG'"), "IHSG (IDX Composite)");
    assert_eq!(one(&conn, "SELECT name FROM market_indices WHERE code='LQ45'"), "LQ45");
}

#[test]
fn unknown_tags_are_warned_once_and_never_become_indices() {
    let mut conn = fresh_db();
    let report = import_idx_stocks_str(&mut conn, SAMPLE).unwrap();
    // "Mystery Tag" ada di dua saham, tetapi peringatannya hanya satu kali.
    assert_eq!(report.warnings.len(), 1);
    assert!(report.warnings[0].contains("Mystery Tag") && report.warnings[0].starts_with("1 label"));
    let n: i64 = conn
        .query_row("SELECT COUNT(*) FROM market_indices WHERE code LIKE 'MYSTERY%'", [], |r| r.get(0))
        .unwrap();
    assert_eq!(n, 0);
}

#[test]
fn changing_the_catalog_updates_memberships() {
    let mut conn = fresh_db();
    import_idx_stocks_str(&mut conn, SAMPLE).unwrap();
    assert_eq!(members(&conn, "BBCA"), ["IHSG", "LQ45"]);

    let changed = SAMPLE.replace(r#"["Bank", "LQ45", "Bank", " ","#, r#"["Bank", " ","#);
    import_idx_stocks_str(&mut conn, &changed).unwrap();
    assert_eq!(members(&conn, "BBCA"), ["IHSG"]); // LQ45 dihapus dari catalog -> keluar dari indeks
}

#[test]
fn without_a_reference_nothing_becomes_an_index() {
    let mut conn = crate::db::open_in_memory().unwrap(); // referensi belum diimpor
    let report = import_idx_stocks_str(&mut conn, SAMPLE).unwrap();
    assert_eq!(count(&conn, "asset_indices"), 0);
    assert!(report.warnings.iter().any(|w| w.contains("LQ45")));
}

#[test]
fn reference_import_is_all_or_nothing_and_replaces_everything() {
    let mut conn = fresh_db();
    assert_eq!(count(&conn, "catalog_tags"), 6);

    for bad in [
        r#"{"tags":[{"tag":"A","kind":"bogus"}]}"#,
        r#"{"tags":[{"tag":"A","kind":"index"},{"tag":"a","kind":"index"}]}"#, // pasangan (label, jenis) yang sama
        r#"{"tags":[{"tag":" ","kind":"index"}]}"#,
        r#"{"schema_version":4,"tags":[]}"#,
    ] {
        assert!(
            matches!(import_catalog_tags_str(&mut conn, bad), Err(AppError::InvalidReference(_))),
            "{bad}"
        );
    }
    assert_eq!(count(&conn, "catalog_tags"), 6); // semua penolakan tidak mengubah apa pun

    let n = import_catalog_tags_str(
        &mut conn,
        r#"{"schema_version":3,"tags":[{"tag":"Only","kind":"index"}]}"#,
    )
    .unwrap();
    assert_eq!(n.imported, 1);
    assert_eq!(count(&conn, "catalog_tags"), 1); // isi lama diganti seluruhnya
}

fn profile_col(conn: &Connection, sym: &str, col: &str) -> Option<String> {
    conn.query_row(
        &format!(
            "SELECT sp.{col} FROM stock_profiles sp JOIN assets a ON a.id = sp.asset_id
                WHERE a.symbol = ?1"
        ),
        [sym],
        |r| r.get(0),
    )
    .unwrap()
}

#[test]
fn stores_industry_sub_industry_and_normalized_underwriters() {
    let mut conn = fresh_db();
    import_idx_stocks_str(&mut conn, SAMPLE).unwrap();

    assert_eq!(profile_col(&conn, "BBCA", "industry").as_deref(), Some("Bank"));
    assert_eq!(profile_col(&conn, "BBCA", "sub_industry").as_deref(), Some("Bank"));
    // duplikat beda huruf & kosong dibuang; ejaan pertama dipertahankan
    assert_eq!(
        profile_col(&conn, "BBCA", "underwriters").as_deref(),
        Some(r#"["PT. Bahana Securities"]"#)
    );
    // saham tanpa field baru tetap valid
    assert_eq!(profile_col(&conn, "BBRI", "industry"), None);
    assert_eq!(profile_col(&conn, "BBRI", "underwriters").as_deref(), Some("[]"));
}

#[test]
fn one_label_may_have_several_kinds_and_is_an_index_if_any_kind_is_index() {
    let mut conn = crate::db::open_in_memory().unwrap();
    let tags = r#"{"schema_version":3,"tags":[
        {"tag":"Bank","kind":"sub_sector"},{"tag":"Bank","kind":"industry"},{"tag":"Bank","kind":"sub_industry"},
        {"tag":"LQ45","kind":"index"},
        {"tag":"Hybrid","kind":"sector"},{"tag":"hybrid","kind":"index"}]}"#;
    let r = import_catalog_tags_str(&mut conn, tags).unwrap();
    assert_eq!(r.imported, 6);
    // konflik (indeks sekaligus sektor) hanya peringatan, bukan error
    assert_eq!(r.warnings.len(), 1);
    assert!(r.warnings[0].to_lowercase().contains("hybrid"));

    let stock = r#"{"schema_version":4,"stocks":[{"code":"AAAA","name":"A","exchange":"IDX","currency":"IDR",
        "catalog":["Bank","LQ45","Hybrid"]}]}"#;
    let rep = import_idx_stocks_str(&mut conn, stock).unwrap();
    // "Bank" dikenal walau punya 3 jenis -> bukan label tak dikenal
    assert!(rep.failed.is_empty() && rep.warnings.is_empty(), "{:?}", rep);
    // hanya yang punya jenis `index` menjadi keanggotaan indeks
    assert_eq!(members(&conn, "AAAA"), ["HYBRID", "LQ45"]);
}

#[test]
fn launch_dates_are_converted_and_descriptions_stored() {
    let mut conn = crate::db::open_in_memory().unwrap();
    let json = r#"{"schema_version":3,"tags":[
        {"tag":"IHSG","kind":"index","name":"Indeks Harga Saham Gabungan (IHSG)",
        "tanggal peluncuran":"01-04-1983","description":"Indeks gabungan"},
        {"tag":"X","kind":"industry"}]}"#;
    import_catalog_tags_str(&mut conn, json).unwrap();

    let (launched, desc): (Option<String>, Option<String>) = conn
        .query_row(
            "SELECT launched_at, description FROM catalog_tags WHERE tag='IHSG'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(launched.as_deref(), Some("1983-04-01")); // DD-MM-YYYY -> ISO
    assert_eq!(desc.as_deref(), Some("Indeks gabungan"));
    let none: Option<String> = conn
        .query_row("SELECT launched_at FROM catalog_tags WHERE tag='X'", [], |r| r.get(0))
        .unwrap();
    assert!(none.is_none());

    for bad in ["31-02-2020", "29-02-2023", "2020-01-01", "1-1-2020", "00-01-2020", "15-13-2020", "ab-cd-efgh"] {
        let j = format!(r#"{{"tags":[{{"tag":"T","kind":"index","tanggal peluncuran":"{bad}"}}]}}"#);
        assert!(
            matches!(import_catalog_tags_str(&mut conn, &j), Err(AppError::InvalidReference(_))),
            "{bad} seharusnya ditolak"
        );
    }
    // tahun kabisat sah
    let leap = r#"{"tags":[{"tag":"T","kind":"index","tanggal peluncuran":"29-02-2024"}]}"#;
    assert!(import_catalog_tags_str(&mut conn, leap).is_ok());
}

#[test]
fn new_tag_kinds_are_accepted() {
    let mut conn = crate::db::open_in_memory().unwrap();
    let json = r#"{"tags":[{"tag":"A","kind":"industry"},{"tag":"B","kind":"sub_industry"}]}"#;
    assert_eq!(import_catalog_tags_str(&mut conn, json).unwrap().imported, 2);
}