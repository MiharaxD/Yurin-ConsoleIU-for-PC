import type { TFunction } from "i18next";
import type { Jogo } from "./api";
import { buscarMetadados } from "./api";
import { formatarData, formatarLancamento, formatarTempo } from "./formato";
import { avisar, ehApp, origem, recarregar, textoDoErro } from "./store";

// Textos e ações do jogo usados pela tela do jogo (GamePage), pelo hub do Início e pelas opções do item.

/** Origem, tempo de jogo e última partida. */
export function detalhesDoJogo(jogo: Jogo, t: TFunction): string[] {
  return [origem(jogo), tempoDoJogo(jogo, t), ultimaVezDoJogo(jogo, t)].filter((x): x is string => x !== null);
}

export function tempoDoJogo(jogo: Jogo, t: TFunction): string | null {
  if (jogo.tempoJogado <= 0) return null;
  return t(ehApp(jogo) ? "jogo.tempoDeUso" : "jogo.tempoJogado", { tempo: formatarTempo(jogo.tempoJogado) });
}

export function ultimaVezDoJogo(jogo: Jogo, t: TFunction): string | null {
  return jogo.ultimaPartida ? t("jogo.ultimaVez", { data: formatarData(jogo.ultimaPartida) }) : null;
}

/** Metadados do IGDB: gêneros, lançamento e nota. */
export function fichaDoJogo(jogo: Jogo, t: TFunction): string[] {
  return [
    jogo.generos.join(", ") || null,
    jogo.lancamento ? t("jogo.lancamento", { data: formatarLancamento(jogo.lancamento) }) : null,
    jogo.nota !== null ? t("jogo.nota", { nota: jogo.nota }) : null,
  ].filter((x): x is string => x !== null);
}

/** Desenvolvedora e publicadora (a publicadora só quando difere). */
export function creditosDoJogo(jogo: Jogo, t: TFunction): string[] {
  return [
    jogo.desenvolvedora ? t("jogo.desenvolvedora", { nome: jogo.desenvolvedora }) : null,
    jogo.publicadora && jogo.publicadora !== jogo.desenvolvedora ? t("jogo.publicadora", { nome: jogo.publicadora }) : null,
  ].filter((x): x is string => x !== null);
}

/** Busca no IGDB (forçando, mesmo se já tentou) e recarrega a biblioteca. */
export async function buscarInformacoes(jogo: Jogo, t: TFunction) {
  avisar(t("jogo.buscandoInformacoes", { titulo: jogo.titulo }));
  try {
    await buscarMetadados(jogo.id);
    await recarregar();
    avisar(t("jogo.informacoesAtualizadas"));
  } catch (erro) {
    avisar(textoDoErro(erro));
  }
}
