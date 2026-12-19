use std::collections::{
    HashMap, 
    HashSet,
};
use rusqlite::{
    params, 
    Connection,
};
use serde::Deserialize;

use super::validate::clean;

use crate::core::AppError;
use crate::models::{
    SUPPORTED_TAGS_VERSION,
    TAG_KINDS,
};

// ---------------------------------------------------------------
// Referensi label katalog (idx_catalog_tags.json)
// ---------------------------------------------------------------
#[derive(Debug, Deserialize)]
struct TagFile {
    schema_version: Option<u32>,
    tags: Vec<TagRecord>,
}

#[derive(Debug, Deserialize)]
struct TagRecord {
    tag: String,
    kind: String,
    name: Option<String>,

    #[serde(rename = "tanggal peluncuran")]
    launch_date: Option<String>, /// Format DD-MM-YYYY di JSON; disimpan sebagai YYYY-MM-DD.

    description: Option<String>,
}

#[derive(Debug, Clone)]
pub(super) struct TagInfo {
    pub(super) kind: String,
    pub(super) name: Option<String>,
}

/// Kunci = label dalam huruf besar (pencocokan tidak membedakan huruf).
/// Satu label dapat punya beberapa entri dengan jenis berbeda (misalnya "Bank" = sub-sektor, industri, sub-industri).
pub(super) type TagMap = HashMap<String, Vec<TagInfo>>;

pub(super) fn load_tags(conn: &Connection) -> rusqlite::Result<TagMap> {
    let mut stmt = conn.prepare("SELECT tag, kind, name FROM catalog_tags")?;
    let rows = stmt.query_map([], |r| {
        Ok((r.get::<_, String>(0)?, TagInfo { kind: r.get(1)?, name: r.get(2)? }))
    })?;
    let mut map: TagMap = HashMap::new();
    for row in rows {
        let (tag, info) = row?;
        map.entry(tag.to_uppercase()).or_default().push(info);
    }

    Ok(map)
}

/// Hasil impor referensi label.
#[derive(Debug, Default)]
pub struct TagImportReport {
    pub imported: usize, /// Jumlah entri (pasangan label + jenis).
    pub warnings: Vec<String>,
}

/// Isi tabel `catalog_tags` dari idx_catalog_tags.json. 
/// Semua-atau-tidak-sama-sekali:
/// file divalidasi penuh dulu, lalu isi lama diganti seluruhnya (JSON = sumber kebenaran).
///
/// Keunikan berdasarkan pasangan (label, jenis), tanpa membedakan huruf besar/kecil. 
/// Label yang sama dengan jenis berbeda diperbolehkan, karena hierarki IDX memakai teks yang sama di beberapa tingkat. 
/// Label yang terdaftar sebagai `index` sekaligus jenis lain diterima dan diperlakukan sebagai indeks, tetapi dilaporkan sebagai peringatan.
pub fn import_catalog_tags_str(
    conn: &mut Connection,
    json: &str,
) -> Result<TagImportReport, AppError> {
    let file: TagFile = serde_json::from_str(json)?;
    if let Some(v) = file.schema_version {
        if v != SUPPORTED_TAGS_VERSION {
            return Err(AppError::InvalidReference(format!(
                "schema_version {v} tidak didukung (mendukung versi {SUPPORTED_TAGS_VERSION})"
            )));
        }
    }

    let mut seen: HashSet<(String, &str)> = HashSet::new();
    let mut kinds_by_tag: std::collections::BTreeMap<String, (String, Vec<&str>)> = Default::default();
    let mut rows: Vec<(&str, &str, Option<&str>, Option<String>, Option<&str>)> = Vec::new();

    for t in &file.tags {
        let tag = t.tag.trim();
        if tag.is_empty() {
            return Err(AppError::InvalidReference("ada label yang kosong".into()));
        }
        if !TAG_KINDS.contains(&t.kind.as_str()) {
            return Err(AppError::InvalidReference(format!(
                "jenis '{}' tidak dikenal untuk label '{tag}' (pilihan: {})",
                t.kind,
                TAG_KINDS.join(", ")
            )));
        }
        if !seen.insert((tag.to_uppercase(), t.kind.as_str())) {
            return Err(AppError::InvalidReference(format!(
                "label '{tag}' terdaftar dua kali dengan jenis '{}' (tanpa membedakan huruf besar/kecil)",
                t.kind
            )));
        }
        let launched = match clean(&t.launch_date) {
            None => None,
            Some(d) => Some(launch_date_to_iso(d).ok_or_else(|| {
                AppError::InvalidReference(format!(
                    "tanggal peluncuran '{d}' pada label '{tag}' bukan tanggal DD-MM-YYYY yang valid"
                ))
            })?),
        };
        kinds_by_tag
            .entry(tag.to_uppercase())
            .or_insert_with(|| (tag.to_string(), Vec::new()))
            .1
            .push(t.kind.as_str());
        rows.push((tag, t.kind.as_str(), clean(&t.name), launched, clean(&t.description)));
    }

    let mut warnings = Vec::new();
    for (display, kinds) in kinds_by_tag.values() {
        if kinds.contains(&"index") && kinds.iter().any(|k| *k != "index") {
            warnings.push(format!(
                "label '{display}' terdaftar sebagai indeks sekaligus jenis lain ({}); diperlakukan sebagai indeks",
                kinds.join(", ")
            ));
        }
    }

    let tx = conn.transaction()?;
    tx.execute("DELETE FROM catalog_tags", [])?;
    {
        let mut stmt = tx.prepare(
            "INSERT INTO catalog_tags (tag, kind, name, launched_at, description)
             VALUES (?1, ?2, ?3, ?4, ?5)",
        )?;
        for (tag, kind, name, launched, description) in &rows {
            stmt.execute(params![tag, kind, name, launched, description])?;
        }
    }
    tx.commit()?;
    Ok(TagImportReport { imported: rows.len(), warnings })
}

/// "DD-MM-YYYY" -> "YYYY-MM-DD". 
/// None jika bukan tanggal kalender yang valid.
fn launch_date_to_iso(s: &str) -> Option<String> {
    let b = s.as_bytes();
    if b.len() != 10 || b[2] != b'-' || b[5] != b'-' {
        return None;
    }
    if !b.iter().enumerate().all(|(i, c)| i == 2 || i == 5 || c.is_ascii_digit()) {
        return None;
    }
    let day: u32 = s[0..2].parse().ok()?;
    let month: u32 = s[3..5].parse().ok()?;
    let year: i32 = s[6..10].parse().ok()?;
    if !(1..=12).contains(&month) || day == 0 || day > days_in_month(year, month) {
        return None;
    }
    Some(format!("{year:04}-{month:02}-{day:02}"))
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        _ => 0,
    }
}