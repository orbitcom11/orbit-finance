//! Entry point aplikasi Tauri v2.
//! Lokasi file: src-tauri/src/lib.rs  (main.rs cukup memanggil `orbit_finance_lib::run()`)
mod db;
mod core;
mod importer;
mod models;
mod commands;
mod providers;
mod services;

#[cfg(test)]
mod tests;

use std::sync::{Arc, Mutex};
use rusqlite::Connection;
use tauri::Manager;

/// Data awal ditanam langsung ke dalam binary saat kompilasi, jadi tidak bergantung pada lokasi resource saat dev maupun saat dibundel.
/// Path relatif terhadap file ini: src-tauri/resources/idx_stocks.json
const SEED_JSON: &str = include_str!("../resources/idx_stocks.json");

/// Klasifikasi label `catalog` (mana yang indeks, dst.). Harus diimpor SEBELUM saham.
/// Path relatif terhadap file ini: src-tauri/resources/idx_catalog_tags.json
const TAGS_JSON: &str = include_str!("../resources/idx_catalog_tags.json");

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let db_path = app.path().app_data_dir()?.join("orbit_finance.db");
            eprintln!("[db] database: {}", db_path.display());

            let mut conn = db::open(&db_path)?;
            sync_seed_data(&mut conn);
            
            app.manage(db::Db(Mutex::new(conn)));

            // Urutan = prioritas provider. 
            // Menambah sumber data baru cukup menambah satu baris di sini.
            app.manage(providers::Providers::new(vec![Arc::new(
                providers::YahooProvider::new(),
            )]));
            
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::stocks::list_stocks,
            commands::stocks::list_filters,
            commands::market::refresh_quotes,
            commands::market::sync_history,
            commands::market::get_history,
            commands::market::ensure_history,
            commands::market::list_providers,
            commands::detail::get_stock_detail,
        ])
        .run(tauri::generate_context!())
        .expect("gagal menjalankan Orbit Finance");
}

/// Sinkronkan database dengan data yang ikut di-bundle. 
/// Dijalankan di setiap start:
/// importer bersifat idempotent (upsert), jadi memperbarui `idx_stocks.json` cukup dengan membangun ulang app, tanpa perlu menghapus database.
/// Catatan: saham yang dihapus dari JSON tidak ikut dihapus dari database.
fn sync_seed_data(conn: &mut Connection) {

    // 1) Referensi label lebih dulu:  importer saham memakainya untuk menurunkan keanggotaan indeks.
    match importer::import_catalog_tags_str(conn, TAGS_JSON) {
        Ok(r) => {
            eprintln!("[seed] referensi label: {} entri", r.imported);
            for w in &r.warnings {
                eprintln!("[seed]   peringatan: {w}");
            }
        }
        Err(e) => eprintln!("[seed] referensi label gagal diimpor (indeks tidak akan terisi): {e}"),
    }

    // 2) Saham.
    match importer::import_idx_stocks_str(conn, SEED_JSON) {
        Ok(r) => {
            eprintln!(
                "[seed] sinkronisasi selesai: {} baru, {} diperbarui, {} gagal",
                r.inserted,
                r.updated,
                r.failed.len()
            );
            for f in &r.failed {
                eprintln!("[seed]   gagal {}: {}", f.code, f.reason);
            }
            for w in &r.warnings {
                eprintln!("[seed]   peringatan: {w}");
            }
        }
        Err(e) => eprintln!("[seed] sinkronisasi gagal: {e}"),
    }
}