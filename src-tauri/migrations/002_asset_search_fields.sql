-- ============================================================
-- Migrasi 002: short_name, aliases, isin + pencarian FTS yang diperluas
-- Lokasi file: src-tauri/migrations/002_asset_search_fields.sql
--
-- Catatan: runner migrasi (db/mod.rs) menjalankan file ini di dalam satu
-- transaksi dan mencatat versinya di schema_migrations, jadi file ini
-- tidak perlu meng-INSERT versinya sendiri.
-- ============================================================

-- ------------------------------------------------------------
-- 1. Kolom baru di assets
--    aliases disimpan sebagai array JSON (mis. '["BCA"]'). Teks JSON ini
--    langsung bisa di-index FTS5: tanda kurung dan kutip diabaikan tokenizer,
--    sehingga yang terindeks hanya kata "BCA".
-- ------------------------------------------------------------
ALTER TABLE assets ADD COLUMN short_name TEXT;
ALTER TABLE assets ADD COLUMN isin       TEXT;
ALTER TABLE assets ADD COLUMN aliases    TEXT NOT NULL DEFAULT '[]'
    CHECK (json_valid(aliases) AND json_type(aliases) = 'array');

-- ISIN unik, tetapi boleh kosong (partial index).
CREATE UNIQUE INDEX idx_assets_isin ON assets(isin) WHERE isin IS NOT NULL;

-- ------------------------------------------------------------
-- 2. Bangun ulang indeks pencarian FTS5 dengan kolom tambahan
-- ------------------------------------------------------------
DROP TRIGGER IF EXISTS assets_ai;
DROP TRIGGER IF EXISTS assets_ad;
DROP TRIGGER IF EXISTS assets_au;
DROP TABLE   IF EXISTS assets_fts;

CREATE VIRTUAL TABLE assets_fts USING fts5(
    symbol, name, short_name, aliases, isin,
    content = 'assets',
    content_rowid = 'id'
);

-- Isi ulang dari data yang sudah ada.
INSERT INTO assets_fts(assets_fts) VALUES ('rebuild');

CREATE TRIGGER assets_ai AFTER INSERT ON assets BEGIN
    INSERT INTO assets_fts(rowid, symbol, name, short_name, aliases, isin)
    VALUES (new.id, new.symbol, new.name, new.short_name, new.aliases, new.isin);
END;

CREATE TRIGGER assets_ad AFTER DELETE ON assets BEGIN
    INSERT INTO assets_fts(assets_fts, rowid, symbol, name, short_name, aliases, isin)
    VALUES ('delete', old.id, old.symbol, old.name, old.short_name, old.aliases, old.isin);
END;

CREATE TRIGGER assets_au AFTER UPDATE ON assets BEGIN
    INSERT INTO assets_fts(assets_fts, rowid, symbol, name, short_name, aliases, isin)
    VALUES ('delete', old.id, old.symbol, old.name, old.short_name, old.aliases, old.isin);
    INSERT INTO assets_fts(rowid, symbol, name, short_name, aliases, isin)
    VALUES (new.id, new.symbol, new.name, new.short_name, new.aliases, new.isin);
END;