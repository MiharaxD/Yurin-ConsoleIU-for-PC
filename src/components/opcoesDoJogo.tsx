import type { TFunction } from "i18next";
import { Download, FileSearch, ImageIcon, Info, Pencil, Play, Star } from "lucide-react";
import type { Jogo } from "../library/api";
import { buscarInformacoes } from "../library/ficha";
import { alternarFavorito, ehApp, ehLocal, iniciarJogo, instalarJogo, podeInstalar } from "../library/store";
import { abrirTela } from "../navigation/telas";
import type { ItemComOpcoes, Opcao } from "../navigation/opcoes";

/** Ação principal do jogo: instalar, jogar/abrir ou nenhuma (não instalado sem loja que instale). */
export function acaoPrincipal(jogo: Jogo, t: TFunction): Opcao | null {
  if (podeInstalar(jogo)) return { id: "instalar", rotulo: t("jogo.instalar"), icone: <Download />, acao: () => instalarJogo(jogo) };
  if (!jogo.instalado) return null;
  return { id: "jogar", rotulo: t(ehApp(jogo) ? "jogo.abrir" : "jogo.jogar"), icone: <Play />, acao: () => iniciarJogo(jogo) };
}

/**
 * Opções de um jogo ou app (cards, hub do Início): as mesmas ações da tela do jogo, menos remover,
 * que pede confirmação e fica só lá.
 */
export function opcoesDoJogo(jogo: Jogo, t: TFunction): ItemComOpcoes {
  return {
    titulo: jogo.titulo,
    opcoes: () => {
      const principal = acaoPrincipal(jogo, t);
      const lista: (Opcao | null)[] = [
        principal,
        { id: "detalhes", rotulo: t("jogo.detalhes"), icone: <Info />, acao: () => abrirTela({ tipo: "jogo", id: jogo.id }) },
        {
          id: "favorito",
          rotulo: t(jogo.favorito ? "jogo.desfavoritar" : "jogo.favoritar"),
          icone: <Star fill={jogo.favorito ? "currentColor" : "none"} />,
          acao: () => alternarFavorito(jogo),
        },
        { id: "arte", rotulo: t("jogo.mudarArte"), icone: <ImageIcon />, acao: () => abrirTela({ tipo: "arte", id: jogo.id }) },
        ehApp(jogo)
          ? null
          : { id: "informacoes", rotulo: t("jogo.buscarInformacoes"), icone: <FileSearch />, acao: () => buscarInformacoes(jogo, t) },
        ehLocal(jogo)
          ? { id: "editar", rotulo: t("jogo.editar"), icone: <Pencil />, acao: () => abrirTela({ tipo: "jogoManual", id: jogo.id, app: ehApp(jogo) }) }
          : null,
      ];
      return lista.filter((o): o is Opcao => o !== null);
    },
  };
}
