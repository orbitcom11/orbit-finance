use std::collections::{
    HashMap, 
    HashSet,
};
use rusqlite::{
    params, 
    Connection,
};
use serde::Deserialize;

use crate::core::error::AppError;

use super::validate::clean;

// ---------------------------------------------------------------
// Referensi label katalog (idx_catalog_tags.json)
// ---------------------------------------------------------------
const SUPPORTED_TAGS_VERSION: u32 = 2;
const TAG_KINDS: [&str; 6] = ["index", "sector", "board", "sub_sector", "feature", "other"];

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
}

#[derive(Debug, Clone)]
pub(super) struct TagInfo {
    pub(super) kind: String,
    pub(super) name: Option<String>,
}

/// Kunci = label dalam huruf besar (pencocokan tidak membedakan huruf).
pub(super) type TagMap = HashMap<String, TagInfo>;

pub(super) fn load_tags(conn: &Connection) -> rusqlite::Result<TagMap> {
    let mut stmt = conn.prepare("SELECT tag, kind, name FROM catalog_tags")?;
    let rows = stmt.query_map([], |r| {
        Ok((r.get::<_, String>(0)?, TagInfo { kind: r.get(1)?, name: r.get(2)? }))
    })?;
    let mut map = HashMap::new();
    for row in rows {
        let (tag, info) = row?;
        map.insert(tag.to_uppercase(), info);
    }
    Ok(map)
}

/// Isi tabel `catalog_tags` dari idx_catalog_tags.json. 
/// Semua-atau-tidak-sama-sekali: file divalidasi penuh dulu, lalu isi lama diganti seluruhnya (JSON = sumber kebenaran).
/// Mengembalikan jumlah label.
pub fn import_catalog_tags_str(conn: &mut Connection, json: &str) -> Result<usize, AppError> {
    let file: TagFile = serde_json::from_str(json)?;
    if let Some(v) = file.schema_version {
        if v != SUPPORTED_TAGS_VERSION {
            return Err(AppError::InvalidReference(format!(
                "schema_version {v} tidak didukung (mendukung versi {SUPPORTED_TAGS_VERSION})"
            )));
        }
    }

    // Daftar kosong ditolak agar isi `catalog_tags` tidak terhapus seluruhnya.
    if file.tags.is_empty() {
        return Err(AppError::InvalidReference("daftar label kosong".into()));
    }

    let mut seen = HashSet::new();
    let mut rows: Vec<(&str, &str, Option<&str>)> = Vec::new();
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
        if !seen.insert(tag.to_uppercase()) {
            return Err(AppError::InvalidReference(format!(
                "label ganda (tanpa membedakan huruf besar/kecil): '{tag}'"
            )));
        }
        rows.push((tag, t.kind.as_str(), clean(&t.name)));
    }

    let tx = conn.transaction()?;
    tx.execute("DELETE FROM catalog_tags", [])?;
    {
        let mut stmt = tx.prepare("INSERT INTO catalog_tags (tag, kind, name) VALUES (?1, ?2, ?3)")?;
        for (tag, kind, name) in &rows {
            stmt.execute(params![tag, kind, name])?;
        }
    }
    tx.commit()?;
    Ok(rows.len())
}