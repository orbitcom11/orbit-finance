import type { StockRow } from "../../types";
import { formatPrice, formatVolume } from "../../lib";
import { IndexBadges } from "./IndexBadges";
import { PriceChange } from "./PriceChange";
import { VerifyMark } from "./VerifyMark";

export function StockTableRow({ stock: s }: { stock: StockRow }) {
  return (
    <tr>
      <td className="mono strong">
        {s.symbol} <VerifyMark stock={s} />
      </td>
      <td>
        <div>{s.shortName ?? s.name}</div>
        <div className="markets__sub">
          {[s.shortName ? s.name : null, ...s.aliases].filter(Boolean).join(" · ")}
        </div>
      </td>
      <td>
        {s.sector ?? "-"}
        {s.subSector && <span className="muted"> · {s.subSector}</span>}
      </td>
      <td>
        <IndexBadges indices={s.indices} />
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
    </tr>
  );
}