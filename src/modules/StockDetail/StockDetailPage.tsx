import { 
  useEffect, 
  useMemo, 
  useRef, 
} from "react";

import { computeStats } from "../../lib";
import {
  useEnsureHistory,
  useHistory,
  useRefreshQuotes,
  useReloadFullHistory,
  useStockDetail,
  useEscapeKey,
} from "../../hooks";

import { CompanyProfile } from "./CompanyProfile";
import { HistoryCard } from "./HistoryChart";
import { StatsGrid } from "./StatsGrid";
import { StockHeader } from "./StockHeader";

export function StockDetailPage({ id, onBack }: { id: number; onBack: () => void }) {
  const detail = useStockDetail(id);
  const history = useHistory(id);
  const ensure = useEnsureHistory(id);
  const reloadFull = useReloadFullHistory(id);
  const { mutate: refreshQuotes } = useRefreshQuotes();
  const { mutate: ensureHistory } = ensure;

  // Saat halaman dibuka: segarkan harga dan pastikan riwayat ada. 
  // Penjaga `started` mencegah pemanggilan ganda oleh React StrictMode di mode dev.
  const started = useRef<number | null>(null);
  useEffect(() => {
    if (started.current === id) return;
    started.current = id;
    ensureHistory({});
    refreshQuotes({ ids: [id] });
  }, [id, ensureHistory, refreshQuotes]);

  // Esc = kembali ke daftar (list stocks beranda).
  useEscapeKey(onBack);

  const bars = useMemo(() => history.data ?? [], [history.data]);
  const stats = useMemo(() => computeStats(bars), [bars]);

  const d = detail.data;
  const busy = ensure.isPending || reloadFull.isPending;
  const syncError = ensure.error ?? reloadFull.error;

  return (
    <>
      <section className="detail">
        <button type="button" className="detail__back" onClick={onBack}>
          ← Daftar saham
        </button>

        {detail.isError && <p className="chg--down">Gagal memuat detail: {String(detail.error)}</p>}
        {detail.isPending && <p className="muted">Memuat…</p>}

        {d && (
          <>
            <StockHeader detail={d} />
            <HistoryCard
              bars={bars}
              currency={d.currency}
              loading={history.isPending}
              syncing={ensure.isPending}
              busy={busy}
              error={syncError}
              onRetry={() => ensureHistory({ force: true })}
              onReload={() => reloadFull.mutate()}
            />
            <StatsGrid quote={d.quote ?? null} currency={d.currency} stats={stats} hasBars={bars.length > 0} />
            <CompanyProfile detail={d} />
          </>
        )}
      </section>
    </>
  );
}