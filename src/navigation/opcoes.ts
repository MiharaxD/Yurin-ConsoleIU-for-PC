import { useEffect, useRef, useSyncExternalStore, type ReactNode } from "react";
import { doesFocusableExist, getCurrentFocusKey, setFocus } from "@noriginmedia/norigin-spatial-navigation";

// Opções do item focado (botão Menu/Start, F2 ou clique direito), como o "clique direito" do console.
// O item registra, ao ganhar foco, o que oferecer; o painel (PainelOpcoes) mostra a lista e devolve o foco ao fechar.
// Itens que já têm painel próprio (linhas da aba Arquivos) passam `abrir` no lugar da lista.

export type Opcao = { id: string; rotulo: string; icone?: ReactNode; acao: () => void };

export type ItemComOpcoes = {
  titulo: string;
  opcoes?: () => Opcao[];
  abrir?: () => void;
};

type Focado = { chave: string; item: () => ItemComOpcoes };
type Aberto = { titulo: string; opcoes: Opcao[]; foco: string };

let focado: Focado | null = null;
let aberto: Aberto | null = null;
const ouvintes = new Set<() => void>();

function avisar() {
  ouvintes.forEach((ouvinte) => ouvinte());
}

function assinar(ouvinte: () => void) {
  ouvintes.add(ouvinte);
  return () => {
    ouvintes.delete(ouvinte);
  };
}

/** Chamado no `onFocus` do item; `item` é lido na hora de abrir (sempre com o estado atual). */
export function focarItemComOpcoes(chave: string, item: () => ItemComOpcoes) {
  focado = { chave, item };
  avisar();
}

/** Chamado no `onBlur`: só limpa se o item que saiu ainda é o registrado. */
export function sairDoItemComOpcoes(chave: string) {
  if (focado?.chave !== chave) return;
  focado = null;
  avisar();
}

/** Abre as opções do item focado; devolve `false` se ele não tem opções. */
export function abrirOpcoes(): boolean {
  if (aberto) {
    fecharOpcoes();
    return true;
  }
  return focado ? abrirOpcoesDe(focado.item()) : false;
}

/** Abre as opções de um item que não é o focado (ex.: botão "…" do hub do jogo). */
export function abrirOpcoesDe(item: ItemComOpcoes): boolean {
  if (item.abrir) {
    item.abrir();
    return true;
  }
  const opcoes = item.opcoes?.() ?? [];
  if (opcoes.length === 0) return false;
  aberto = { titulo: item.titulo, opcoes, foco: getCurrentFocusKey() };
  avisar();
  return true;
}

/** Fecha o painel e devolve o foco ao item (se ele ainda existe). */
export function fecharOpcoes() {
  if (!aberto) return;
  const { foco } = aberto;
  aberto = null;
  avisar();
  if (foco && doesFocusableExist(foco)) setFocus(foco);
}

/** Roda a opção escolhida com o painel já fechado (a ação pode abrir outra tela e mover o foco). */
export function escolherOpcao(opcao: Opcao) {
  fecharOpcoes();
  opcao.acao();
}

export function useOpcoesAbertas(): Aberto | null {
  return useSyncExternalStore(assinar, () => aberto);
}

/** O item focado tem opções (para a dica de botão). */
export function useTemOpcoes(): boolean {
  return useSyncExternalStore(assinar, () => focado !== null || aberto !== null);
}

/**
 * Liga um focável às opções: chamar `aoFocar`/`aoSair` no onFocus/onBlur do useFocusable e
 * `aoClicarDireito` no onContextMenu. Sem `item`, não registra nada.
 */
export function useOpcoesDoItem(chave: string, item?: () => ItemComOpcoes) {
  const atual = useRef(item);
  atual.current = item;
  useEffect(() => () => sairDoItemComOpcoes(chave), [chave]);
  const registrar = () => {
    if (atual.current) focarItemComOpcoes(chave, () => atual.current!());
  };
  return {
    tem: item !== undefined,
    aoFocar: registrar,
    aoSair: () => sairDoItemComOpcoes(chave),
    aoClicarDireito: (evento: { preventDefault: () => void }) => {
      if (!atual.current) return;
      evento.preventDefault();
      registrar();
      abrirOpcoes();
    },
  };
}
