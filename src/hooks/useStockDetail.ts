import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { api } from "../lib";

export function useStockDetail(id: number) {
  return useQuery({
    queryKey: ["stock-detail", id],
    queryFn: () => api.getStockDetail(id),
  });
}

// Seluruh riwayat harian yang tersimpan (tanpa jaringan api ke provider). 
// Pemotongan rentang dilakukan di grafik.
export function useHistory(id: number) {
  return useQuery({
    queryKey: ["history", id],
    queryFn: () => api.getHistory(id, 20_000),
  });
}

// Pastikan riwayat history data ada dan segar (terbaru); setelah berhasil menyinkronkan, bar chart akan dimuat ulang melalui database.
export function useEnsureHistory(id: number) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (v: { force?: boolean }) => api.ensureHistory(id, v.force),
    onSuccess: (r) => {
      if (r.synced) void queryClient.invalidateQueries({ queryKey: ["history", id] });
    },
  });
}

// Mengambil ulang seluruh riwayat dari awal (misalnya riwayat yang tersimpan di database kurang lengkap).
export function useReloadFullHistory(id: number) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: () => api.syncHistory(id, "max"),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: ["history", id] });
    },
  });
}