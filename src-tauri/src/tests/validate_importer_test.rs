// test untuk file validate.rs -> src-tauri/src/importer/validate.rs
use crate::importer::{
    is_email,
    is_isin,
    is_iso_date,
};

#[test]
fn validates_email_shape() {
    assert!(is_email("humas@bri.co.id"));
    assert!(!is_email("a@b")); // domain tanpa titik
    assert!(!is_email("a@@b.id"));
    assert!(!is_email("@b.id"));
    assert!(!is_email("a b@c.id"));
}

#[test]
fn validates_isin_format() {
    assert!(is_isin("ID1000109507"));
    assert!(!is_isin("id1000109507"));
    assert!(!is_isin("ID100010950")); // terlalu pendek
    assert!(!is_isin("ID100010950X")); // karakter terakhir harus digit
}

#[test]
fn validates_dates() {
    assert!(is_iso_date("2000-05-31"));
    assert!(!is_iso_date("31-05-2000"));
    assert!(!is_iso_date("2000-13-01"));
    assert!(!is_iso_date("2000/05/31"));
}