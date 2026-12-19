use std::{
    fs,
    path::Path,
    collections::{
        BTreeSet,
        HashMap,
    },
};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

use crate::core::{
    invalid,
    AppError,
    RecordError,
};

use super::tags::{
    load_tags, 
    TagMap,
};
use super::validate::{
    clean,
    clean_catalog,
    is_isin,
    is_iso_date,
    normalize_aliases,
    normalize_catalog,
    normalize_emails,
    normalize_underwriters,
};

// ---------------------------------------------------------------
// Model JSON (sesuai format idx_stocks.json)
// ---------------------------------------------------------------
#[derive(Debug, Deserialize)]
struct StockFile {
    schema_version: Option<u32>,
    total: Option<usize>,
    stocks: Vec<StockRecord>,
}

#[derive(Debug, Deserialize)]
struct StockRecord {
    code: String,
    name: String,
    short_name: Option<String>,

    #[serde(default)]
    aliases: Vec<String>,

    isin: Option<String>,
    exchange: String,
    currency: String,

    #[serde(default)]
    provider_symbols: HashMap<String, String>,

    sector: Option<Sector>,
    sub_sector: Option<String>,
    industry: Option<String>,
    sub_industry: Option<String>,

    #[serde(default)]
    underwriter: Vec<String>,

    listing_board: Option<String>,
    listing_date: Option<String>,
    address: Option<Address>,

    #[serde(default)]
    emails: Vec<String>,
    website: Option<String>,

    #[serde(default)]
    catalog: Vec<String>,

    #[serde(default = "default_status")]
    status: String,

    verified_at: Option<String>,
    updated_at: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Sector {
    code: Option<String>,
    name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Address {
    street: Option<String>,
    city: Option<String>,
    province: Option<String>,
    postal_code: Option<String>,
    country: Option<String>,
}

fn default_status() -> String {
    "active".to_string()
}

// ---------------------------------------------------------------
// Laporan hasil (Serialize agar dapat dikirim ke frontend Tauri)
// ---------------------------------------------------------------
#[derive(Debug, Default, Serialize)]
pub struct ImportReport {
    pub inserted: usize,
    pub updated: usize,
    pub failed: Vec<FailedRecord>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct FailedRecord {
    pub code: String,
    pub reason: String,
}

enum Outcome {
    Inserted,
    Updated,
}

// ---------------------------------------------------------------
// API publik
// ---------------------------------------------------------------
const SUPPORTED_SCHEMA_VERSION: u32 = 4; /// Versi format idx_stocks.json yang dijalankan oleh importer ini.

/// Impor dari file JSON di disk.
fn import_idx_stocks_file(
    conn: &mut Connection,
    path: &Path,
) -> Result<ImportReport, AppError> {
    let json = fs::read_to_string(path)?;
    import_idx_stocks_str(conn, &json)
}

/// Impor dari string JSON (berguna untuk test dan resource yang di-bundle).
pub fn import_idx_stocks_str(
    conn: &mut Connection,
    json: &str,
) -> Result<ImportReport, AppError> {
    let file: StockFile = serde_json::from_str(json)?;
    if let Some(v) = file.schema_version {
        if v != SUPPORTED_SCHEMA_VERSION {
            return Err(AppError::UnsupportedVersion(v));
        }
    }
    let mut report = ImportReport::default();

    if let Some(total) = file.total {
        if total != file.stocks.len() {
            report.warnings.push(format!(
                "field `total` = {total}, tetapi jumlah record sebenarnya {}",
                file.stocks.len()
            ));
        }
    }

    let tags = load_tags(conn)?;
    let mut unknown_tags: BTreeSet<String> = BTreeSet::new();

    let mut tx = conn.transaction()?;

    for rec in &file.stocks {
        let sp = tx.savepoint()?; // Satu savepoint per record: kalau gagal, hanya record ini yang akan di-rollback.
        match apply(&sp, rec, &tags, &mut unknown_tags) {
            Ok(outcome) => {
                sp.commit()?;
                match outcome {
                    Outcome::Inserted => report.inserted += 1,
                    Outcome::Updated => report.updated += 1,
                }
            }
            Err(err) => {
                // `sp` di-drop di akhir iterasi -> otomatis rollback.
                report.failed.push(FailedRecord {
                    code: rec.code.trim().to_uppercase(),
                    reason: err.to_string(),
                });
            }
        }
    }

    tx.commit()?;

    if !unknown_tags.is_empty() {
        report.warnings.push(format!(
            "{} label catalog belum diklasifikasikan di idx_catalog_tags.json (disimpan, tetapi tidak dianggap indeks): {}",
            unknown_tags.len(),
            unknown_tags.into_iter().collect::<Vec<_>>().join(", ")
        ));
    }
    Ok(report)
}

// ---------------------------------------------------------------
// Logika per record
// ---------------------------------------------------------------
fn apply(
    conn: &Connection,
    rec: &StockRecord,
    tags: &TagMap,
    unknown_tags: &mut BTreeSet<String>,
) -> Result<Outcome, RecordError> {
    // --- Normalisasi & validasi ---------------------------------
    let code = rec.code.trim().to_uppercase();
    let name = rec.name.trim();
    let exchange = rec.exchange.trim().to_uppercase();
    let currency = rec.currency.trim().to_uppercase();
    let status = rec.status.trim().to_lowercase();

    if code.is_empty() {
        return Err(invalid("kode saham kosong"));
    }
    if name.is_empty() {
        return Err(invalid("nama kosong"));
    }
    if currency.is_empty() {
        return Err(invalid("mata uang kosong"));
    }
    if !matches!(status.as_str(), "active" | "suspended" | "delisted") {
        return Err(invalid(format!("status tidak dikenal: '{status}'")));
    }

    let listing_date = clean(&rec.listing_date);
    if let Some(d) = listing_date {
        if !is_iso_date(d) {
            return Err(invalid(format!(
                "listing_date bukan format YYYY-MM-DD: '{d}'"
            )));
        }
    }

    let isin = clean(&rec.isin).map(str::to_uppercase);
    if let Some(i) = &isin {
        if !is_isin(i) {
            return Err(invalid(format!("ISIN tidak valid: '{i}'")));
        }
    }
    let short_name = clean(&rec.short_name);
    let underwriters_json = normalize_underwriters(&rec.underwriter)?;
    let aliases_json = normalize_aliases(&rec.aliases)?;
    let emails_json = normalize_emails(&rec.emails)?;
    let catalog_json = normalize_catalog(&rec.catalog)?;

    let verified_at = clean(&rec.verified_at);
    if let Some(d) = verified_at {
        if !is_iso_date(d) {
            return Err(invalid(format!("verified_at bukan format YYYY-MM-DD: '{d}'")));
        }
    }

    let exchange_exists: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM exchanges WHERE code = ?1)",
        params![exchange],
        |r| r.get(0),
    )?;
    if !exchange_exists {
        return Err(invalid(format!(
            "bursa '{exchange}' belum ada di tabel exchanges"
        )));
    }

    // --- Cek apakah aset sudah ada (untuk laporan insert vs update) ---
    let already_exists: bool = conn.query_row(
        "SELECT EXISTS(
             SELECT 1 FROM assets
             WHERE asset_type = 'stock' AND exchange_code = ?1 AND symbol = ?2
         )",
        params![exchange, code],
        |r| r.get(0),
    )?;

    // --- 1. assets (upsert) -------------------------------------
    // `verified_at` mengikuti JSON (sumber kebenaran tunggal untuk verifikasi).
    let asset_id: i64 = conn.query_row(
        "INSERT INTO assets
             (asset_type, symbol, name, short_name, aliases, isin,
              exchange_code, currency, status, verified_at, updated_at)
         VALUES
             ('stock', ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, COALESCE(?10, datetime('now')))
         ON CONFLICT (asset_type, exchange_code, symbol) DO UPDATE SET
             name       = excluded.name,
             short_name = excluded.short_name,
             aliases    = excluded.aliases,
             isin       = excluded.isin,
             currency   = excluded.currency,
             status     = excluded.status,
             verified_at = excluded.verified_at,
             updated_at = excluded.updated_at
         RETURNING id",
        params![
            code,
            name,
            short_name,
            aliases_json,
            isin,
            exchange,
            currency,
            status,
            verified_at,
            clean(&rec.updated_at),
        ],
        |r| r.get(0),
    )?;

    // --- 2. stock_profiles (upsert) -----------------------------
    let sector = rec.sector.as_ref();
    let addr = rec.address.as_ref();

    conn.execute(
        "INSERT INTO stock_profiles
             (asset_id, sector_code, sector_name, sub_sector, listing_board, listing_date,
              website, street, city, province, postal_code, country, emails, catalog,
              industry, sub_industry, underwriters)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)
         ON CONFLICT (asset_id) DO UPDATE SET
             sector_code   = excluded.sector_code,
             sector_name   = excluded.sector_name,
             sub_sector    = excluded.sub_sector,
             listing_board = excluded.listing_board,
             listing_date  = excluded.listing_date,
             website       = excluded.website,
             street        = excluded.street,
             city          = excluded.city,
             province      = excluded.province,
             postal_code   = excluded.postal_code,
             country       = excluded.country,
             emails        = excluded.emails,
             catalog       = excluded.catalog,
             industry      = excluded.industry,
             sub_industry  = excluded.sub_industry,
             underwriters  = excluded.underwriters",
        params![
            asset_id,
            sector.and_then(|s| clean(&s.code)),
            sector.and_then(|s| clean(&s.name)),
            clean(&rec.sub_sector),
            clean(&rec.listing_board),
            listing_date,
            clean(&rec.website),
            addr.and_then(|a| clean(&a.street)),
            addr.and_then(|a| clean(&a.city)),
            addr.and_then(|a| clean(&a.province)),
            addr.and_then(|a| clean(&a.postal_code)),
            addr.and_then(|a| clean(&a.country)),
            emails_json,
            catalog_json,
            clean(&rec.industry),
            clean(&rec.sub_industry),
            underwriters_json,
        ],
    )?;

    // --- 3. provider_symbols (upsert per provider) --------------
    for (provider, symbol) in &rec.provider_symbols {
        let provider = provider.trim().to_lowercase();
        let symbol = symbol.trim();
        if provider.is_empty() || symbol.is_empty() {
            continue;
        }
        conn.execute(
            "INSERT INTO provider_symbols (asset_id, provider, symbol)
             VALUES (?1, ?2, ?3)
             ON CONFLICT (asset_id, provider) DO UPDATE SET symbol = excluded.symbol",
            params![asset_id, provider, symbol],
        )?;
    }

    // --- 4. asset_indices: diturunkan dari `catalog` lewat tabel referensi --
    // Sinkron penuh: keanggotaan lama dihapus, lalu dihitung ulang dari catalog.
    conn.execute(
        "DELETE FROM asset_indices WHERE asset_id = ?1",
        params![asset_id],
    )?;
    for tag in clean_catalog(&rec.catalog) {
        match tags.get(&tag.to_uppercase()) {
            // Satu label boleh punya beberapa jenis; ia indeks bila salah satunya `index`.
            Some(infos) => {
                if let Some(idx) = infos.iter().find(|i| i.kind == "index") {
                    // Kode indeks selalu huruf besar ("Investor33" -> "INVESTOR33").
                    let code = tag.to_uppercase();
                    let name = idx.name.clone().unwrap_or_else(|| code.clone());
                    conn.execute(
                        "INSERT INTO market_indices (code, name, exchange_code)
                         VALUES (?1, ?2, ?3)
                         ON CONFLICT (code) DO UPDATE SET name = excluded.name",
                        params![code, name, exchange],
                    )?;
                    conn.execute(
                        "INSERT OR IGNORE INTO asset_indices (asset_id, index_code) VALUES (?1, ?2)",
                        params![asset_id, code],
                    )?;
                }
                // selain itu (sektor, papan, sub-sektor, industri, fitur): bukan keanggotaan indeks
            }
            None => {
                unknown_tags.insert(tag.to_string());
            }
        }
    }

    Ok(if already_exists {
        Outcome::Updated
    } else {
        Outcome::Inserted
    })
}