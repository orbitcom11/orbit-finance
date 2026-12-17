import {
  keepPreviousData,
  useMutation,
  useQuery,
  useQueryClient,
} from "@tanstack/react-query";

import { api } from "../lib";
import type { ListStocksParams } from "../types";

export function useStocks(params: ListStocksParams) {
  return useQuery({
    queryKey: ["stocks", params],
    queryFn: () => api.listStocks(params),
    placeholderData: keepPreviousData, // Tabel tetap menampilkan data lama selagi halaman atau filter baru dimuat (tanpa kedip).
  });
}

export function useStockFilters() {
  return useQuery({
    queryKey: ["stock-filters"],
    queryFn: api.listFilters,
    staleTime: Infinity, // sektor & indeks jarang berubah
  });
}

// Mengambil harga terbaru untuk sekumpulan aset; 
// daftar saham dimuat ulang jika ada yang berubah.
export function useRefreshQuotes() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (v: { ids: number[]; force?: boolean }) =>
      api.refreshQuotes(v.ids, v.force),
    onSuccess: (report) => {
      if (report.updated > 0) {
        void queryClient.invalidateQueries({ queryKey: ["stocks"] });
      }
    },
  });
}