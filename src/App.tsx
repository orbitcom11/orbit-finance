import { moduleMap } from "./modules/registry";
import type { ModuleId } from "./types";

// Modul yang tampil saat aplikasi dibuka. 
// Saat modul kedua ditambahkan di registry, di sinilah state "modul aktif" dan menu/tab pemilih modul dipasang.
const DEFAULT_MODULE: ModuleId = "dashboard";

export default function App() {
  const ActiveModule = moduleMap[DEFAULT_MODULE].component;
  return <ActiveModule />;
}