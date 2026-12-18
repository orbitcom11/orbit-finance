import type { useStockFilters } from "../../hooks";

type Filters = NonNullable<ReturnType<typeof useStockFilters>["data"]>;

interface StockToolbarProps {
  search: string;
  sector: string;
  index: string;
  filters: Filters | undefined;
  onSearchChange: (value: string) => void;
  onSectorChange: (value: string) => void;
  onIndexChange: (value: string) => void;
}

export function StockToolbar({
  search,
  sector,
  index,
  filters,
  onSearchChange,
  onSectorChange,
  onIndexChange,
}: StockToolbarProps) {
  return (
    <div className="markets__toolbar">
      <input
        type="search"
        placeholder="Cari kode, nama, singkatan, atau ISIN…"
        value={search}
        onChange={(e) => onSearchChange(e.target.value)}
      />
      <select value={sector} onChange={(e) => onSectorChange(e.target.value)}>
        <option value="">Semua sektor</option>
        {filters?.sectors.map((s) => (
          <option key={s.value} value={s.value}>
            {s.label}
          </option>
        ))}
      </select>
      <select value={index} onChange={(e) => onIndexChange(e.target.value)}>
        <option value="">Semua indeks</option>
        {filters?.indices.map((i) => (
          <option key={i.value} value={i.value}>
            {i.label}
          </option>
        ))}
      </select>
    </div>
  );
}