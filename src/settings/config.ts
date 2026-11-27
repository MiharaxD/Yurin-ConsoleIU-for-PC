import { useSyncExternalStore } from "react";
import { gravarConfig, lerConfig } from "../library/api";

// Preferências da interface, guardadas na tabela `config` do banco. Ausente = ligado.
export type Config = { sons: boolean; vibracao: boolean };
type Chave = keyof Config;

let config: Config = { sons: true, vibracao: true };
const ouvintes = new Set<() => void>();

function avisar() {
  ouvintes.forEach((ouvinte) => ouvinte());
}

export async function carregarConfig() {
  const salvo = await lerConfig();
  config = { sons: salvo.sons !== "0", vibracao: salvo.vibracao !== "0" };
  avisar();
}

export function getConfig(): Config {
  return config;
}

export async function definirConfig(chave: Chave, valor: boolean) {
  config = { ...config, [chave]: valor };
  avisar();
  await gravarConfig(chave, valor ? "1" : "0");
}

export function useConfig(): Config {
  return useSyncExternalStore(
    (ouvinte) => {
      ouvintes.add(ouvinte);
      return () => ouvintes.delete(ouvinte);
    },
    () => config,
  );
}
