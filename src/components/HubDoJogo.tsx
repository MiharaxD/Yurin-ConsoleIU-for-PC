import { useTranslation } from "react-i18next";
import { setFocus } from "@noriginmedia/norigin-spatial-navigation";
import { Clock, Ellipsis, FileSearch, ImageIcon, Pencil, Play } from "lucide-react";
import { ActionButton } from "./ActionButton";
import { FocusCard } from "./FocusCard";
import { Row } from "./Row";
import { acaoPrincipal, opcoesDoJogo } from "./opcoesDoJogo";
import { urlDaArte, type Jogo } from "../library/api";
import { buscarInformacoes, creditosDoJogo, fichaDoJogo, tempoDoJogo, ultimaVezDoJogo } from "../library/ficha";
import { definirFundo } from "../library/fundo";
import { ehApp, ehLocal } from "../library/store";
import { abrirOpcoesDe } from "../navigation/opcoes";
import { abrirTela } from "../navigation/telas";

// Hub do jogo selecionado na fileira do Início, aberto para baixo: Jogar, "…" (opções) e cartões
// com o que se sabe do jogo sem abri-lo. Usa as mesmas ações e textos da tela do jogo (GamePage).
export function HubDoJogo({ jogo, focoAcima }: { jogo: Jogo; focoAcima: string }) {
  const { t } = useTranslation();
  const principal = acaoPrincipal(jogo, t);
  const app = ehApp(jogo);
  const tempo = tempoDoJogo(jogo, t);
  const ultima = ultimaVezDoJogo(jogo, t);
  const ficha = fichaDoJogo(jogo, t);
  const creditos = creditosDoJogo(jogo, t);
  const capa = urlDaArte(jogo.capa ?? jogo.banner);
  const manterFundo = () => definirFundo(jogo);
  const detalhes = () => abrirTela({ tipo: "jogo", id: jogo.id });
  // ↑ nos botões volta sempre ao ladrilho do jogo, mesmo com a fileira ainda rolando.
  const subir = (direcao: string) => {
    if (direcao !== "up") return true;
    setFocus(focoAcima);
    return false;
  };

  return (
    <div className="hub">
      <div className="acoes">
        <ActionButton
          focusKey="hub-jogar"
          estilo="primaria"
          label={principal?.rotulo ?? t("jogo.naoInstalado")}
          icon={principal?.icone ?? <Play />}
          disabled={!principal}
          onArrowPress={subir}
          onSelect={() => principal?.acao()}
        />
        <ActionButton
          focusKey="hub-opcoes"
          estilo="secundaria"
          soIcone
          label={t("dicas.opcoes")}
          icon={<Ellipsis />}
          onArrowPress={subir}
          onSelect={() => abrirOpcoesDe(opcoesDoJogo(jogo, t))}
        />
      </div>

      <Row>
        <FocusCard
          label={t("hub.tempo")}
          focusKey="hub-tempo"
          variant="cartao-hub"
          onFocus={manterFundo}
          onSelect={detalhes}
        >
          <span className="cartao-hub-rotulo">
            <Clock />
            {t(app ? "hub.tempoDeUso" : "hub.tempo")}
          </span>
          <span className="cartao-hub-valor">{tempo ?? t(app ? "hub.nuncaAberto" : "hub.nuncaJogado")}</span>
          {ultima && <span className="card-sub">{ultima}</span>}
        </FocusCard>

        <FocusCard
          label={t("hub.artes")}
          focusKey="hub-artes"
          variant={capa ? "cartao-hub com-capa" : "cartao-hub"}
          onFocus={manterFundo}
          onSelect={() => abrirTela({ tipo: "arte", id: jogo.id })}
        >
          {capa && <img className="cartao-hub-capa" src={capa} alt="" loading="lazy" />}
          <span className="cartao-hub-rotulo">
            <ImageIcon />
            {t("hub.artes")}
          </span>
          <span className="card-sub">{t("hub.artesTexto")}</span>
        </FocusCard>

        {!app && (
          <FocusCard
            label={t("hub.informacoes")}
            focusKey="hub-informacoes"
            variant="cartao-hub"
            onFocus={manterFundo}
            onSelect={() => (ficha.length > 0 ? detalhes() : buscarInformacoes(jogo, t))}
          >
            <span className="cartao-hub-rotulo">
              <FileSearch />
              {t("hub.informacoes")}
            </span>
            {ficha.length > 0 ? (
              <>
                <span className="cartao-hub-valor pequeno">{ficha.join(" · ")}</span>
                {creditos[0] && <span className="card-sub">{creditos[0]}</span>}
              </>
            ) : (
              <span className="card-sub">{t("hub.semInformacoes")}</span>
            )}
          </FocusCard>
        )}

        {ehLocal(jogo) && (
          <FocusCard
            label={t("hub.manual")}
            focusKey="hub-manual"
            variant="cartao-hub"
            onFocus={manterFundo}
            onSelect={() => abrirTela({ tipo: "jogoManual", id: jogo.id, app })}
          >
            <span className="cartao-hub-rotulo">
              <Pencil />
              {t(app ? "hub.manualApp" : "hub.manual")}
            </span>
            <span className="card-sub">{t("hub.manualTexto")}</span>
          </FocusCard>
        )}
      </Row>
    </div>
  );
}
