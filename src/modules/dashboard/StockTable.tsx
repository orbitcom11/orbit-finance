import type { StockRow } from "../../types";
import { StockTableRow } from "./StockTableRow";

interface StockTableProps {
  items: StockRow[];
  stale: boolean; // Data halaman lama masih ditampilkan (redup) selama halaman baru dimuat.
}

export function StockTable({ items, stale }: StockTableProps) {
  return (
    <div className="markets__tablewrap" data-stale={stale || undefined}>
      <table>
        <thead>
          <tr>
            <th>Kode</th>
            <th>Nama</th>
            <th>Sektor</th>
            <th>Indeks</th>
            <th className="num">Harga</th>
            <th className="num">Perubahan</th>
            <th className="num">Volume</th>
          </tr>
        </thead>
        <tbody>
          {items.map((s) => (
            <StockTableRow key={s.id} stock={s} />
          ))}
        </tbody>
      </table>
    </div>
  );
}