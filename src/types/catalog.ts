export type CatalogKind =
  | "index"
  | "sector"
  | "board"
  | "sub_sector"
  | "industry"
  | "sub_industry"
  | "feature"
  | "other";

// Satu label `catalog` beserta klasifikasinya. 
// Label yang punya beberapa jenis (misalnya "Bank") muncul sebagai beberapa entri; `kind` null = belum diklasifikasikan di file referensi.
export interface CatalogTagRef {
  tag: string;
  kind: CatalogKind | null;
  name: string | null;
  launchedAt: string | null; // YYYY-MM-DD
  description: string | null;
}