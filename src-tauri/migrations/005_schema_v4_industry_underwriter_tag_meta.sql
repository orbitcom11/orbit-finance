-- ============================================================
-- Migrasi 005: format saham v4 + referensi label v3
-- Lokasi file: src-tauri/migrations/005_schema_v4_industry_underwriter_tag_meta.sql
--
-- Saham (idx_stocks.json v4): field baru `industry`, `sub_industry`, `underwriter`.
-- Referensi label (idx_catalog_tags.json v3): jenis baru `industry` dan `sub_industry`,
-- field `tanggal peluncuran` dan `description`, dan satu label boleh muncul dengan
-- BEBERAPA jenis (mis. "Bank" = sub-sektor, industri, sekaligus sub-industri).
-- ============================================================

-- 1. Profil saham: klasifikasi lebih rinci dan penjamin emisi (array JSON).
ALTER TABLE stock_profiles ADD COLUMN industry     TEXT;
ALTER TABLE stock_profiles ADD COLUMN sub_industry TEXT;
ALTER TABLE stock_profiles ADD COLUMN underwriters TEXT NOT NULL DEFAULT '[]'
    CHECK (json_valid(underwriters) AND json_type(underwriters) = 'array');

-- 2. catalog_tags dibangun ulang. SQLite tidak dapat mengubah CHECK pada tabel yang ada,
--    dan kunci utama berubah dari (tag) menjadi (tag, kind). Isi lama disalin; tabel ini
--    diisi ulang sepenuhnya dari JSON setiap app dijalankan.
CREATE TABLE catalog_tags_new (
    -- COLLATE NOCASE: "Investor33" dan "INVESTOR33" dianggap label yang sama.
    tag          TEXT NOT NULL COLLATE NOCASE,
    kind         TEXT NOT NULL
                 CHECK (kind IN ('index', 'sector', 'board', 'sub_sector',
                                 'industry', 'sub_industry', 'feature', 'other')),
    name         TEXT,                  -- nama tampilan; kosong = pakai label itu sendiri
    launched_at  TEXT,                  -- tanggal peluncuran, disimpan sebagai YYYY-MM-DD
    description  TEXT,
    PRIMARY KEY (tag, kind)
);

INSERT INTO catalog_tags_new (tag, kind, name)
SELECT tag, kind, name FROM catalog_tags;

DROP TABLE catalog_tags;
ALTER TABLE catalog_tags_new RENAME TO catalog_tags;
CREATE INDEX idx_catalog_tags_kind ON catalog_tags(kind);