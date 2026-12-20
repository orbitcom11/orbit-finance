import type { ReactNode } from "react";

import type { StockDetail } from "../../types";
import { 
  formatPrice, 
  formatVolume,
  computeStats, 
} from "../../lib";

type Stats = ReturnType<typeof computeStats>;

function Stat({ label, value, hint }: { label: string; value: ReactNode; hint?: string }) {
  return (
    <div className="stat" title={hint}>
      <dt>{label}</dt>
      <dd>{value}</dd>
    </div>
  );
}

interface StatsGridProps {
  quote: StockDetail["quote"] | null;
  currency: string;
  stats: Stats;
  hasBars: boolean; // Terdapat riwayat harga tersimpan (menentukan catatan "kurang dari 1 tahun").
}

export function StatsGrid({ quote: q, currency, stats, hasBars }: StatsGridProps) {
  const price = (v: number | null | undefined) => (v != null ? formatPrice(v, currency) : "-");
  const yearHint = stats.coversYear ? undefined : "Riwayat tersimpan belum mencapai 1 tahun";

  return (
    <>
      <dl className="stats">
        <Stat label="Tertinggi hari ini" value={price(q?.dayHigh)} />
        <Stat label="Terendah hari ini" value={price(q?.dayLow)} />
        <Stat label="Volume" value={q?.volume != null ? formatVolume(q.volume) : "-"} />
        <Stat label="Tertinggi 52 minggu" value={price(stats.high52)} hint={yearHint} />
        <Stat label="Terendah 52 minggu" value={price(stats.low52)} hint={yearHint} />
        <Stat
          label="Rata-rata volume 30 hari"
          value={stats.avgVolume30 != null ? formatVolume(stats.avgVolume30) : "-"}
        />
      </dl>
      {hasBars && !stats.coversYear && (
        <p className="muted small">
          Angka 52 minggu dihitung dari riwayat yang tersedia (kurang dari 1 tahun).
        </p>
      )}
    </>
  );
}