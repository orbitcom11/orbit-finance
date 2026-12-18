import { Check, Circle } from "lucide-react";

import type { StockRow } from "../../types";
import { formatDate } from "../../lib";

export function VerifyMark({ stock }: { stock: StockRow }) {
  return stock.verifiedAt ? (
    <span
      className="vmark vmark--ok"
      title={`Diverifikasi ${formatDate(stock.verifiedAt)}`}
      aria-label="Terverifikasi"
    >
      <Check size={14} strokeWidth={3} aria-hidden="true" />
    </span>
  ) : (
    <span className="vmark" title="Belum diverifikasi" aria-label="Belum diverifikasi">
      <Circle size={12} aria-hidden="true" />
    </span>
  );
}