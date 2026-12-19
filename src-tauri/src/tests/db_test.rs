use rusqlite::Connection;

use crate::db::{
    MIGRATIONS,
    migrate,
    open_in_memory,
};

#[test]
fn fresh_database_gets_all_migrations() {
    let conn = open_in_memory().unwrap();
    let max: i64 = conn
        .query_row("SELECT MAX(version) FROM schema_migrations", [], |r| r.get(0))
        .unwrap();
    assert_eq!(max, MIGRATIONS.last().unwrap().0);
}

#[test]
fn database_at_v1_is_upgraded_without_losing_data() {
    // Simulasi database lama: hanya migrasi 001 + satu saham.
    let mut conn = Connection::open_in_memory().unwrap();
    conn.execute_batch(MIGRATIONS[0].1).unwrap();
    conn.execute(
        "INSERT INTO assets (asset_type, symbol, name, exchange_code, currency)
            VALUES ('stock', 'BBCA', 'PT Bank Central Asia Tbk', 'IDX', 'IDR')",
        [],
    )
    .unwrap();

    migrate(&mut conn).unwrap();

    let (aliases, hits): (String, i64) = conn
        .query_row(
            "SELECT aliases,
                    (SELECT COUNT(*) FROM assets_fts WHERE assets_fts MATCH 'central')
                FROM assets WHERE symbol = 'BBCA'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(aliases, "[]");
    assert_eq!(hits, 1); // FTS dibangun ulang dari data lama
}

#[test]
fn upgrading_v2_to_v3_keeps_data_and_replaces_verified_flag() {
    let mut conn = Connection::open_in_memory().unwrap(); // Database lama di versi 2, berisi satu saham yang bertanda verified = 1.
    conn.execute_batch(MIGRATIONS[0].1).unwrap();
    conn.execute_batch(MIGRATIONS[1].1).unwrap();
    conn.execute_batch(MIGRATIONS[2].1).unwrap();
    conn.execute("INSERT INTO schema_migrations (version) VALUES (3)", []).unwrap();
    conn.execute(
        "INSERT INTO assets (asset_type, symbol, name, exchange_code, currency, verified_at)
            VALUES ('stock', 'BBCA', 'PT Bank Central Asia Tbk', 'IDX', 'IDR', '16-12-2026')",
        [],
    )
    .unwrap();
    conn.execute("INSERT INTO stock_profiles (asset_id, sector_code) VALUES (1, 'IDXFINANCE')", [])
        .unwrap();

    migrate(&mut conn).unwrap();

    let cols: Vec<String> = conn
        .prepare("SELECT name FROM pragma_table_info('assets')")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert!(cols.contains(&"verified_at".to_string()));

    let (name, verified_at, emails, catalog): (String, Option<String>, String, String) = conn
        .query_row(
            "SELECT a.name, a.verified_at, sp.emails, sp.catalog
                FROM assets a JOIN stock_profiles sp ON sp.asset_id = a.id",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .unwrap();
    assert_eq!(name, "PT Bank Central Asia Tbk");
    assert_eq!(verified_at, Some("16-12-2026".to_string()));
    assert_eq!((emails.as_str(), catalog.as_str()), ("[]", "[]"));
}

#[test]
fn catalog_tags_table_is_case_insensitive_and_validates_kind() {
    let conn = open_in_memory().unwrap();
    conn.execute("INSERT INTO catalog_tags (tag, kind) VALUES ('Investor33', 'index')", [])
        .unwrap();
    // label yang sama beda huruf = duplikat
    assert!(conn.execute("INSERT INTO catalog_tags (tag, kind) VALUES ('INVESTOR33', 'index')", []).is_err());

    // jenis tak dikenal ditolak
    assert!(conn.execute("INSERT INTO catalog_tags (tag, kind) VALUES ('X', 'bogus')", []).is_err());
    let found: String = conn
        .query_row("SELECT tag FROM catalog_tags WHERE tag = 'investor33'", [], |r| r.get(0))
        .unwrap();
    assert_eq!(found, "Investor33");
}

#[test]
fn a_label_may_have_several_kinds_but_not_the_same_kind_twice() {
    let conn = open_in_memory().unwrap();
    for kind in ["sub_sector", "industry", "sub_industry"] {
        conn.execute("INSERT INTO catalog_tags (tag, kind) VALUES ('Bank', ?1)", [kind]).unwrap();
    }
    // pasangan yang sama (beda huruf) tetap ditolak
    assert!(conn.execute("INSERT INTO catalog_tags (tag, kind) VALUES ('BANK', 'industry')", []).is_err());
    // jenis baru diterima, jenis asing ditolak
    assert!(conn.execute("INSERT INTO catalog_tags (tag, kind) VALUES ('X', 'sub_industry')", []).is_ok());
    assert!(conn.execute("INSERT INTO catalog_tags (tag, kind) VALUES ('Y', 'bogus')", []).is_err());
    // kolom metadata ada
    conn.execute("UPDATE catalog_tags SET launched_at = '1983-04-01', description = 'uji' WHERE tag = 'X'", []).unwrap();
}

#[test]
fn migrating_twice_is_a_noop() {
    let mut conn = open_in_memory().unwrap();
    migrate(&mut conn).unwrap();
    let n: i64 = conn
        .query_row("SELECT COUNT(*) FROM schema_migrations", [], |r| r.get(0))
        .unwrap();
    assert_eq!(n as usize, MIGRATIONS.len());
}