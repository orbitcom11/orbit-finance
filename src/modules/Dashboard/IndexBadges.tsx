// Lencana indeks yang dipakai di daftar saham dan halaman detail.
// Indeks yang paling informatif ditampilkan lebih dulu; IHSG (semua saham ikut) paling akhir.
const INDEX_PRIORITY = ["LQ45", "IDX30", "IDX80", "KOMPAS100"];

function rankIndex(code: string): number {
  if (code === "IHSG") return 1000;
  const i = INDEX_PRIORITY.indexOf(code);
  return i === -1 ? 100 : i;
}

interface Props {
  indices: string[];
  max?: number;
  
  titles?: Record<string, string>; // Keterangan per kode indeks (huruf besar), ditampilkan sebagai tooltip.
}

export function IndexBadges({ indices, max, titles }: Props) {
  const sorted = [...indices].sort((a, b) => rankIndex(a) - rankIndex(b) || a.localeCompare(b));
  const shown = max === undefined ? sorted : sorted.slice(0, max);
  const hidden = sorted.length - shown.length;
  return (
    <span title={sorted.join(", ")}>
      {shown.map((i) => (
        <span key={i} className="badge" title={titles?.[i]}>
          {i}
        </span>
      ))}
      {hidden > 0 && <span className="badge badge--more">+{hidden}</span>}
    </span>
  );
}