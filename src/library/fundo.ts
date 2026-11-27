import { useSyncExternalStore } from "react";
import { urlDaArte, type Jogo } from "./api";

// Fundo cinemático: arte do jogo em foco (fundo/banner, ou a capa) e cor de destaque tirada da capa.
export type Fundo = { url: string | null };

let fundo: Fundo = { url: null };
const ouvintes = new Set<() => void>();

export function definirFundo(jogo: Jogo | null) {
  const url = jogo ? urlDaArte(jogo.banner ?? jogo.capa) : null;
  const cor = jogo?.cor ?? null;
  if (cor) document.documentElement.style.setProperty("--accent", cor);
  else document.documentElement.style.removeProperty("--accent");
  if (url === fundo.url) return;
  fundo = { url };
  ouvintes.forEach((ouvinte) => ouvinte());
}

export function useFundo(): Fundo {
  return useSyncExternalStore(
    (ouvinte) => {
      ouvintes.add(ouvinte);
      return () => ouvintes.delete(ouvinte);
    },
    () => fundo,
  );
}
