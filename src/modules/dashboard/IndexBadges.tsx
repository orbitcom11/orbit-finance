const MAX_INDEX_BADGES = 3;

// Indeks yang paling informatif ditampilkan lebih dulu; IHSG (semua saham ikut) paling akhir.
const INDEX_PRIORITY = ["LQ45", "IDX30", "IDX80", "KOMPAS100"];

function rankIndex(code: string): number {
  if (code === "IHSG") return 1000;
  const i = INDEX_PRIORITY.indexOf(code);
  return i === -1 ? 100 : i;
}

export function IndexBadges({ indices }: { indices: string[] }) {
  const sorted = [...indices].sort((a, b) => rankIndex(a) - rankIndex(b) || a.localeCompare(b));
  const shown = sorted.slice(0, MAX_INDEX_BADGES);
  const hidden = sorted.length - shown.length;
  return (
    <span title={sorted.join(", ")}>
      {shown.map((i) => (
        <span key={i} className="badge">
          {i}
        </span>
      ))}
      {hidden > 0 && <span className="badge badge--more">+{hidden}</span>}
    </span>
  );
}