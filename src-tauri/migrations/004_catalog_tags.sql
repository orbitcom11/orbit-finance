-- ============================================================
-- Migrasi 004: tabel referensi label katalog (catalog_tags)
-- Lokasi file: src-tauri/migrations/004_catalog_tags.sql
--
-- Format data v3: keanggotaan indeks tidak lagi ditulis per saham. 
-- Di data hanya ada `catalog` (label apa adanya dari IDX); 
-- tabel ini mencatat SEKALI jenis tiap label, sehingga importer tahu mana yang indeks (kind = 'index') dan mana yang bukan.
-- Isinya diisi dari idx_catalog_tags.json setiap app dijalankan.
-- ============================================================
CREATE TABLE catalog_tags (
    tag   TEXT PRIMARY KEY COLLATE NOCASE, -- COLLATE NOCASE: "Investor33" dan "INVESTOR33" dianggap label yang sama.
    kind  TEXT NOT NULL
          CHECK (kind IN ('index', 'sector', 'board', 'sub_sector', 'feature', 'other')),
    name  TEXT                       -- nama tampilan; kosong = pakai label itu sendiri
);

CREATE INDEX idx_catalog_tags_kind ON catalog_tags(kind);