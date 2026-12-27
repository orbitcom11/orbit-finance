-- ============================================================
-- Migrasi 006: tabel corporate_actions yang lengkap
-- Lokasi file: src-tauri/migrations/006_corporate_actions_v2.sql
--
-- Delapan jenis aksi korporasi (action_type):
--   dividend, stock_split, reverse_split, right_issue, warrant, bonus, tender_offer, rups
--
-- Konvensi rasio (sama dengan Stockbit): `ratio_old : ratio_new`
--   stock_split     1:5      = 1 saham lama jadi 5 saham baru           (factor 5)
--   reverse_split   2:1      = 2 saham lama jadi 1 saham baru           (factor 0,5)
--   right_issue     627:1000 = tiap 627 saham lama berhak 1000 HMETD    (factor 2,5949 = (627+1000)/627)
--   bonus           6:1      = tiap 6 saham lama dapat 1 saham bonus    (factor 1,1667 = (6+1)/6)
--
-- `factor` = pengali jumlah saham untuk penyesuaian harga historis (harga lama dibagi factor).
-- Kalau sumber tidak menyediakannya, isi NULL dan hitung dari ratio_old/ratio_new di aplikasi.
--
-- Kolom yang dipakai tiap jenis:
--   dividend       amount, currency, cum/ex/recording/payment_date
--   stock_split    ratio_old, ratio_new, factor, cum/ex/recording_date
--   reverse_split  (sama dengan stock_split)
--   right_issue    ratio_old, ratio_new, factor, price, cum/ex/recording_date, trading_start/end_date
--   warrant        price, trading_start/end_date, exercise_start/end_date
--   bonus          ratio_old, ratio_new, factor, cum/ex/recording/payment_date
--   tender_offer   price, target_shares, target_percentage, offer_start/end_date, payment_date
--   rups           meeting_date, meeting_time, timezone, eligible_date, venue, agenda_summary
--
-- Keunikan per (asset_id, action_type, event_date, source). 
-- `event_date` dihitung otomatis dari tanggal utama tiap jenis (ex_date, tanggal RUPS, awal penawaran, atau awal pelaksanaan waran), sehingga jenis tanpa ex_date (warrant, tender_offer, rups) juga tidak bisa terduplikasi.
-- Baris dari Yahoo dan dari dataset boleh berdampingan; mana yang berlaku diputuskan saat dibaca.
-- ============================================================

CREATE TABLE corporate_actions_new (
    id              INTEGER PRIMARY KEY,
    asset_id        INTEGER NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
    action_type     TEXT NOT NULL
                    CHECK (action_type IN ('dividend', 'stock_split', 'reverse_split', 'right_issue',
                                           'warrant', 'bonus', 'tender_offer', 'rups')),

    -- dividend
    amount          REAL CHECK (amount > 0),            -- Contoh: 35 (Rp per saham)
    currency        TEXT,                               -- Contoh: 'IDR'

    -- stock_split, reverse_split, right_issue, bonus
    ratio_old       INTEGER CHECK (ratio_old > 0),      -- Contoh: 627 (jumlah saham lama)
    ratio_new       INTEGER CHECK (ratio_new > 0),      -- Contoh: 1000 (saham baru / HMETD / bonus)
    factor          REAL CHECK (factor > 0),            -- Contoh: 5, 0.5, 2.5949, 1.1667

    -- right_issue (harga tebus HMETD), warrant (harga pelaksanaan), tender_offer (harga penawaran)
    price           REAL CHECK (price > 0),             -- Contoh: 150, 350, 37

    -- tender_offer
    target_shares     INTEGER CHECK (target_shares > 0),                          -- Contoh: 689952950
    target_percentage REAL CHECK (target_percentage > 0 AND target_percentage <= 100), -- Contoh: 44.90
    offer_start_date  TEXT,                             -- Contoh: '2025-02-25'
    offer_end_date    TEXT,                             -- Contoh: '2025-03-26'

    -- rups
    meeting_date    TEXT,                               -- Contoh: '2026-12-16'
    meeting_time    TEXT,                               -- Contoh: '10:00' (24 jam)
    timezone        TEXT,                               -- Contoh: 'WIB'
    eligible_date   TEXT,                               -- Contoh: '2026-11-03' (pemegang saham yang berhak hadir)
    venue           TEXT,                               -- Alamat lengkap tempat RUPS
    agenda_summary  TEXT,                               -- Ringkasan mata acara (opsional)

    -- tanggal umum
    cum_date            TEXT,
    ex_date             TEXT,
    recording_date      TEXT,
    payment_date        TEXT,                           -- dividend, bonus, tender_offer
    trading_start_date  TEXT,                           -- right_issue, warrant
    trading_end_date    TEXT,
    exercise_start_date TEXT,                           -- warrant
    exercise_end_date   TEXT,

    -- tanggal kunci untuk keunikan dan pengurutan (otomatis)
    event_date      TEXT GENERATED ALWAYS AS (
                        COALESCE(ex_date, meeting_date, offer_start_date,
                                 exercise_start_date, trading_start_date)
                    ) STORED NOT NULL,

    source          TEXT NOT NULL DEFAULT 'unknown',    -- 'yahoo' | 'stockbit' | ...
    verified_at     TEXT,
    note            TEXT,

    -- Kolom wajib per jenis
    CHECK (action_type <> 'dividend'
           OR (amount IS NOT NULL AND ex_date IS NOT NULL)),
    CHECK (action_type NOT IN ('stock_split', 'reverse_split', 'bonus', 'right_issue')
           OR (ratio_old IS NOT NULL AND ratio_new IS NOT NULL AND ex_date IS NOT NULL)),
    CHECK (action_type <> 'stock_split'   OR ratio_new > ratio_old),
    CHECK (action_type <> 'reverse_split' OR ratio_new < ratio_old),
    CHECK (action_type NOT IN ('right_issue', 'warrant') OR price IS NOT NULL),
    CHECK (action_type <> 'tender_offer'
           OR (price IS NOT NULL AND offer_start_date IS NOT NULL)),
    CHECK (action_type <> 'rups' OR meeting_date IS NOT NULL),

    UNIQUE (asset_id, action_type, event_date, source)
);

-- Salin baris lama yang valid. 
-- Baris Yahoo yang tidak valid akan dibuat ulang oleh sinkronisasi riwayat berikutnya, jadi tidak ada yang hilang secara permanen.
-- Format lama: ratio = "numerator:denominator" = "baru:lama" (2:1 = split, 1:10 = reverse split).
INSERT INTO corporate_actions_new
    (id, asset_id, action_type, ex_date, amount, currency, source)
SELECT id, asset_id, action_type, ex_date, amount, currency, COALESCE(source, 'yahoo')
FROM corporate_actions
WHERE action_type = 'dividend' AND amount > 0 AND ex_date IS NOT NULL;

INSERT INTO corporate_actions_new
    (id, asset_id, action_type, ex_date, ratio_old, ratio_new, factor, source)
SELECT id, asset_id,
       CASE WHEN n > d THEN 'stock_split' ELSE 'reverse_split' END,
       ex_date,
       CAST(d AS INTEGER),
       CAST(n AS INTEGER),
       n / d,
       COALESCE(source, 'yahoo')
FROM (
    SELECT id, asset_id, ex_date, source,
           CAST(substr(ratio, 1, instr(ratio, ':') - 1) AS REAL) AS n,
           CAST(substr(ratio, instr(ratio, ':') + 1)    AS REAL) AS d
    FROM corporate_actions
    WHERE action_type = 'split' AND ratio LIKE '%:%' AND ex_date IS NOT NULL
)
WHERE n > 0 AND d > 0 AND n <> d
  AND n = CAST(n AS INTEGER) AND d = CAST(d AS INTEGER);

DROP TABLE corporate_actions;
ALTER TABLE corporate_actions_new RENAME TO corporate_actions;

CREATE INDEX idx_corp_actions_asset_event ON corporate_actions(asset_id, event_date);
CREATE INDEX idx_corp_actions_type_event  ON corporate_actions(action_type, event_date);