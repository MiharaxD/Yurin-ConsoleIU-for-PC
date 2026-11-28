import { useSyncExternalStore } from "react";
import { gravarConfig, lerConfig } from "../library/api";

// Preferências da interface, guardadas na tabela `config` do banco (chaves aceitas em CHAVES_CONFIG, no núcleo).
// Sons e vibração: ausente = ligado. Acessibilidade: ausente = desligado / tamanho normal.

export type TamanhoTexto = "normal" | "grande" | "maior";
export const TAMANHOS_TEXTO: TamanhoTexto[] = ["normal", "grande", "maior"];

/** Itens da barra do menu rápido, na ordem padrão. */
export const ITENS_BARRA = ["voltar", "yurin", "janelas", "teclado", "mudo"] as const;
export type ItemBarra = (typeof ITENS_BARRA)[number];
/** Itens que não podem ser ocultados (sempre há como chegar ao Yurin). */
export const ITENS_FIXOS: ItemBarra[] = ["yurin"];
export type Barra = { ordem: ItemBarra[]; ocultos: ItemBarra[] };

export type Config = {
  sons: boolean;
  vibracao: boolean;
  tamanhoTexto: TamanhoTexto;
  negrito: boolean;
  reduzirMovimento: boolean;
  altoContraste: boolean;
  barra: Barra;
};

type Interruptor = "sons" | "vibracao" | "negrito" | "reduzirMovimento" | "altoContraste";

/** Nome de cada preferência no banco. */
const CHAVES: Record<Interruptor | "tamanhoTexto" | "barra", string> = {
  sons: "sons",
  vibracao: "vibracao",
  negrito: "texto_negrito",
  reduzirMovimento: "reduzir_movimento",
  altoContraste: "alto_contraste",
  tamanhoTexto: "texto_tamanho",
  barra: "menu_barra",
};

const BARRA_PADRAO: Barra = { ordem: [...ITENS_BARRA], ocultos: [] };

let config: Config = {
  sons: true,
  vibracao: true,
  tamanhoTexto: "normal",
  negrito: false,
  reduzirMovimento: false,
  altoContraste: false,
  barra: BARRA_PADRAO,
};
const ouvintes = new Set<() => void>();

function avisar() {
  aplicarAcessibilidade(config);
  ouvintes.forEach((ouvinte) => ouvinte());
}

/** Acessibilidade vira atributos no <html>, lidos pelos tokens (src/styles/tokens.css). */
function aplicarAcessibilidade(c: Config) {
  const raiz = document.documentElement;
  if (c.tamanhoTexto === "normal") delete raiz.dataset.texto;
  else raiz.dataset.texto = c.tamanhoTexto;
  if (c.negrito) raiz.dataset.negrito = "";
  else delete raiz.dataset.negrito;
  if (c.reduzirMovimento) raiz.dataset.movimento = "reduzido";
  else delete raiz.dataset.movimento;
  if (c.altoContraste) raiz.dataset.contraste = "alto";
  else delete raiz.dataset.contraste;
}

/** Lê a barra salva; itens desconhecidos saem e itens novos entram no fim, para a lista nunca perder um item. */
function lerBarra(texto: string | undefined): Barra {
  if (!texto) return BARRA_PADRAO;
  try {
    const salvo = JSON.parse(texto) as Partial<Barra>;
    const valido = (item: unknown): item is ItemBarra => ITENS_BARRA.includes(item as ItemBarra);
    const ordem = (salvo.ordem ?? []).filter(valido);
    for (const item of ITENS_BARRA) if (!ordem.includes(item)) ordem.push(item);
    const ocultos = (salvo.ocultos ?? []).filter((item) => valido(item) && !ITENS_FIXOS.includes(item));
    return { ordem, ocultos };
  } catch {
    return BARRA_PADRAO;
  }
}

export async function carregarConfig() {
  const salvo = await lerConfig();
  const tamanho = salvo[CHAVES.tamanhoTexto] as TamanhoTexto | undefined;
  config = {
    sons: salvo[CHAVES.sons] !== "0",
    vibracao: salvo[CHAVES.vibracao] !== "0",
    tamanhoTexto: tamanho && TAMANHOS_TEXTO.includes(tamanho) ? tamanho : "normal",
    negrito: salvo[CHAVES.negrito] === "1",
    reduzirMovimento: salvo[CHAVES.reduzirMovimento] === "1",
    altoContraste: salvo[CHAVES.altoContraste] === "1",
    barra: lerBarra(salvo[CHAVES.barra]),
  };
  avisar();
}

export function getConfig(): Config {
  return config;
}

export async function definirConfig(chave: Interruptor, valor: boolean) {
  config = { ...config, [chave]: valor };
  avisar();
  await gravarConfig(CHAVES[chave], valor ? "1" : "0");
}

export async function definirTamanhoTexto(tamanho: TamanhoTexto) {
  config = { ...config, tamanhoTexto: tamanho };
  avisar();
  await gravarConfig(CHAVES.tamanhoTexto, tamanho);
}

export async function definirBarra(barra: Barra) {
  config = { ...config, barra };
  avisar();
  await gravarConfig(CHAVES.barra, JSON.stringify(barra));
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
