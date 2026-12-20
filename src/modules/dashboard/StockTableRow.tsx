import type { StockRow } from "../../types";
import { formatPrice, formatVolume } from "../../lib";

import { IndexBadges } from "./IndexBadges";
import { PriceChange } from "./PriceChange";
import { VerifyMark } from "./VerifyMark";

// Lencana indeks yang ditampilkan di tabel; sisanya diringkas menjadi "+N" (daftar lengkap ada di tooltip dan di halaman detail). 
// Tanpa batas ini, saham seperti BBCA menampilkan 20+ lencana di satu baris.
const MAX_INDEX_BADGES = 3;

interface StockTableRowProps {
  stock: StockRow;
  onSelect: (id: number) => void;
}

export function StockTableRow({ stock: s, onSelect }: StockTableRowProps) {
  return (
    <tr className="row--clickable" onClick={() => onSelect(s.id)}>
      <td className="mono strong">
        {/* Tombol ini membuat baris bisa dijangkau lewat keyboard (Enter). Kliknya naik ke <tr>,
            jadi tidak perlu handler sendiri (kalau ada, onSelect terpanggil dua kali). */}
        <button type="button" className="linklike" title="Buka detail">
          {s.symbol}
        </button>{" "}
        <VerifyMark stock={s} />
      </td>
      <td>
        <div>{s.shortName ?? s.name}</div>
        <div className="markets__sub">
          {[s.shortName ? s.name : null, ...s.aliases].filter(Boolean).join(" · ")}
        </div>
      </td>
      <td className="num strong">
        {s.quote ? formatPrice(s.quote.price, s.currency) : <span className="muted">-</span>}
      </td>
      <td className="num">
        <PriceChange quote={s.quote} />
      </td>
      <td className="num muted">
        {s.quote?.volume != null ? formatVolume(s.quote.volume) : "-"}
      </td>
      <td>
        {s.sector ?? "-"}
        {s.subSector && <span className="muted"> · {s.subSector}</span>}
      </td>
      <td>
        <IndexBadges indices={s.indices} max={MAX_INDEX_BADGES} />
      </td>
    </tr>
  );
}