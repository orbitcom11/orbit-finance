import type { 
  ComponentProps, 
  ReactNode 
} from "react";

import { formatDate } from "../../lib/format";

import { PriceChart } from "./PriceChart";

type Bars = ComponentProps<typeof PriceChart>["bars"];

interface HistoryCardProps {
  bars: Bars;
  currency: string;
  loading: boolean; // Riwayat tersimpan yang masih dapat dimuat melalui database.
  syncing: boolean; // Menyinkronisasi riwayat harga ke provider sedang berjalan (terjadi pada proses pengambilan awal).
  busy: boolean; // Terdapat proses sinkronisasi atau muat ulang yang berjalan.
  error: unknown;
  onRetry: () => void;
  onReload: () => void;
}

export function HistoryCard({
  bars,
  currency,
  loading,
  syncing,
  busy,
  error,
  onRetry,
  onReload,
}: HistoryCardProps) {
  let overlay: ReactNode = null;
  if (bars.length === 0) {
    if (busy || loading) overlay = <p>Mengambil riwayat harga…</p>;
    else if (error)
      overlay = (
        <>
          <div className="stack">
            <p className="chg--down">Gagal mengambil riwayat harga: {String(error)}</p>
            <button type="button" onClick={onRetry}>
              Coba lagi
            </button>
          </div>
        </>
      );
    else overlay = <p className="muted">Belum ada riwayat harga untuk saham ini.</p>;
  }

  return (
    <>
      <div className="card">
        <PriceChart bars={bars} currency={currency} overlay={overlay} />
        <div className="card__foot">
          <span className="muted">
            {syncing && bars.length > 0 && "Menyegarkan data terbaru… "}
            {error != null && bars.length > 0 && (
              <span className="chg--down">Gagal menyegarkan: {String(error)} </span>
            )}
            {!busy &&
              !error &&
              bars.length > 0 &&
              `${bars.length.toLocaleString("id-ID")} hari perdagangan · ${formatDate(bars[0].date)} – ${formatDate(bars[bars.length - 1].date)}`}
          </span>
          <button type="button" disabled={busy} onClick={onReload}>
            Muat ulang seluruh riwayat
          </button>
        </div>
      </div>
    </>
  );
}