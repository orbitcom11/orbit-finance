import { Minus, TrendingDown, TrendingUp } from "lucide-react";

import type { QuoteRow } from "../../types";
import { formatSigned } from "../../lib";

const ICONS = {
  up: TrendingUp,
  down: TrendingDown,
  flat: Minus,
} as const;

export function PriceChange({ quote }: { quote: QuoteRow | null }) {
  if (!quote || quote.changePct == null) return <span className="muted">-</span>;
  const dir = quote.changePct > 0 ? "up" : quote.changePct < 0 ? "down" : "flat";

  // Ikon dan tanda +/- menyertai warna agar tidak bergantung pada warna saja.
  const Icon = ICONS[dir];

  return (
    <span className={`chg chg--${dir}`}>
      <Icon size={14} aria-hidden="true" />
      {quote.changeAbs != null ? `${formatSigned(quote.changeAbs)} ` : ""}(
      {formatSigned(quote.changePct)}%)
    </span>
  );
}