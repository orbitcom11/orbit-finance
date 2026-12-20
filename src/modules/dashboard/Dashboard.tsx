import { 
  useCallback, 
  useState, 
} from "react";

import { StockDetailPage } from "../StockDetail/StockDetailPage";
import { StockListPage } from "./StockListPage";

/**
 * Pintu masuk modul Dashboard (yang didaftarkan di registry): daftar saham + halaman detail.
 * Navigasi di antara keduanya ditangani di sini SAJA, bukan di App.tsx, sehingga modul berdiri sendiri dan cocok dengan `ModuleDefinition.component` (komponen tanpa props).
 * Kalau modul lain (misalnya Portfolio) nanti perlu membuka detail saham, tambahkan konteks navigasi bersama saat itu; untuk sekarang masih belum diperlukan.
 */
export function Dashboard() {
  const [selectedId, setSelectedId] = useState<number | null>(null);
  const back = useCallback(() => setSelectedId(null), []);

  return (
    <>
      {/* Daftar tetap terpasang (hanya disembunyikan) agar pencarian, filter, dan halaman tidak hilang saat kembali. */}
      <div hidden={selectedId !== null}>
        <StockListPage onSelect={setSelectedId} />
      </div>
      {selectedId !== null && <StockDetailPage key={selectedId} id={selectedId} onBack={back} />}
    </>
  );
}