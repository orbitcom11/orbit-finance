//! Importer `idx_stocks.json` -> SQLite (format data v3).
//!
//! Lokasi file: `src-tauri/src/importer/mod.rs`
//!
//! Sifat penting:
//! - Idempotent: aman dijalankan berulang (upsert), data tidak dobel.
//! 
//! - Per-record savepoint: 
//!   satu record rusak tidak menggagalkan seluruh impor.
//! 
//! - Model verifikasi tunggal: 
//!   Sebuah saham terverifikasi jika dan hanya jika `verified_at` terisi. JSON adalah sumber kebenaran, jadi menghapus `verified_at` dari JSON juga membuat saham itu kembali "belum diverifikasi".
//! 
//! - Field profil (termasuk `short_name`, `aliases`, `isin`) mengikuti JSON: 
//!   nilai di JSON menimpa database, dan field yang dihapus dari JSON ikut kosong.
//! 
//! - Keanggotaan indeks TIDAK ditulis per saham: 
//!   ia diturunkan dari `catalog` dengan mencocokkan tiap label ke tabel `catalog_tags` (diisi dari idx_catalog_tags.json, lewat `import_catalog_tags_str`, yang harus dijalankan lebih dulu). Hanya label berjenis `index` yang menjadi keanggotaan indeks; label yang belum terdaftar disimpan di `catalog` tetapi tidak dianggap indeks, dan dilaporkan sebagai peringatan.
//! 
//! - Field yang belum dikenal importer (mis. `delisting_date`, `sources`) diabaikan dengan aman.
mod stocks;
mod tags;
mod validate;

pub use stocks::import_idx_stocks_str;
pub use tags::import_catalog_tags_str;
pub use validate::{
    is_email,
    is_isin,
    is_iso_date
};