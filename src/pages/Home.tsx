import { useEffect } from "react";
import { useTranslation } from "react-i18next";
import { invoke } from "@tauri-apps/api/core";
import { FocusContext, setFocus, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { Info, LayoutGrid, LibraryBig, LogOut, Play, Settings2 } from "lucide-react";
import { ActionButton } from "../components/ActionButton";
import { EmuladorCard } from "../components/EmuladorCard";
import { FocusCard } from "../components/FocusCard";
import { GameCard } from "../components/GameCard";
import { Row } from "../components/Row";
import { TABS, type TabId } from "../navigation/tabs";
import { abrirTela, focarInicial } from "../navigation/telas";
import { urlDaArte } from "../library/api";
import { definirFundo } from "../library/fundo";
import { ehApp, iniciarJogo, jogadosRecentemente, origem, useBiblioteca } from "../library/store";

type Props = {
  onOpenTab: (tab: TabId) => void;
};

/** Quantos instalados a fileira do Início mostra antes do card "Ver biblioteca". */
const MAX_FILEIRA = 11;

export function Home({ onOpenTab }: Props) {
  const { t } = useTranslation();
  const { jogos: todos, emuladores } = useBiblioteca();
  const jogos = todos.filter((j) => !ehApp(j));
  // Apps usados por último primeiro.
  const apps = todos.filter(ehApp).sort((a, b) => (b.ultimaPartida ?? 0) - (a.ultimaPartida ?? 0));
  const { ref, focusKey, focusSelf } = useFocusable({ focusKey: "home", saveLastFocusedChild: true });

  const instalados = jogos.filter((j) => j.instalado);
  const recentes = jogadosRecentemente(jogos);
  const favoritos = jogos.filter((j) => j.favorito);
  const destaque = recentes[0] ?? instalados[0];
  const temDestaque = destaque !== undefined;

  // Com jogo em destaque, o foco começa no "Jogar"; sem jogos, nos atalhos.
  useEffect(() => {
    focarInicial(() => (temDestaque ? setFocus("jogar-destaque") : focusSelf()));
  }, [temDestaque, focusSelf]);

  const logo = destaque ? urlDaArte(destaque.logo) : null;

  return (
    <FocusContext.Provider value={focusKey}>
      <section ref={ref} className="page">
        {destaque ? (
          <div className="hero">
            <p className="hero-eyebrow">{t(recentes.length > 0 ? "inicio.continuar" : "inicio.destaque")}</p>
            {logo ? <img className="hero-logo" src={logo} alt={destaque.titulo} /> : <h1>{destaque.titulo}</h1>}
            <p>{origem(destaque)}</p>
            <div className="acoes">
              <ActionButton
                focusKey="jogar-destaque"
                label={t("jogo.jogar")}
                icon={<Play />}
                onSelect={() => iniciarJogo(destaque)}
              />
              <ActionButton
                estilo="secundaria"
                label={t("jogo.detalhes")}
                icon={<Info />}
                onSelect={() => abrirTela({ tipo: "jogo", id: destaque.id })}
              />
            </div>
          </div>
        ) : (
          <div className="hero">
            <h1>{t("inicio.vazioTitulo")}</h1>
            <p>{t("inicio.vazioTexto")}</p>
          </div>
        )}

        {recentes.length > 0 && (
          <Row title={t("inicio.continuar")}>
            {recentes.map((jogo) => (
              <GameCard key={jogo.id} grupo="continuar" jogo={jogo} formato="wide" />
            ))}
          </Row>
        )}

        {favoritos.length > 0 && (
          <Row title={t("inicio.favoritos")}>
            {favoritos.map((jogo) => (
              <GameCard key={jogo.id} grupo="favoritos" jogo={jogo} formato="wide" />
            ))}
          </Row>
        )}

        {instalados.length > 0 && (
          <Row title={t("inicio.instalados")}>
            {instalados.slice(0, MAX_FILEIRA).map((jogo) => (
              <GameCard key={jogo.id} grupo="instalados" jogo={jogo} formato="wide" />
            ))}
            <FocusCard label={t("inicio.verBiblioteca")} icon={<LibraryBig />} onSelect={() => onOpenTab("biblioteca")} />
          </Row>
        )}

        {emuladores.length > 0 && (
          <Row title={t("inicio.emuladores")}>
            {emuladores.map((emulador) => (
              <EmuladorCard
                key={emulador.id}
                grupo="emuladores-inicio"
                emulador={emulador}
                onSelect={() => abrirTela({ tipo: "plataforma", id: emulador.id })}
              />
            ))}
            <FocusCard
              label={t("inicio.gerenciarEmuladores")}
              icon={<Settings2 />}
              onFocus={() => definirFundo(null)}
              onSelect={() => abrirTela({ tipo: "emuladores" })}
            />
          </Row>
        )}

        {apps.length > 0 && (
          <Row title={t("inicio.apps")}>
            {apps.slice(0, MAX_FILEIRA).map((app) => (
              <GameCard key={app.id} grupo="apps-inicio" jogo={app} formato="wide" />
            ))}
            <FocusCard label={t("inicio.verApps")} icon={<LayoutGrid />} onSelect={() => onOpenTab("apps")} />
          </Row>
        )}

        <Row title={t("inicio.atalhos")}>
          {TABS.filter((tab) => tab.id !== "inicio").map((tab) => (
            <FocusCard
              key={tab.id}
              label={t(`abas.${tab.id}`)}
              icon={tab.icon}
              onFocus={() => definirFundo(null)}
              onSelect={() => onOpenTab(tab.id)}
            />
          ))}
          <FocusCard label={t("inicio.sair")} icon={<LogOut />} onSelect={() => invoke("sair_para_windows")} />
        </Row>
      </section>
    </FocusContext.Provider>
  );
}
