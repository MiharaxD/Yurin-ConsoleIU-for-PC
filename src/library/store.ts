import { useSyncExternalStore } from "react";
import { listen } from "@tauri-apps/api/event";
import i18n from "../i18n";
import {
  completarArtes,
  completarMetadados,
  definirFavorito,
  iniciarJogoNoNucleo,
  importarContas,
  importarLojas,
  instalarJogoNoNucleo,
  listarEmuladores,
  listarJogos,
  temNucleo,
  type Emulador,
  type Jogo,
} from "./api";

type Estado = {
  jogos: Jogo[];
  /** Emuladores configurados (uma plataforma cada). */
  emuladores: Emulador[];
  /** Importação das lojas ou busca de arte em andamento. */
  atualizando: boolean;
  /** Mensagem curta exibida no rodapé (abrindo jogo, erro). */
  aviso: string | null;
};

let estado: Estado = { jogos: [], emuladores: [], atualizando: false, aviso: null };
const ouvintes = new Set<() => void>();
let timerAviso: number | undefined;

function mudar(parcial: Partial<Estado>) {
  estado = { ...estado, ...parcial };
  ouvintes.forEach((ouvinte) => ouvinte());
}

export function avisar(texto: string) {
  window.clearTimeout(timerAviso);
  mudar({ aviso: texto });
  timerAviso = window.setTimeout(() => mudar({ aviso: null }), 4000);
}

/** Texto do erro devolvido pelo núcleo: códigos conhecidos têm tradução em `erros.*`. */
import { textoDoErro } from "../i18n/erros";
export { textoDoErro };

export function useBiblioteca(): Estado {
  return useSyncExternalStore(
    (ouvinte) => {
      ouvintes.add(ouvinte);
      return () => ouvintes.delete(ouvinte);
    },
    () => estado,
  );
}

export function jogoPorId(id: string): Jogo | undefined {
  return estado.jogos.find((j) => j.id === id);
}

export function emuladorPorId(id: number): Emulador | undefined {
  return estado.emuladores.find((e) => e.id === id);
}

export async function recarregar() {
  const [jogos, emuladores] = await Promise.all([listarJogos(), listarEmuladores()]);
  mudar({ jogos, emuladores });
}

/** Origem exibida no card e na tela do jogo: a plataforma nas ROMs, a loja nos demais. */
export const origem = (jogo: Jogo) => jogo.plataforma ?? i18n.t(`lojas.${jogo.loja}`);

/** Mostra o que já está no banco, varre as lojas instaladas e as contas e completa a arte que falta (com chave configurada). */
export async function atualizarBiblioteca() {
  if (estado.atualizando) return;
  mudar({ atualizando: true });
  try {
    await recarregar();
    await importarLojas();
    await recarregar();
    // Conta sem rede ou com chave recusada não impede o resto: só avisa.
    await importarContas().catch((erro) => avisar(textoDoErro(erro)));
    await recarregar();
    if ((await completarArtes()) > 0) await recarregar();
    // Metadados por último: sem credenciais do IGDB o núcleo devolve 0 sem erro.
    if ((await completarMetadados().catch((erro) => (avisar(textoDoErro(erro)), 0))) > 0) await recarregar();
  } catch (erro) {
    console.error(erro);
    avisar(textoDoErro(erro));
  } finally {
    mudar({ atualizando: false });
  }
}

export async function iniciarJogo(jogo: Jogo) {
  if (!jogo.instalado) return;
  avisar(i18n.t("jogo.abrindo", { titulo: jogo.titulo }));
  try {
    await iniciarJogoNoNucleo(jogo.id);
    await recarregar();
  } catch (erro) {
    console.error(erro);
    avisar(i18n.t("jogo.erroAbrir", { titulo: jogo.titulo }));
  }
}

/** Lojas em que um jogo não instalado pode ser instalado pelo Yurin (abrindo a loja). */
const LOJAS_INSTALAVEIS = ["steam", "gog", "epic", "ubisoft"];
export const podeInstalar = (jogo: Jogo) => !jogo.instalado && LOJAS_INSTALAVEIS.includes(jogo.loja);

export async function instalarJogo(jogo: Jogo) {
  if (!podeInstalar(jogo)) return;
  avisar(i18n.t("jogo.abrindoLoja", { titulo: jogo.titulo, loja: i18n.t(`lojas.${jogo.loja}`) }));
  try {
    await instalarJogoNoNucleo(jogo.id);
  } catch (erro) {
    avisar(textoDoErro(erro));
  }
}

export async function alternarFavorito(jogo: Jogo) {
  try {
    await definirFavorito(jogo.id, !jogo.favorito);
    await recarregar();
  } catch (erro) {
    avisar(textoDoErro(erro));
  }
}

/** Apps (aba Apps) ficam fora da Biblioteca e das fileiras de jogos. */
export const ehApp = (jogo: Jogo) => jogo.loja === "app";
/** Itens com executável escolhido pelo usuário: editáveis e removíveis. */
export const ehLocal = (jogo: Jogo) => jogo.loja === "manual" || jogo.loja === "app";

/** Instalados, do jogado mais recentemente ao mais antigo. */
export function jogadosRecentemente(jogos: Jogo[]): Jogo[] {
  return jogos
    .filter((j) => j.instalado && j.ultimaPartida !== null)
    .sort((a, b) => (b.ultimaPartida ?? 0) - (a.ultimaPartida ?? 0));
}

// O núcleo avisa quando uma sessão de jogo termina (tempo de jogo atualizado).
if (temNucleo) {
  void listen("biblioteca-mudou", () => void recarregar());
}
