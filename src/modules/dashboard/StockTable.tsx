import type { StockRow } from "../../types";

import { StockTableRow } from "./StockTableRow";

interface StockTableProps {
  items: StockRow[];
  stale: boolean; // Data halaman lama masih ditampilkan (redup) selama halaman baru dimuat.
  onSelect: (id: number) => void;
}

export function StockTable({ items, stale, onSelect }: StockTableProps) {
  return (
    <div className="markets__tablewrap" data-stale={stale || undefined}>
      <table>
        <thead>
          <tr>
            <th>Kode</th>
            <th>Nama</th>
            <th className="num">Harga</th>
            <th className="num">Perubahan</th>
            <th className="num">Volume</th>
            <th>Sektor</th>
            <th>Indeks</th>
          </tr>
        </thead>
        <tbody>
          {items.map((s) => (
            <StockTableRow key={s.id} stock={s} onSelect={onSelect} />
          ))}
        </tbody>
      </table>
    </div>
  );
}