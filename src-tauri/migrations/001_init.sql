-- ============================================================
-- Orbit Finance - SQLite schema (v1)
-- Mencakup: saham Indonesia (IDX), saham global, dan crypto
-- ============================================================
-- Jalankan PRAGMA ini di SETIAP koneksi (bukan hanya sekali):
--   PRAGMA foreign_keys = ON;
--   PRAGMA journal_mode = WAL;
-- ============================================================

-- ------------------------------------------------------------
-- 0. Versi schema (untuk migrasi)
-- ------------------------------------------------------------
CREATE TABLE IF NOT EXISTS schema_migrations (
    version     INTEGER PRIMARY KEY,
    applied_at  TEXT NOT NULL DEFAULT (datetime('now'))
);

-- ------------------------------------------------------------
-- 1. Exchanges (bursa)
--    Crypto dimasukkan sebagai "bursa" semu 'CRYPTO' agar
--    UNIQUE(asset_type, exchange_code, symbol) bekerja
--    (di SQLite, NULL dianggap berbeda di UNIQUE).
-- ------------------------------------------------------------
CREATE TABLE exchanges (
    code      TEXT PRIMARY KEY,            -- 'IDX', 'NYSE', 'NASDAQ', 'CRYPTO'
    name      TEXT NOT NULL,
    country   TEXT,                        -- ISO 3166-1 alpha-2, NULL untuk CRYPTO
    timezone  TEXT,                        -- 'Asia/Jakarta', 'America/New_York'
    currency  TEXT                         -- mata uang default bursa
);

-- ------------------------------------------------------------
-- 2. Assets (tabel inti, semua kelas aset)
-- ------------------------------------------------------------
CREATE TABLE assets (
    id             INTEGER PRIMARY KEY,
    asset_type     TEXT NOT NULL CHECK (asset_type IN ('stock', 'crypto')),
    symbol         TEXT NOT NULL,          -- 'BBCA', 'AAPL', 'BTC'
    name           TEXT NOT NULL,
    exchange_code  TEXT NOT NULL REFERENCES exchanges(code),
    currency       TEXT NOT NULL,          -- 'IDR', 'USD'
    status         TEXT NOT NULL DEFAULT 'active'
                   CHECK (status IN ('active', 'suspended', 'delisted')),
    verified_at    TEXT,
    created_at     TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at     TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE (asset_type, exchange_code, symbol)
);

CREATE INDEX idx_assets_symbol ON assets(symbol);
CREATE INDEX idx_assets_type   ON assets(asset_type, status);

-- ------------------------------------------------------------
-- 3. Mapping simbol per provider
--    Contoh: BBCA -> yahoo: 'BBCA.JK'
--            BTC  -> coingecko: 'bitcoin', binance: 'BTCUSDT'
-- ------------------------------------------------------------
CREATE TABLE provider_symbols (
    asset_id   INTEGER NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
    provider   TEXT NOT NULL,              -- 'yahoo', 'coingecko', 'binance', ...
    symbol     TEXT NOT NULL,
    PRIMARY KEY (asset_id, provider),
    UNIQUE (provider, symbol)
);

-- ------------------------------------------------------------
-- 4. Profil khusus saham (1:1 dengan assets bertipe 'stock')
--    Field diambil dari idx_stocks.json
-- ------------------------------------------------------------
CREATE TABLE stock_profiles (
    asset_id        INTEGER PRIMARY KEY REFERENCES assets(id) ON DELETE CASCADE,
    sector_code     TEXT,                  -- 'IDXFINANCE'
    sector_name     TEXT,                  -- 'Keuangan'
    sub_sector      TEXT,                  -- 'Bank'
    listing_board   TEXT,                  -- 'Utama'
    listing_date    TEXT,                  -- 'YYYY-MM-DD'
    website         TEXT,
    street          TEXT,
    city            TEXT,
    province        TEXT,
    postal_code     TEXT,
    country         TEXT                   -- ISO alpha-2
);

CREATE INDEX idx_stock_sector ON stock_profiles(sector_code, sub_sector);

-- ------------------------------------------------------------
-- 5. Profil khusus crypto (1:1 dengan assets bertipe 'crypto')
-- ------------------------------------------------------------
CREATE TABLE crypto_profiles (
    asset_id          INTEGER PRIMARY KEY REFERENCES assets(id) ON DELETE CASCADE,
    category          TEXT,                -- 'layer-1', 'stablecoin', 'defi', ...
    market_cap_rank   INTEGER,
    max_supply        REAL,
    circulating_supply REAL,
    website           TEXT,
    whitepaper_url    TEXT
);

-- ------------------------------------------------------------
-- 6. Indeks pasar (LQ45, IDX30, S&P 500, ...)
-- ------------------------------------------------------------
CREATE TABLE market_indices (
    code      TEXT PRIMARY KEY,            -- 'LQ45', 'IDX30', 'COMPOSITE'
    name      TEXT NOT NULL,
    exchange_code TEXT REFERENCES exchanges(code)
);

CREATE TABLE asset_indices (
    asset_id    INTEGER NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
    index_code  TEXT NOT NULL REFERENCES market_indices(code) ON DELETE CASCADE,
    PRIMARY KEY (asset_id, index_code)
);

CREATE INDEX idx_asset_indices_index ON asset_indices(index_code);

-- ------------------------------------------------------------
-- 7. Harga harian (OHLCV) - data historis, bisa jutaan baris
--    WITHOUT ROWID karena PK komposit: lebih hemat ruang & cepat.
-- ------------------------------------------------------------
CREATE TABLE prices_daily (
    asset_id    INTEGER NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
    date        TEXT NOT NULL,             -- 'YYYY-MM-DD' (UTC untuk crypto)
    open        REAL,
    high        REAL,
    low         REAL,
    close       REAL NOT NULL,
    adj_close   REAL,                      -- disesuaikan split/dividen (saham)
    volume      REAL,                      -- REAL karena volume crypto desimal
    source      TEXT NOT NULL,             -- provider asal data
    fetched_at  TEXT NOT NULL DEFAULT (datetime('now')),
    PRIMARY KEY (asset_id, date)
) WITHOUT ROWID;

-- ------------------------------------------------------------
-- 8. Kuotasi terkini (cache, ditimpa tiap refresh)
-- ------------------------------------------------------------
CREATE TABLE quotes_latest (
    asset_id     INTEGER PRIMARY KEY REFERENCES assets(id) ON DELETE CASCADE,
    price        REAL NOT NULL,
    change_abs   REAL,
    change_pct   REAL,
    day_high     REAL,
    day_low      REAL,
    volume       REAL,
    market_cap   REAL,
    is_delayed   INTEGER NOT NULL DEFAULT 1 CHECK (is_delayed IN (0, 1)),
    as_of        TEXT NOT NULL,            -- waktu data dari provider (UTC)
    source       TEXT NOT NULL,
    fetched_at   TEXT NOT NULL DEFAULT (datetime('now'))
);

-- ------------------------------------------------------------
-- 9. Corporate actions (dividen, stock split) - khusus saham
-- ------------------------------------------------------------
CREATE TABLE corporate_actions (
    id           INTEGER PRIMARY KEY,
    asset_id     INTEGER NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
    action_type  TEXT NOT NULL CHECK (action_type IN ('dividend', 'split', 'rights', 'bonus')),
    ex_date      TEXT NOT NULL,            -- 'YYYY-MM-DD'
    pay_date     TEXT,
    amount       REAL,                     -- dividen per saham
    ratio        TEXT,                     -- split, misal '2:1'
    currency     TEXT,
    source       TEXT,
    UNIQUE (asset_id, action_type, ex_date)
);

-- ------------------------------------------------------------
-- 10. Watchlist pengguna
-- ------------------------------------------------------------
CREATE TABLE watchlists (
    id          INTEGER PRIMARY KEY,
    name        TEXT NOT NULL UNIQUE,
    sort_order  INTEGER NOT NULL DEFAULT 0,
    created_at  TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE watchlist_items (
    watchlist_id  INTEGER NOT NULL REFERENCES watchlists(id) ON DELETE CASCADE,
    asset_id      INTEGER NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
    sort_order    INTEGER NOT NULL DEFAULT 0,
    added_at      TEXT NOT NULL DEFAULT (datetime('now')),
    PRIMARY KEY (watchlist_id, asset_id)
);

-- ------------------------------------------------------------
-- 11. Pencarian cepat (nama / kode), FTS5
-- ------------------------------------------------------------
CREATE VIRTUAL TABLE assets_fts USING fts5(
    symbol, name,
    content = 'assets',
    content_rowid = 'id'
);

CREATE TRIGGER assets_ai AFTER INSERT ON assets BEGIN
    INSERT INTO assets_fts(rowid, symbol, name) VALUES (new.id, new.symbol, new.name);
END;

CREATE TRIGGER assets_ad AFTER DELETE ON assets BEGIN
    INSERT INTO assets_fts(assets_fts, rowid, symbol, name)
    VALUES ('delete', old.id, old.symbol, old.name);
END;

CREATE TRIGGER assets_au AFTER UPDATE ON assets BEGIN
    INSERT INTO assets_fts(assets_fts, rowid, symbol, name)
    VALUES ('delete', old.id, old.symbol, old.name);
    INSERT INTO assets_fts(rowid, symbol, name) VALUES (new.id, new.symbol, new.name);
END;

-- ------------------------------------------------------------
-- Seed data dasar
-- ------------------------------------------------------------
INSERT INTO exchanges (code, name, country, timezone, currency) VALUES
    ('IDX',    'Bursa Efek Indonesia', 'ID', 'Asia/Jakarta',     'IDR'),
    ('NYSE',   'New York Stock Exchange', 'US', 'America/New_York', 'USD'),
    ('NASDAQ', 'NASDAQ',               'US', 'America/New_York', 'USD'),
    ('CRYPTO', 'Crypto (agregat)',      NULL, 'UTC',              NULL);

INSERT INTO market_indices (code, name, exchange_code) VALUES
    ('COMPOSITE', 'IHSG / IDX Composite', 'IDX'),
    ('LQ45',      'LQ45',                 'IDX'),
    ('IDX30',     'IDX30',                'IDX'),
    ('IDX80',     'IDX80',                'IDX');

INSERT INTO schema_migrations (version) VALUES (1);

-- ------------------------------------------------------------
-- Contoh: memasukkan BBCA dari idx_stocks.json
-- ------------------------------------------------------------
-- INSERT INTO assets (asset_type, symbol, name, exchange_code, currency, status, verified_at)
-- VALUES ('stock', 'BBCA', 'PT Bank Central Asia Tbk', 'IDX', 'IDR', 'active', 0);
--
-- INSERT INTO provider_symbols (asset_id, provider, symbol)
-- VALUES (last_insert_rowid(), 'yahoo', 'BBCA.JK');
--
-- (lalu stock_profiles dan asset_indices dengan asset_id yang sama)