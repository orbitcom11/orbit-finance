-- ============================================================
-- Migrasi 003: model verifikasi tunggal (verified_at), emails, catalog
-- Lokasi file: src-tauri/migrations/003_verified_at_emails_catalog.sql
--
-- Format data v2: field boolean `verified` dihapus. Sebuah saham dianggap
-- terverifikasi jika dan hanya jika `verified_at` berisi tanggal.
-- ============================================================

-- 1. Kontak perusahaan dan label katalog dari sumber, disimpan sebagai array JSON.
ALTER TABLE stock_profiles ADD COLUMN emails TEXT NOT NULL DEFAULT '[]'
    CHECK (json_valid(emails) AND json_type(emails) = 'array');
ALTER TABLE stock_profiles ADD COLUMN catalog TEXT NOT NULL DEFAULT '[]'
    CHECK (json_valid(catalog) AND json_type(catalog) = 'array');