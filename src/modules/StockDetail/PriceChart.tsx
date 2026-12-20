import { 
  useEffect, 
  useMemo, 
  useRef, 
  useState, 
  type ReactNode 
} from "react";
import {
  CandlestickSeries,
  ColorType,
  CrosshairMode,
  HistogramSeries,
  LineSeries,
  createChart,
  type IChartApi,
  type ISeriesApi,
  type MouseEventParams,
  type Time,
} from "lightweight-charts";

import { BarRow } from "../../types";
import { 
  formatDate, 
  formatPrice, 
  formatSigned, 
  formatVolume, 
} from "../../lib";
import { 
  RANGES, 
  rangeFrom, 
  type RangeId 
} from "../../lib";

type ChartKind = "candle" | "line";

function cssVar(el: HTMLElement, name: string, fallback: string): string {
  const v = getComputedStyle(el).getPropertyValue(name).trim();
  return v || fallback;
}

/** Waktu dari grafik -> "YYYY-MM-DD" (data kita memakai string tanggal, tetapi tipe bisa objek). */
function timeToIso(t: Time): string {
  if (typeof t === "string") return t;
  if (typeof t === "number") return new Date(t * 1000).toISOString().slice(0, 10);
  const m = String(t.month).padStart(2, "0");
  const d = String(t.day).padStart(2, "0");
  return `${t.year}-${m}-${d}`;
}

interface Props {
  bars: BarRow[]; // urut dari lama ke baru
  currency: string;
  /** Ditampilkan di atas grafik saat belum ada data (memuat, error, dst.). */
  overlay?: ReactNode;
}

export function PriceChart({ bars, currency, overlay }: Props) {
  const containerRef = useRef<HTMLDivElement>(null);
  const chartRef = useRef<IChartApi | null>(null);
  const candleRef = useRef<ISeriesApi<"Candlestick"> | null>(null);
  const lineRef = useRef<ISeriesApi<"Line"> | null>(null);
  const volumeRef = useRef<ISeriesApi<"Histogram"> | null>(null);
  const currencyRef = useRef(currency);
  currencyRef.current = currency;

  const [range, setRange] = useState<RangeId>("1T");
  const [kind, setKind] = useState<ChartKind>("candle");
  const [hoverDate, setHoverDate] = useState<string | null>(null);

  // Indeks cepat: tanggal -> posisi bar (untuk legenda dan perubahan harian).
  const indexByDate = useMemo(() => new Map(bars.map((b, i) => [b.date, i])), [bars]);

  // ---- Membuat grafik sekali ----
  useEffect(() => {
    const el = containerRef.current;
    if (!el) return;

    const chart = createChart(el, {
      autoSize: true,
      crosshair: { mode: CrosshairMode.Normal },
      rightPriceScale: { borderVisible: false },
      timeScale: { borderVisible: false, rightOffset: 4 },
      localization: {
        priceFormatter: (p: number) => formatPrice(p, currencyRef.current),
      },
    });
    const candle = chart.addSeries(CandlestickSeries, { borderVisible: false });
    const line = chart.addSeries(LineSeries, { lineWidth: 2, visible: false });
    const volume = chart.addSeries(HistogramSeries, {
      priceFormat: { type: "volume" },
      priceScaleId: "",
      lastValueVisible: false,
      priceLineVisible: false,
    });
    candle.priceScale().applyOptions({ scaleMargins: { top: 0.08, bottom: 0.24 } });
    volume.priceScale().applyOptions({ scaleMargins: { top: 0.82, bottom: 0 } });

    chartRef.current = chart;
    candleRef.current = candle;
    lineRef.current = line;
    volumeRef.current = volume;

    const applyTheme = () => {
      const up = cssVar(el, "--up", "#3ddc84");
      const down = cssVar(el, "--down", "#ff6b6b");
      const text = cssVar(el, "--muted", "#8b93a1");
      const border = cssVar(el, "--border", "#272b33");
      chart.applyOptions({
        layout: {
          background: { type: ColorType.Solid, color: "transparent" },
          textColor: text,
        },
        grid: { vertLines: { color: border }, horzLines: { color: border } },
      });
      candle.applyOptions({
        upColor: up,
        downColor: down,
        wickUpColor: up,
        wickDownColor: down,
      });
      line.applyOptions({ color: cssVar(el, "--accent", "#6f93ff") });
    };
    applyTheme();
    const media = window.matchMedia("(prefers-color-scheme: dark)");
    media.addEventListener("change", applyTheme);

    const onMove = (p: MouseEventParams<Time>) => {
      setHoverDate(p.time ? timeToIso(p.time) : null);
    };
    chart.subscribeCrosshairMove(onMove);

    return () => {
      media.removeEventListener("change", applyTheme);
      chart.unsubscribeCrosshairMove(onMove);
      chart.remove();
      chartRef.current = candleRef.current = lineRef.current = volumeRef.current = null;
    };
  }, []);

  // ---- Mengisi data ----
  useEffect(() => {
    const el = containerRef.current;
    if (!el || !candleRef.current || !lineRef.current || !volumeRef.current) return;
    const up = cssVar(el, "--up", "#3ddc84");
    const down = cssVar(el, "--down", "#ff6b6b");

    candleRef.current.setData(
      bars.map((b) => ({
        time: b.date as Time,
        open: b.open ?? b.close,
        high: b.high ?? b.close,
        low: b.low ?? b.close,
        close: b.close,
      })),
    );
    lineRef.current.setData(bars.map((b) => ({ time: b.date as Time, value: b.close })));
    volumeRef.current.setData(
      bars.map((b, i) => ({
        time: b.date as Time,
        value: b.volume ?? 0,
        // Hijau bila ditutup di atas penutupan sebelumnya (atau pembukaan jika tidak ada), merah sebaliknya.
        color: `${b.close >= (i > 0 ? bars[i - 1].close : (b.open ?? b.close)) ? up : down}66`,
      })),
    );
  }, [bars]);

  // ---- Jenis grafik ----
  useEffect(() => {
    candleRef.current?.applyOptions({ visible: kind === "candle" });
    lineRef.current?.applyOptions({ visible: kind === "line" });
  }, [kind]);

  // ---- Rentang tampilan ----
  useEffect(() => {
    const chart = chartRef.current;
    if (!chart || bars.length === 0) return;
    const months = RANGES.find((r) => r.id === range)?.months ?? null;
    if (months === null) {
      chart.timeScale().fitContent();
      return;
    }
    const first = bars[0].date;
    const last = bars[bars.length - 1].date;
    chart.timeScale().setVisibleRange({
      from: rangeFrom(last, months, first) as Time,
      to: last as Time,
    });
  }, [range, bars]);

  // ---- Legenda: bar yang disorot, atau bar terakhir ----
  const legendIdx = hoverDate != null ? indexByDate.get(hoverDate) : undefined;
  const legendBar = bars[legendIdx ?? bars.length - 1];
  const prevClose = legendBar
    ? bars[(legendIdx ?? bars.length - 1) - 1]?.close ?? null
    : null;
  const chg = legendBar && prevClose ? legendBar.close - prevClose : null;
  const chgPct = chg != null && prevClose ? (chg / prevClose) * 100 : null;
  const dir = chg == null ? "flat" : chg > 0 ? "up" : chg < 0 ? "down" : "flat";

  return (
    <div className="pchart">
      <div className="pchart__toolbar">
        <div className="seg" role="group" aria-label="Rentang waktu">
          {RANGES.map((r) => (
            <button
              key={r.id}
              type="button"
              title={r.title}
              aria-pressed={range === r.id}
              onClick={() => setRange(r.id)}
            >
              {r.label}
            </button>
          ))}
        </div>
        <div className="seg" role="group" aria-label="Jenis grafik">
          <button type="button" aria-pressed={kind === "candle"} onClick={() => setKind("candle")}>
            Candle
          </button>
          <button type="button" aria-pressed={kind === "line"} onClick={() => setKind("line")}>
            Garis
          </button>
        </div>
      </div>

      <div className="pchart__legend" aria-live="off">
        {legendBar ? (
          <>
            <span className="muted">{formatDate(legendBar.date)}</span>
            {kind === "candle" && (
              <>
                <span>
                  <i>B</i> {formatPrice(legendBar.open ?? legendBar.close, currency)}
                </span>
                <span>
                  <i>T</i> {formatPrice(legendBar.high ?? legendBar.close, currency)}
                </span>
                <span>
                  <i>R</i> {formatPrice(legendBar.low ?? legendBar.close, currency)}
                </span>
              </>
            )}
            <span>
              <i>P</i> {formatPrice(legendBar.close, currency)}
            </span>
            {chg != null && chgPct != null && (
              <span className={`chg--${dir}`}>
                {formatSigned(chg)} ({formatSigned(chgPct)}%)
              </span>
            )}
            {legendBar.volume != null && (
              <span className="muted">Vol {formatVolume(legendBar.volume)}</span>
            )}
          </>
        ) : (
          <span className="muted">&nbsp;</span>
        )}
      </div>

      <div className="pchart__canvas">
        <div ref={containerRef} className="pchart__chart" />
        {overlay && <div className="pchart__overlay">{overlay}</div>}
      </div>
    </div>
  );
}