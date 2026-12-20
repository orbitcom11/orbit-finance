import { 
  useEffect, 
  useState, 
} from "react";

import { 
  useDebouncedValue, 
  useRefreshQuotes, 
  useStockFilters, 
  useStocks, 
} from "../../hooks";

import { Pagination } from "./Pagination";
import { RefreshStatus } from "./RefreshStatus";
import { StockTable } from "./StockTable";
import { StockToolbar } from "./StockToolbar";

const PAGE_SIZE = 25;

export function StockListPage({ onSelect }: { onSelect: (id: number) => void }) {
  const [search, setSearch] = useState("");
  const [sector, setSector] = useState("");
  const [index, setIndex] = useState("");
  const [page, setPage] = useState(1);

  const debouncedSearch = useDebouncedValue(search);
  const filters = useStockFilters();
  const stocks = useStocks({
    query: debouncedSearch || undefined,
    sector: sector || undefined,
    index: index || undefined,
    page,
    pageSize: PAGE_SIZE,
  });
  const { mutate: refreshQuotes, isPending: refreshing, data: report, error: refreshError } =
    useRefreshQuotes();

  const items = stocks.data?.items;
  const idsKey = items?.map((s) => s.id).join(",") ?? "";

  // Setiap halaman/hasil pencarian baru tampil, ambil harga terbarunya.
  // `isPlaceholderData` mencegah mengambil harga untuk halaman lama saat halaman baru dimuat.
  useEffect(() => {
    if (idsKey && !stocks.isPlaceholderData) {
      refreshQuotes({ ids: idsKey.split(",").map(Number) });
    }
  }, [idsKey, stocks.isPlaceholderData, refreshQuotes]);

  const total = stocks.data?.total ?? 0;
  const totalPages = Math.max(1, Math.ceil(total / PAGE_SIZE));

  // Mengubah filter selalu kembali ke halaman 1.
  const withPageReset = (set: (v: string) => void) => (v: string) => {
    set(v);
    setPage(1);
  };

  return (
    <>
      <section className="markets">
        <header className="markets__header">
          <h1>Saham Indonesia</h1>
          <span className="markets__count">
            {stocks.data ? `${total.toLocaleString("id-ID")} saham` : ""}
          </span>
        </header>

        <StockToolbar
          search={search}
          sector={sector}
          index={index}
          filters={filters.data}
          onSearchChange={withPageReset(setSearch)}
          onSectorChange={withPageReset(setSector)}
          onIndexChange={withPageReset(setIndex)}
        />

        <RefreshStatus
          items={items}
          refreshing={refreshing}
          error={refreshError}
          report={report}
          onRefresh={() => items && refreshQuotes({ ids: items.map((s) => s.id), force: true })}
        />

        {stocks.isError && (
          <p className="markets__state markets__state--error">
            Gagal memuat data: {String(stocks.error)}
          </p>
        )}

        {stocks.isPending && <p className="markets__state">Memuat…</p>}

        {items && items.length === 0 && <p className="markets__state">Tidak ada saham yang cocok.</p>}

        {items && items.length > 0 && (
          <StockTable items={items} stale={stocks.isPlaceholderData} onSelect={onSelect} />
        )}

        <Pagination
          page={page}
          totalPages={totalPages}
          onPrev={() => setPage((p) => p - 1)}
          onNext={() => setPage((p) => p + 1)}
        />
      </section>
    </>
  );
}