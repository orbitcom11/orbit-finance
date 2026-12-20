import { formatDate } from "../lib";

export type CatalogKind =
  | "index"
  | "sector"
  | "board"
  | "sub_sector"
  | "industry"
  | "sub_industry"
  | "feature"
  | "other";

export const KIND_ORDER: (CatalogKind | "unknown")[] = [
  "index",
  "board",
  "sector",
  "sub_sector",
  "industry",
  "sub_industry",
  "feature",
  "other",
  "unknown",
];

export const KIND_LABELS: Record<CatalogKind | "unknown", string> = {
  index: "Indeks",
  board: "Papan",
  sector: "Sektor",
  sub_sector: "Sub-sektor",
  industry: "Industri",
  sub_industry: "Sub-industri",
  feature: "Fitur perdagangan",
  other: "Lainnya",
  unknown: "Belum diklasifikasikan",
};

// Satu label `catalog` beserta klasifikasinya. 
// Label yang punya beberapa jenis (misalnya "Bank") muncul sebagai beberapa entri; `kind` null = belum diklasifikasikan di file referensi.
export interface CatalogTagRef {
  tag: string;
  kind: CatalogKind | null;
  name: string | null;
  launchedAt: string | null; // YYYY-MM-DD
  description: string | null;
}

// Keterangan tooltip: nama (jika berbeda dari labelnya), tanggal peluncuran, lalu deskripsi.
export function tagTitle(t: CatalogTagRef): string | undefined {
  const parts = [
    t.name && t.name !== t.tag ? t.name : null,
    t.launchedAt ? `Diluncurkan ${formatDate(t.launchedAt)}` : null,
    t.description,
  ].filter(Boolean);
  return parts.length ? parts.join("\n") : undefined;
}

// Mengelompokkan label per jenis. 
// Label dengan beberapa jenis tampil di tiap kelompoknya.
export function groupCatalog(tags: CatalogTagRef[]) {
  return KIND_ORDER.map((key) => ({
    key,
    label: KIND_LABELS[key],
    tags: tags.filter((t) => (t.kind ?? "unknown") === key),
  })).filter((g) => g.tags.length > 0);
}

// Kode indeks (huruf besar) -> keterangan tooltip, dari entri berjenis `index`.
export function indexTitleMap(tags: CatalogTagRef[]): Record<string, string> {
  const out: Record<string, string> = {};
  for (const t of tags) {
    if (t.kind !== "index") continue;
    const title = tagTitle(t);
    if (title) out[t.tag.toUpperCase()] = title;
  }
  return out;
}