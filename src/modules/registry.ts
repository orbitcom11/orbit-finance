import { LayoutDashboard } from "lucide-react";
import { Dashboard } from "./Dashboard/Dashboard";

import type { ModuleDefinition, ModuleId } from "../types";

// Untuk menambah modul baru (News, Portfolio, dst.):
// 1. tambahkan id di ModuleId (types/module.ts)
// 2. buat folder + komponen di src/modules/<nama>/
// 3. tambahkan satu entri di array ini
export const modules: ModuleDefinition[] = [
  { id: "dashboard", label: "Dashboard", icon: LayoutDashboard, component: Dashboard },
];

export const moduleMap = Object.fromEntries(
  modules.map((m) => [m.id, m]),
) as Record<ModuleId, ModuleDefinition>;