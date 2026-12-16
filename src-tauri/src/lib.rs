//! Entry point aplikasi Tauri v2.
//! Lokasi file: src-tauri/src/lib.rs  (main.rs cukup memanggil `orbit_finance_lib::run()`)
mod db;
mod core;

#[cfg(test)]
mod tests;

use std::sync::Mutex;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let db_path = app.path().app_data_dir()?.join("orbit_finance.db");
            eprintln!("[db] database: {}", db_path.display());

            let conn = db::open(&db_path)?;
            app.manage(db::Db(Mutex::new(conn)));
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("gagal menjalankan Orbit Finance");
}