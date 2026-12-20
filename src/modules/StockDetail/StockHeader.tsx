import type { StockDetail } from "../../types";
import {
    formatClock,
    formatPrice,
} from "../../lib/format";

import { PriceChange } from "../dashboard/PriceChange";

export function StockHeader({ detail: d }: { detail: StockDetail }) {
    const q = d.quote ?? null;
    return (
        <>
            <header className="detail__head">
                <div>
                    <h1>
                        <span className="mono">{d.symbol}</span>
                        <span className="detail__name">{d.shortName ?? d.name}</span>
                    </h1>
                    <p className="muted">
                        {[d.shortName ? d.name : null, ...d.aliases].filter(Boolean).join(" · ")}
                    </p>
                </div>
                <div className="detail__price">
                    <div className="detail__big">
                        {q ? formatPrice(q.price, d.currency) : <span className="muted">-</span>}
                        <span className="muted detail__cur"> {d.currency}</span>
                    </div>
                    <PriceChange quote={q} />
                    <p className="muted detail__asof">
                        {q
                            ? `${q.isDelayed ? "Tertunda · " : ""}diperbarui ${formatClock(q.fetchedAt)} · ${q.source}`
                            : "Harga belum diambil"}
                    </p>
                </div>
            </header>
        </>
    );
}