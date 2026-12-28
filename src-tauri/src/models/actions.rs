//! Model aksi korporasi dan riwayat harga ter-adjust (cermin `src/types/actions.ts`).
//!
//! Nama jenis dan field mengikuti `schemas/idx_corporate_actions.schema.json` dan migrasi 006.
//! Semua struct dikirim ke frontend dengan kunci camelCase.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// Jenis aksi korporasi. Nilai teksnya sama dengan kolom `action_type` dan field `type` di dataset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActionType {
    Dividend,
    StockSplit,
    ReverseSplit,
    RightIssue,
    Warrant,
    Bonus,
    TenderOffer,
    Rups,
}

impl ActionType {
    pub const ALL: [ActionType; 8] = [
        Self::Dividend,
        Self::StockSplit,
        Self::ReverseSplit,
        Self::RightIssue,
        Self::Warrant,
        Self::Bonus,
        Self::TenderOffer,
        Self::Rups,
    ];

    /// Nilai yang disimpan di kolom `action_type`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Dividend => "dividend",
            Self::StockSplit => "stock_split",
            Self::ReverseSplit => "reverse_split",
            Self::RightIssue => "right_issue",
            Self::Warrant => "warrant",
            Self::Bonus => "bonus",
            Self::TenderOffer => "tender_offer",
            Self::Rups => "rups",
        }
    }

    /// Jenis yang mengubah jumlah saham, jadi punya `factor` dan dipakai menyesuaikan harga.
    pub fn changes_share_count(self) -> bool {
        matches!(
            self,
            Self::StockSplit | Self::ReverseSplit | Self::Bonus | Self::RightIssue
        )
    }
}

impl fmt::Display for ActionType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ActionType {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|t| t.as_str() == value)
            .ok_or_else(|| format!("jenis aksi korporasi tidak dikenal: {value}"))
    }
}

/// Satu aksi korporasi. Hanya field yang berlaku untuk `action_type`-nya yang terisi.
/// Semua tanggal berformat YYYY-MM-DD.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CorporateAction {
    pub id: i64,
    #[serde(rename = "type")]
    pub action_type: ActionType,
    /// Tanggal acuan: ex_date, atau meeting_date (rups), offer_start_date (tender_offer),
    /// exercise_start_date / trading_start_date (warrant). Dipakai untuk mengurutkan.
    pub event_date: String,

    // dividend
    /// Dividen per saham apa adanya dari sumber.
    pub amount: Option<f64>,
    /// Dividen per saham dalam basis jumlah saham saat ini (dibagi split sesudahnya).
    pub amount_current: Option<f64>,
    /// Mata uang dividen; `None` dianggap IDR.
    pub currency: Option<String>,

    // stock_split, reverse_split, bonus, right_issue: rasio `ratio_old : ratio_new`
    pub ratio_old: Option<i64>,
    pub ratio_new: Option<i64>,
    /// Pengali jumlah saham: split = new/old, bonus dan right issue = (old+new)/old.
    pub factor: Option<f64>,

    /// right_issue: harga tebus; warrant: harga pelaksanaan; tender_offer: harga penawaran.
    pub price: Option<f64>,

    // tender_offer
    pub target_shares: Option<i64>,
    pub target_percentage: Option<f64>,
    pub offer_start_date: Option<String>,
    pub offer_end_date: Option<String>,

    // rups
    pub meeting_date: Option<String>,
    /// Format 24 jam HH:MM.
    pub meeting_time: Option<String>,
    /// WIB, WITA, atau WIT; `None` dianggap WIB.
    pub timezone: Option<String>,
    pub eligible_date: Option<String>,
    pub venue: Option<String>,
    pub agenda_summary: Option<String>,

    // tanggal hak dan pembayaran
    pub cum_date: Option<String>,
    pub ex_date: Option<String>,
    pub recording_date: Option<String>,
    pub payment_date: Option<String>,

    // right_issue dan warrant
    pub trading_start_date: Option<String>,
    pub trading_end_date: Option<String>,
    pub exercise_start_date: Option<String>,
    pub exercise_end_date: Option<String>,

    /// "yahoo", "dataset", atau "unknown".
    pub source: String,
    pub verified_at: Option<String>,
    pub note: Option<String>,
    /// `event_date` belum tiba.
    pub upcoming: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DividendSummary {
    /// Total dividen per saham dengan ex-date dalam 365 hari terakhir.
    pub ttm_total: f64,
    pub ttm_count: u32,
    /// Imbal hasil dividen dalam persen; `None` jika tidak ada dividen atau harga.
    pub yield_pct: Option<f64>,
    pub last_ex_date: Option<String>,
    pub last_amount: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionsView {
    pub actions: Vec<CorporateAction>,
    pub summary: DividendSummary,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdjustedBar {
    pub date: String,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    /// Disesuaikan untuk perubahan jumlah saham dan right issue; tanpa dividen.
    pub close: f64,
    /// Total return: juga disesuaikan untuk dividen tunai.
    pub close_total: f64,
    pub volume: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppliedAction {
    pub id: i64,
    #[serde(rename = "type")]
    pub action_type: ActionType,
    pub event_date: String,
    pub factor: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkippedAction {
    pub id: i64,
    #[serde(rename = "type")]
    pub action_type: ActionType,
    pub event_date: String,
    /// "upcoming" | "before_history" | "invalid_value" | "no_value"
    pub code: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdjustReport {
    pub applied: Vec<AppliedAction>,
    pub skipped: Vec<SkippedAction>,
    /// Selisih relatif terbesar total return kita vs adj_close Yahoo; `None` jika tidak bermakna.
    pub max_deviation_vs_provider: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdjustedHistory {
    pub bars: Vec<AdjustedBar>,
    pub report: AdjustReport,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn action_type_text_matches_serde_and_parse() {
        for t in ActionType::ALL {
            assert_eq!(serde_json::to_string(&t).unwrap(), format!("\"{}\"", t.as_str()));
            assert_eq!(t.as_str().parse::<ActionType>().unwrap(), t);
        }
        assert!("cash_dividend".parse::<ActionType>().is_err());
    }

    #[test]
    fn only_share_count_types_change_share_count() {
        let with: Vec<_> = ActionType::ALL.into_iter().filter(|t| t.changes_share_count()).collect();
        assert_eq!(
            with,
            [ActionType::StockSplit, ActionType::ReverseSplit, ActionType::RightIssue, ActionType::Bonus]
        );
    }

    #[test]
    fn serializes_with_camel_case_keys_and_type() {
        let json = serde_json::to_value(AppliedAction {
            id: 1,
            action_type: ActionType::RightIssue,
            event_date: "2027-02-18".into(),
            factor: 2.5949,
        })
        .unwrap();
        assert_eq!(json["type"], "right_issue");
        assert_eq!(json["eventDate"], "2027-02-18");
        assert!(json.get("action_type").is_none());
    }
}