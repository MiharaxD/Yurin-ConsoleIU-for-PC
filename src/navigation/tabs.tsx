import type { ReactNode } from "react";
import { Folder, Globe, House, LayoutGrid, Library, Settings } from "lucide-react";

export type TabId = "inicio" | "biblioteca" | "apps" | "web" | "arquivos" | "configuracoes";

// Ordem das abas no topo (LB/RB percorrem nesta ordem). O rótulo vem de "abas.<id>" na tradução.
export const TABS: { id: TabId; icon: ReactNode }[] = [
  { id: "inicio", icon: <House /> },
  { id: "biblioteca", icon: <Library /> },
  { id: "apps", icon: <LayoutGrid /> },
  { id: "web", icon: <Globe /> },
  { id: "arquivos", icon: <Folder /> },
  { id: "configuracoes", icon: <Settings /> },
];
