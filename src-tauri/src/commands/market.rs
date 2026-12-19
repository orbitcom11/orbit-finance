//! Command Tauri untuk harga pasar.
//! Lokasi file: src-tauri/src/commands/market.rs
use tauri::State;

use crate::db::Db;
use crate::models::{
    RefreshReport,
    HistoryReport,
    BarRow,
    ProviderInfo,
    EnsureHistoryReport,
};
use crate::providers::{ 
    HistoryRange, 
    Providers
};
use crate::services::market::self;

/// Perbarui kuotasi untuk aset-aset tertentu (biasanya yang sedang terlihat di layar).
/// Kuotasi yang diambil kurang dari 60 detik lalu dilewati kecuali `force` = true.
#[tauri::command]
pub async fn refresh_quotes(
    db: State<'_, Db>,
    providers: State<'_, Providers>,
    asset_ids: Vec<i64>,
    force: Option<bool>,
) -> Result<RefreshReport, String> {
    market::refresh_quotes(&db, &providers, &asset_ids, force.unwrap_or(false)).await
}

/// Ambil riwayat harian + dividen + split dari provider lalu simpan.
/// `range`: "1mo", "6mo", "1y" (default), "5y", "max".
#[tauri::command]
pub async fn sync_history(
    db: State<'_, Db>,
    providers: State<'_, Providers>,
    asset_id: i64,
    range: Option<String>,
) -> Result<HistoryReport, String> {
    let range: HistoryRange = range.as_deref().unwrap_or("1y").parse()?;
    market::sync_history(&db, &providers, asset_id, range).await
}

/// Pastikan riwayat harga tersedia dan cukup segar (baru diambil pertama kali melalui panggilan api provider); dipanggil saat pertama kali halaman detail code stocks dibuka.
/// Langkah pertama kali: mengambil seluruh riwayat. 
/// Selanjutnya: cukup segarkan (refersh) data history sebulan terakhir, dan akan dilewati (next) apabila data baru saja diambil (kurang dari 10 menit) kecuali `force`.
#[tauri::command]
pub async fn ensure_history(
    db: State<'_, Db>,
    providers: State<'_, Providers>,
    asset_id: i64,
    force: Option<bool>,
) -> Result<EnsureHistoryReport, String> {
    market::ensure_history(&db, &providers, asset_id, force.unwrap_or(false)).await
}

/// Membaca riwayat yang sudah tersimpan (tanpa jaringan). 
/// Urutannya dari lama ke baru.
#[tauri::command]
pub fn get_history(
    db: State<'_, Db>,
    asset_id: i64,
    limit: Option<u32>,
) -> Result<Vec<BarRow>, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    market::read_history(&conn, asset_id, limit.unwrap_or(365).clamp(1, 5000))
        .map_err(|e| e.to_string())
}

/// Daftar provider yang aktif beserta kemampuannya (untuk menentukan panel apa yang tampil di UI).
#[tauri::command]
pub fn list_providers(providers: State<'_, Providers>) -> Vec<ProviderInfo> {
    providers
        .iter()
        .map(|p| ProviderInfo { id: p.id(), name: p.display_name(), capabilities: p.capabilities() })
        .collect()
}