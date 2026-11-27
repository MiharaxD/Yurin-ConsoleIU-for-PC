import { useSyncExternalStore } from "react";

// Área de transferência da aba Arquivos: itens copiados ou recortados esperando "Colar aqui" noutra pasta.
// Vale só dentro do Yurin (não usa a do Windows).
export type Area = { caminhos: string[]; mover: boolean } | null;

let area: Area = null;
const ouvintes = new Set<() => void>();

export function guardarNaArea(caminhos: string[], mover: boolean) {
  area = { caminhos, mover };
  ouvintes.forEach((ouvinte) => ouvinte());
}

export function limparArea() {
  if (!area) return;
  area = null;
  ouvintes.forEach((ouvinte) => ouvinte());
}

export function useArea(): Area {
  return useSyncExternalStore(
    (ouvinte) => {
      ouvintes.add(ouvinte);
      return () => ouvintes.delete(ouvinte);
    },
    () => area,
  );
}
