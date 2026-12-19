use std::collections::HashSet;

use crate::core::error::{
    invalid,
    RecordError,
};

// ---------------------------------------------------------------
// Helper
// ---------------------------------------------------------------

/// String opsional -> di-trim; string kosong dianggap None.
pub(super) fn clean(s: &Option<String>) -> Option<&str> {
    s.as_deref().map(str::trim).filter(|v| !v.is_empty())
}

/// Alias dirapikan (trim, buang kosong, buang duplikat tanpa memperhatikan huruf besar/kecil) lalu disimpan sebagai array JSON.
pub(super) fn normalize_aliases(aliases: &[String]) -> Result<String, RecordError> {
    let mut seen = HashSet::new();
    let mut out: Vec<&str> = Vec::new();
    for a in aliases {
        let a = a.trim();
        if !a.is_empty() && seen.insert(a.to_lowercase()) {
            out.push(a);
        }
    }
    serde_json::to_string(&out).map_err(|e| invalid(format!("aliases tidak valid: {e}")))
}

/// Email dirapikan (trim, huruf kecil, buang duplikat) dan divalidasi bentuknya.
pub(super) fn normalize_emails(emails: &[String]) -> Result<String, RecordError> {
    let mut seen = HashSet::new();
    let mut out: Vec<String> = Vec::new();
    for e in emails {
        let e = e.trim().to_lowercase();
        if e.is_empty() {
            continue;
        }
        if !is_email(&e) {
            return Err(invalid(format!("email tidak valid: '{e}'")));
        }
        if seen.insert(e.clone()) {
            out.push(e);
        }
    }
    serde_json::to_string(&out).map_err(|e| invalid(format!("emails tidak valid: {e}")))
}

/// Nama penjamin emisi: dirapikan (trim, buang kosong, buang duplikat tanpa membedakan huruf), ejaan dan urutan asli dipertahankan. Ejaan tidak diperbaiki otomatis.
pub(super) fn normalize_underwriters(items: &[String]) -> Result<String, RecordError> {
    let mut seen = HashSet::new();
    let mut out: Vec<&str> = Vec::new();
    for i in items {
        let i = i.trim();
        if !i.is_empty() && seen.insert(i.to_lowercase()) {
            out.push(i);
        }
    }
    serde_json::to_string(&out).map_err(|e| invalid(format!("underwriter tidak valid: {e}")))
}

/// Label katalog dari sumber: disimpan apa adanya (hanya trim, buang kosong dan duplikat persis), urutan asli dipertahankan.
pub fn clean_catalog(items: &[String]) -> Vec<&str> {
    let mut seen = HashSet::new();
    let mut out: Vec<&str> = Vec::new();
    for i in items {
        let i = i.trim();
        if !i.is_empty() && seen.insert(i) {
            out.push(i);
        }
    }
    out
}

pub(super) fn normalize_catalog(items: &[String]) -> Result<String, RecordError> {
    serde_json::to_string(&clean_catalog(items))
        .map_err(|e| invalid(format!("catalog tidak valid: {e}")))
}

/// Pemeriksaan bentuk saja (satu '@', ada domain bertitik, tanpa spasi).
pub fn is_email(s: &str) -> bool {
    let mut parts = s.split('@');
    let (Some(local), Some(domain), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    !local.is_empty()
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !s.chars().any(char::is_whitespace)
}

/// Format ISIN: 2 huruf kapital + 9 huruf/angka + 1 digit (total 12 karakter).
pub fn is_isin(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 12
        && b[..2].iter().all(u8::is_ascii_uppercase)
        && b[2..11]
            .iter()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        && b[11].is_ascii_digit()
}

/// Validasi sederhana format `YYYY-MM-DD`.
pub fn is_iso_date(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    let digits_ok = b
        .iter()
        .enumerate()
        .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit());
    if !digits_ok {
        return false;
    }
    let month: u8 = s[5..7].parse().unwrap_or(0);
    let day: u8 = s[8..10].parse().unwrap_or(0);
    (1..=12).contains(&month) && (1..=31).contains(&day)
}