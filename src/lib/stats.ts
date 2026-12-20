// Perhitungan murni untuk halaman detail (tanpa dependensi, mudah untuk diuji).
import type { BarRow } from "../types";

export const RANGES = [
  { id: "1B", label: "1B", title: "1 bulan", months: 1 },
  { id: "3B", label: "3B", title: "3 bulan", months: 3 },
  { id: "6B", label: "6B", title: "6 bulan", months: 6 },
  { id: "1T", label: "1T", title: "1 tahun", months: 12 },
  { id: "5T", label: "5T", title: "5 tahun", months: 60 },
  { id: "MAKS", label: "Maks", title: "Seluruh riwayat", months: null },
] as const;

export type RangeId = (typeof RANGES)[number]["id"];

// Menggeser tanggal ISO (YYYY-MM-DD) sebanyak `delta` bulan; hari dipotong ke akhir bulan apabila diperlukan.
export function addMonths(iso: string, delta: number): string {
  const [y, m, d] = iso.split("-").map(Number);
  const target = new Date(Date.UTC(y, m - 1 + delta, 1));
  const lastDay = new Date(
    Date.UTC(target.getUTCFullYear(), target.getUTCMonth() + 1, 0),
  ).getUTCDate();
  target.setUTCDate(Math.min(d, lastDay));
  return target.toISOString().slice(0, 10);
}

// Awal rentang tampilan: `months` sebelum bar terakhir, tidak lebih awal dari bar pertama.
export function rangeFrom(lastIso: string, months: number, firstIso: string): string {
  const from = addMonths(lastIso, -months);
  return from < firstIso ? firstIso : from;
}

export interface PriceStats {
  high52: number | null;
  low52: number | null;
  coversYear: boolean; // false jika riwayat yang tersimpan kurang dari ~1 tahun, jadi angka 52 minggu belum utuh.
  avgVolume30: number | null;
}

// `bars` harus berurutan dari lama ke baru (seperti hasil `get_history`).
export function computeStats(bars: BarRow[]): PriceStats {
  if (bars.length === 0) {
    return { high52: null, low52: null, coversYear: false, avgVolume30: null };
  }
  const last = bars[bars.length - 1].date;
  const yearStart = addMonths(last, -12);

  let high: number | null = null;
  let low: number | null = null;
  for (const b of bars) {
    if (b.date < yearStart) continue;
    const h = b.high ?? b.close;
    const l = b.low ?? b.close;
    if (high === null || h > high) high = h;
    if (low === null || l < low) low = l;
  }

  const vols = bars
    .slice(-30)
    .map((b) => b.volume)
    .filter((v): v is number => v != null);
  const avgVolume30 = vols.length ? vols.reduce((a, b) => a + b, 0) / vols.length : null;

  // Toleransi 10 hari: bar pertama yang tersedia tidak harus tepat setahun lalu.
  const coversYear = bars[0].date <= addDays(yearStart, 10);

  return { high52: high, low52: low, coversYear, avgVolume30 };
}

function addDays(iso: string, delta: number): string {
  const d = new Date(`${iso}T00:00:00Z`);
  d.setUTCDate(d.getUTCDate() + delta);
  return d.toISOString().slice(0, 10);
}