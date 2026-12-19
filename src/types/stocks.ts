export interface ListStocksParams {
  query?: string;
  sector?: string;
  index?: string;
  page?: number;
  pageSize?: number;
}

export interface QuoteRow {
  price: number;
  changeAbs: number | null;
  changePct: number | null;
  volume: number | null;
  asOf: string; // ISO 8601, UTC: waktu data menurut provider
  fetchedAt: string; // "YYYY-MM-DD HH:MM:SS", UTC: waktu app mengambil data
  isDelayed: boolean;
  source: string;
  dayHigh: number | null;
  dayLow: number | null;
}

export interface StockRow {
  id: number;
  symbol: string;
  name: string; // nama hukum, mis. "PT Bank Central Asia Tbk"
  shortName: string | null; // nama tampilan, mis. "Bank Central Asia"
  aliases: string[]; // singkatan / nama lain, mis. ["BCA"]
  isin: string | null;
  exchange: string;
  currency: string;
  status: "active" | "suspended" | "delisted";
  verifiedAt: string | null; // YYYY-MM-DD; null = belum diverifikasi
  sector: string | null;
  subSector: string | null;
  listingDate: string | null; // YYYY-MM-DD
  indices: string[];
  quote: QuoteRow | null; // null = harga belum pernah diambil
}

export interface Page<T> {
  items: T[];
  total: number;
  page: number;
  pageSize: number;
}

export interface FilterOption {
  value: string;
  label: string;
}

export interface StockFilters {
  sectors: FilterOption[];
  indices: FilterOption[];
}