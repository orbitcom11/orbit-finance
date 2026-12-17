// Wrapper tipis untuk memanggil command Rust. 
// Semua pemanggilan invoke() di lib.rs melalui file ini, jadi nama command dan bentuk datanya terpusat di satu tempat.
import { invoke } from "@tauri-apps/api/core";

import { ListStocksParams, Page, StockRow, StockFilters, RefreshReport, HistoryReport, BarRow, ProviderInfo, } from "../types";

export const api = {
  listStocks: (params: ListStocksParams) =>
    invoke<Page<StockRow>>("list_stocks", { params }),
  listFilters: () => invoke<StockFilters>("list_filters"),
  refreshQuotes: (assetIds: number[], force = false) =>
    invoke<RefreshReport>("refresh_quotes", { assetIds, force }),
  syncHistory: (assetId: number, range?: string) =>
    invoke<HistoryReport>("sync_history", { assetId, range }),
  getHistory: (assetId: number, limit?: number) =>
    invoke<BarRow[]>("get_history", { assetId, limit }),
  listProviders: () => invoke<ProviderInfo[]>("list_providers"),
};