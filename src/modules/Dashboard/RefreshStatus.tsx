import { useMemo } from "react";

import type { StockRow } from "../../types";
import { formatClock } from "../../lib";
import type { useRefreshQuotes } from "../../hooks";

type RefreshReport = NonNullable<ReturnType<typeof useRefreshQuotes>["data"]>;

interface RefreshStatusProps {
  items: StockRow[] | undefined;
  refreshing: boolean;
  error: unknown;
  report: RefreshReport | undefined;
  onRefresh: () => void;
}

export function RefreshStatus({ items, refreshing, error, report, onRefresh }: RefreshStatusProps) {
  const lastFetched = useMemo(() => {
    const times = items?.flatMap((s) => (s.quote ? [s.quote.fetchedAt] : [])) ?? [];
    return times.length ? times.reduce((a, b) => (a > b ? a : b)) : null;
  }, [items]);
  const anyDelayed = items?.some((s) => s.quote?.isDelayed) ?? false;

  return (
    <div className="markets__status" role="status">
      <span>
        <StatusMessage
          refreshing={refreshing}
          error={error}
          report={report}
          lastFetched={lastFetched}
          anyDelayed={anyDelayed}
        />
      </span>
      <button type="button" disabled={refreshing || !items?.length} onClick={onRefresh}>
        Perbarui harga
      </button>
    </div>
  );
}

interface StatusMessageProps {
  refreshing: boolean;
  error: unknown;
  report: RefreshReport | undefined;
  lastFetched: string | null;
  anyDelayed: boolean;
}

// Satu pesan saja yang tampil, menurut prioritas: proses > error > rate limit > gagal > terakhir diperbarui.
function StatusMessage({ refreshing, error, report, lastFetched, anyDelayed }: StatusMessageProps) {
  if (refreshing) return <>Memperbarui harga…</>;
  if (error) return <span className="chg--down">Gagal memperbarui harga: {String(error)}</span>;
  if (report?.rateLimited) {
    return (
      <span className="chg--down">
        Penyedia data membatasi permintaan. Coba lagi beberapa saat lagi.
      </span>
    );
  }
  if (report && report.failed.length > 0) {
    return (
      <span
        className="chg--down"
        title={report.failed.map((f) => `${f.symbol}: ${f.reason}`).join("\n")}
      >
        {report.failed.length} saham gagal diperbarui (arahkan kursor untuk rincian)
      </span>
    );
  }
  return (
    <>
      {lastFetched
        ? `${anyDelayed ? "Harga tertunda · " : ""}diperbarui ${formatClock(lastFetched)}`
        : "Harga belum diambil"}
    </>
  );
}