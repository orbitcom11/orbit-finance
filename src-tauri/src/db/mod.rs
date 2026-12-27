//! Koneksi SQLite + migrasi berversi.
//! Lokasi file: src-tauri/src/db/mod.rs
use std::path::Path;
use std::sync::Mutex;
use rusqlite::Connection;

/// State yang di-share ke semua Tauri command.
pub struct Db(pub Mutex<Connection>);

/// Daftar migrasi secara berurutan. 
/// Untuk menambah migrasi baru: buat file `NNN_nama.sql` di `src-tauri/migrations/` lalu tambahkan satu baris di sini.
/// Migrasi yang sudah dirilis TIDAK dapat diedit; solusinya adalah membuat migrasi baru.
pub const MIGRATIONS: &[(i64, &str)] = &[
    (1, include_str!("../../migrations/001_init.sql")),
    (2, include_str!("../../migrations/002_asset_search_fields.sql")),
    (3, include_str!("../../migrations/003_emails_catalog.sql")),
    (4, include_str!("../../migrations/004_catalog_tags.sql")),
    (5, include_str!("../..//migrations/005_schema_v4_industry_underwriter_tag_meta.sql")),
    (6, include_str!("../..//migrations/006_corporate_actions_v2.sql")),
];

pub fn open(path: &Path) -> rusqlite::Result<Connection> {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let mut conn = Connection::open(path)?;
    conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL;")?; // PRAGMA ini berlaku per koneksi, jadi harus dijalankan setiap kali dibuka.
    migrate(&mut conn)?;
    Ok(conn)
}

/// Database in-memory dengan semua migrasi yang terpasang (untuk test).
#[cfg(test)]
pub fn open_in_memory() -> rusqlite::Result<Connection> {
    let mut conn = Connection::open_in_memory()?;
    conn.execute_batch("PRAGMA foreign_keys = ON;")?;
    migrate(&mut conn)?;
    Ok(conn)
}

/// Menjalankan semua migrasi yang versinya lebih tinggi dari yang tercatat.
/// Tiap migrasi berjalan dalam satu transaksi: gagal di tengah = tidak ada perubahan setengah jadi.
pub fn migrate(conn: &mut Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
             version    INTEGER PRIMARY KEY,
             applied_at TEXT NOT NULL DEFAULT (datetime('now'))
         );",
    )?;

    let current: i64 = conn.query_row(
        "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
        [],
        |r| r.get(0),
    )?;

    for (version, sql) in MIGRATIONS.iter().filter(|(v, _)| *v > current) {
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        tx.execute(
            "INSERT OR IGNORE INTO schema_migrations (version) VALUES (?1)",
            [version],
        )?;
        tx.commit()?;
        eprintln!("[db] migrasi {version} diterapkan");
    }
    Ok(())
}