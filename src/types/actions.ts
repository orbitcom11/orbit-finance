// Tipe untuk aksi korporasi dan riwayat harga ter-adjust (cermin struktur JSON dari command Rust, lihat src-tauri/src/models/actions.rs). 
// Nama jenis dan field mengikuti schemas/idx_corporate_actions.schema.json dan migrasi 006, kecuali penamaan camelCase.

export const ACTION_TYPES = [
  "dividend",
  "stock_split",
  "reverse_split",
  "right_issue",
  "warrant",
  "bonus",
  "tender_offer",
  "rups",
] as const;

export type ActionType = (typeof ACTION_TYPES)[number];

/** Nama tampilan tiap jenis aksi. */
export const ACTION_TYPE_LABEL: Record<ActionType, string> = {
  dividend: "Dividen",
  stock_split: "Stock Split",
  reverse_split: "Reverse Split",
  right_issue: "Right Issue",
  warrant: "Warrant",
  bonus: "Saham Bonus",
  tender_offer: "Tender Offer",
  rups: "RUPS",
};

/** Jenis yang mengubah jumlah saham, jadi punya `factor` dan dipakai untuk menyesuaikan harga. */
export const SHARE_COUNT_TYPES: readonly ActionType[] = [
  "stock_split",
  "reverse_split",
  "bonus",
  "right_issue",
];

export type MeetingTimezone = "WIB" | "WITA" | "WIT";

/**
 * Satu aksi korporasi. Hanya field yang berlaku untuk `type`-nya yang terisi; sisanya null.
 * Semua tanggal berformat YYYY-MM-DD.
 */
export interface CorporateAction {
  id: number;
  type: ActionType;
  /**
   * Tanggal acuan aksi: ex_date, atau meeting_date (rups), offer_start_date (tender_offer),
   * exercise_start_date / trading_start_date (warrant). Dipakai untuk mengurutkan.
   */
  eventDate: string;

  // dividend
  /** Dividen per saham apa adanya dari sumber. */
  amount: number | null;
  /** Dividen per saham dalam basis jumlah saham saat ini (dibagi split sesudahnya). */
  amountCurrent: number | null;
  /** Mata uang dividen; null dianggap IDR. */
  currency: string | null;

  // stock_split, reverse_split, bonus, right_issue: rasio ditulis `ratioOld : ratioNew`
  ratioOld: number | null;
  ratioNew: number | null;
  /**
   * Pengali jumlah saham: split = new/old, bonus dan right issue = (old+new)/old.
   * null untuk jenis lain.
   */
  factor: number | null;

  /** right_issue: harga tebus; warrant: harga pelaksanaan; tender_offer: harga penawaran. */
  price: number | null;

  // tender_offer
  targetShares: number | null;
  targetPercentage: number | null;
  offerStartDate: string | null;
  offerEndDate: string | null;

  // rups
  meetingDate: string | null;
  /** Format 24 jam HH:MM. */
  meetingTime: string | null;
  /** Zona waktu `meetingTime`; null dianggap WIB. */
  timezone: MeetingTimezone | null;
  eligibleDate: string | null;
  venue: string | null;
  agendaSummary: string | null;

  // tanggal hak dan pembayaran
  cumDate: string | null;
  exDate: string | null;
  recordingDate: string | null;
  paymentDate: string | null;

  // right_issue dan warrant
  tradingStartDate: string | null;
  tradingEndDate: string | null;
  exerciseStartDate: string | null;
  exerciseEndDate: string | null;

  /** "yahoo", "dataset", atau "unknown". */
  source: string;
  verifiedAt: string | null;
  note: string | null;
  /** `eventDate` belum tiba. */
  upcoming: boolean;
}

export interface DividendSummary {
  /** Total dividen per saham dengan ex-date dalam 365 hari terakhir. */
  ttmTotal: number;
  ttmCount: number;
  /** Imbal hasil dividen dalam persen; null jika tidak ada dividen atau harga. */
  yieldPct: number | null;
  lastExDate: string | null;
  lastAmount: number | null;
}

export interface ActionsView {
  actions: CorporateAction[];
  summary: DividendSummary;
}

export interface AdjustedBar {
  date: string;
  open: number;
  high: number;
  low: number;
  /** Disesuaikan untuk perubahan jumlah saham dan right issue; tanpa dividen. */
  close: number;
  /** Total return: juga disesuaikan untuk dividen tunai. */
  closeTotal: number;
  volume: number | null;
}

export interface AppliedAction {
  id: number;
  type: ActionType;
  eventDate: string;
  factor: number;
}

export type SkipCode = "upcoming" | "before_history" | "invalid_value" | "no_value";

export interface SkippedAction {
  id: number;
  type: ActionType;
  eventDate: string;
  code: SkipCode;
  reason: string;
}

export interface AdjustReport {
  applied: AppliedAction[];
  skipped: SkippedAction[];
  /** Selisih relatif terbesar total return kita vs adj_close Yahoo; null jika tidak bermakna. */
  maxDeviationVsProvider: number | null;
}

export interface AdjustedHistory {
  bars: AdjustedBar[];
  report: AdjustReport;
}