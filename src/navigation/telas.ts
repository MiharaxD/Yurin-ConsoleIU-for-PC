import { useSyncExternalStore } from "react";
import { doesFocusableExist, getCurrentFocusKey, setFocus } from "@noriginmedia/norigin-spatial-navigation";

// Telas empilhadas sobre a aba atual (B volta um nível). Ao voltar, o foco retorna ao item que abriu a tela,
// desde que ele tenha focusKey fixo (ex.: cards de jogo).
export type Tela =
  | { tipo: "jogo"; id: string }
  | { tipo: "arte"; id: string }
  /** Sem `id`, cria; `executavel` vem preenchido quando o jogo é adicionado pela aba Arquivos. */
  | { tipo: "jogoManual"; id?: string; app?: boolean; executavel?: string }
  /** Lista dos emuladores configurados. */
  | { tipo: "emuladores" }
  /** Escolha do perfil pronto antes de cadastrar um emulador. */
  | { tipo: "perfilEmulador" }
  /** Formulário: `id` edita; sem `id`, cria a partir do `perfil`. */
  | { tipo: "emulador"; id?: number; perfil?: string }
  /** ROMs de um emulador (uma plataforma). */
  | { tipo: "plataforma"; id: number }
  /** Telas de sistema em Configurações. */
  | { tipo: "sistema"; secao: SecaoSistema }
  /** Pasta aberta na aba Arquivos; `foco` é o caminho do item a focar (ao subir uma pasta). */
  | { tipo: "pasta"; caminho: string; foco?: string };

export type SecaoSistema = "audio" | "rede" | "tela" | "energia";

type Entrada = { tela: Tela; focoAnterior: string };

let pilha: Entrada[] = [];
let focoPendente: string | null = null;
const ouvintes = new Set<() => void>();

function avisar() {
  ouvintes.forEach((ouvinte) => ouvinte());
}

/** `focoAnterior`: item que recebe o foco ao voltar (padrão: o focado agora). */
export function abrirTela(tela: Tela, focoAnterior = getCurrentFocusKey()) {
  focoPendente = null;
  pilha = [...pilha, { tela, focoAnterior }];
  avisar();
}

/** Troca a tela do topo (ex.: depois de criar um jogo, a tela de formulário vira a tela do jogo). */
export function substituirTela(tela: Tela) {
  const topo = pilha.at(-1);
  if (!topo) return abrirTela(tela);
  pilha = [...pilha.slice(0, -1), { tela, focoAnterior: topo.focoAnterior }];
  avisar();
}

/** Volta um nível; devolve `false` se não havia tela empilhada. */
export function voltarTela(): boolean {
  const topo = pilha.at(-1);
  if (!topo) return false;
  pilha = pilha.slice(0, -1);
  focoPendente = topo.focoAnterior;
  avisar();
  return true;
}

export function limparTelas() {
  if (pilha.length === 0) return;
  pilha = [];
  focoPendente = null;
  avisar();
}

/**
 * Foco inicial de uma página que pode ficar sob uma tela empilhada: ao voltar, devolve o foco ao item que
 * abriu a tela; senão, aplica o foco padrão da página. Chamar no efeito de montagem da página (os focáveis
 * filhos já estão registrados). O pendente é limpo no próximo ciclo para sobreviver ao efeito duplo do StrictMode.
 */
export function focarInicial(padrao: () => void) {
  const foco = focoPendente;
  if (foco && doesFocusableExist(foco)) {
    setFocus(foco);
    setTimeout(() => {
      if (focoPendente === foco) focoPendente = null;
    }, 0);
  } else {
    padrao();
  }
}

// B/Esc primeiro passa pelo interceptador mais recente (ex.: um painel aberto se fecha em vez de sair da tela).
const interceptadores: (() => boolean)[] = [];

/** Registra quem trata o "voltar" antes da pilha; devolve a função que remove o registro. */
export function interceptarVoltar(tratar: () => boolean) {
  interceptadores.push(tratar);
  avisar();
  return () => {
    const i = interceptadores.lastIndexOf(tratar);
    if (i >= 0) interceptadores.splice(i, 1);
    avisar();
  };
}

/** Há painel aberto que fecha com B (para a dica de voltar). */
export function useTemInterceptador(): boolean {
  return useSyncExternalStore(
    (ouvinte) => {
      ouvintes.add(ouvinte);
      return () => ouvintes.delete(ouvinte);
    },
    () => interceptadores.length > 0,
  );
}

/** `true` se algum interceptador tratou o "voltar". */
export function consumirVoltar(): boolean {
  return interceptadores.at(-1)?.() ?? false;
}

export function useTelaAtual(): Tela | undefined {
  return useSyncExternalStore(
    (ouvinte) => {
      ouvintes.add(ouvinte);
      return () => ouvintes.delete(ouvinte);
    },
    () => pilha.at(-1)?.tela,
  );
}
