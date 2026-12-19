export interface RefreshReport {
  updated: number;
  skippedFresh: number;
  noProvider: number;
  failed: { assetId: number; symbol: string; reason: string }[];
  rateLimited: boolean;
}

export interface HistoryReport {
  bars: number;
  dividends: number;
  splits: number;
  firstDate: string | null;
  lastDate: string | null;
}

export interface BarRow {
  date: string; // YYYY-MM-DD
  open: number | null;
  high: number | null;
  low: number | null;
  close: number;
  adjClose: number | null;
  volume: number | null;
}

export interface ProviderInfo {
  id: string;
  name: string;
  capabilities: {
    quotes: boolean;
    history: boolean;
    corporateActions: boolean;
    foreignFlow: boolean;
    orderBook: boolean;
  };
}

export interface EnsureHistoryReport {
  synced: boolean;
  range: string | null;
  report: HistoryReport | null;
}