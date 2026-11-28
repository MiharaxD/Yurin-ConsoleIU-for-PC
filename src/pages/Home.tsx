import { useEffect, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { invoke } from "@tauri-apps/api/core";
import { FocusContext, doesFocusableExist, setFocus, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { LayoutGrid, LibraryBig, LogOut, Settings2 } from "lucide-react";
import { EmuladorCard } from "../components/EmuladorCard";
import { FocusCard } from "../components/FocusCard";
import { GameCard } from "../components/GameCard";
import { GameTile } from "../components/GameTile";
import { HubDoJogo } from "../components/HubDoJogo";
import { Row } from "../components/Row";
import { acaoPrincipal, opcoesDoJogo } from "../components/opcoesDoJogo";
import { TABS, type TabId } from "../navigation/tabs";
import { abrirTela, focarInicial } from "../navigation/telas";
import { urlDaArte, type Jogo } from "../library/api";
import { tempoDoJogo } from "../library/ficha";
import { definirFundo } from "../library/fundo";
import { ehApp, jogadosRecentemente, origem, useBiblioteca } from "../library/store";

type Props = {
  onOpenTab: (tab: TabId) => void;
};

/** Quantos jogos a fileira principal mostra antes do ladrilho "Ver biblioteca". */
const MAX_FILEIRA = 12;
const VER_BIBLIOTECA = "fileira:ver-biblioteca";

/** Ladrilho selecionado da fileira, lembrado ao trocar de aba e voltar ao Início. */
let selecionadoLembrado: string | null = null;

const chaveDoLadrilho = (id: string) => `fileira:${id}`;

/** Movimento reduzido (sistema ou Configurações) zera as durações: a rolagem fica instantânea. */
const comportamentoDaRolagem = (): ScrollBehavior =>
  getComputedStyle(document.documentElement).getPropertyValue("--dur-focus").trim() === "0ms" ? "auto" : "smooth";

// Matiz estável por título: jogo sem arte ganha um fundo próprio (como no GameCard).
function fundoPorTitulo(titulo: string) {
  let h = 0;
  for (const c of titulo) h = (h * 31 + c.charCodeAt(0)) % 360;
  return `linear-gradient(160deg, hsl(${h} 40% 30%), hsl(${h} 35% 12%))`;
}

export function Home({ onOpenTab }: Props) {
  const { t } = useTranslation();
  const { jogos: todos, emuladores } = useBiblioteca();
  const jogos = useMemo(() => todos.filter((j) => !ehApp(j)), [todos]);
  // Apps usados por último primeiro.
  const apps = todos.filter(ehApp).sort((a, b) => (b.ultimaPartida ?? 0) - (a.ultimaPartida ?? 0));
  const { ref, focusKey } = useFocusable({ focusKey: "home", saveLastFocusedChild: true });
  const fileiraRef = useRef<HTMLDivElement>(null);

  // Fileira principal: jogados por último primeiro, depois os outros instalados.
  const fileira = useMemo(() => {
    const recentes = jogadosRecentemente(jogos);
    const ids = new Set(recentes.map((j) => j.id));
    return [...recentes, ...jogos.filter((j) => j.instalado && !ids.has(j.id))].slice(0, MAX_FILEIRA);
  }, [jogos]);
  const favoritos = jogos.filter((j) => j.favorito);

  const [selecionadoId, setSelecionadoId] = useState<string | null>(() => selecionadoLembrado);
  const selecionado: Jogo | null =
    selecionadoId === VER_BIBLIOTECA ? null : (fileira.find((j) => j.id === selecionadoId) ?? fileira[0] ?? null);
  const temFileira = fileira.length > 0;

  // Foco inicial: o ladrilho lembrado (ou o primeiro); sem jogos, os atalhos.
  useEffect(() => {
    focarInicial(() => {
      const lembrado = selecionadoLembrado === VER_BIBLIOTECA ? VER_BIBLIOTECA : selecionadoLembrado && chaveDoLadrilho(selecionadoLembrado);
      if (lembrado && doesFocusableExist(lembrado)) setFocus(lembrado);
      else if (temFileira) setFocus(chaveDoLadrilho(fileira[0].id));
      else setFocus("home");
    });
    // Só na montagem: o foco depois segue o usuário.
  }, [temFileira]);

  /** Mantém o ladrilho focado na posição de leitura (à esquerda), contando com os anteriores já pequenos. */
  const rolarPara = (indice: number, elemento: HTMLElement) => {
    const linha = fileiraRef.current;
    if (!linha) return;
    const rem = parseFloat(getComputedStyle(document.documentElement).fontSize);
    const estilo = getComputedStyle(linha);
    const passo = parseFloat(estilo.getPropertyValue("--ladrilho")) * rem + parseFloat(estilo.columnGap);
    const comportamento = comportamentoDaRolagem();
    linha.scrollTo({ left: indice * passo, behavior: comportamento });
    elemento.closest(".page")?.scrollTo({ top: 0, behavior: comportamento });
  };

  // ↓ no ladrilho vai sempre ao Jogar do hub, mesmo com a fileira ainda rolando.
  const descerParaOHub = (direcao: string) => {
    if (direcao !== "down" || !doesFocusableExist("hub-jogar")) return true;
    setFocus("hub-jogar");
    return false;
  };

  const selecionar = (id: string) => {
    selecionadoLembrado = id;
    setSelecionadoId(id);
  };

  return (
    <FocusContext.Provider value={focusKey}>
      <section ref={ref} className="page inicio">
        {temFileira ? (
          <>
            <Row className="fileira-principal" containerRef={fileiraRef}>
                {fileira.map((jogo, indice) => {
                  const tempo = tempoDoJogo(jogo, t);
                  return (
                    <GameTile
                      key={jogo.id}
                      focusKey={chaveDoLadrilho(jogo.id)}
                      titulo={jogo.titulo}
                      meta={[origem(jogo), tempo].filter(Boolean).join(" · ")}
                      imagem={urlDaArte(jogo.icone ?? jogo.capa ?? jogo.banner)}
                      fundo={fundoPorTitulo(jogo.titulo)}
                      selecionado={selecionado?.id === jogo.id}
                      onFocus={(elemento) => {
                        selecionar(jogo.id);
                        definirFundo(jogo);
                        rolarPara(indice, elemento);
                      }}
                      onSelect={() => {
                        const principal = acaoPrincipal(jogo, t);
                        if (principal) principal.acao();
                        else abrirTela({ tipo: "jogo", id: jogo.id });
                      }}
                      opcoes={() => opcoesDoJogo(jogo, t)}
                      onArrowPress={descerParaOHub}
                    />
                  );
                })}
                <GameTile
                  focusKey={VER_BIBLIOTECA}
                  titulo={t("inicio.verBiblioteca")}
                  meta={t("inicio.verBibliotecaTexto", { count: jogos.length })}
                  selecionado={selecionadoId === VER_BIBLIOTECA}
                  onFocus={(elemento) => {
                    selecionar(VER_BIBLIOTECA);
                    definirFundo(null);
                    rolarPara(fileira.length, elemento);
                  }}
                  onSelect={() => onOpenTab("biblioteca")}
                >
                  <LibraryBig />
                </GameTile>
            </Row>
            {selecionado && <HubDoJogo key={selecionado.id} jogo={selecionado} focoAcima={chaveDoLadrilho(selecionado.id)} />}
          </>
        ) : (
          <div className="hero">
            <h1>{t("inicio.vazioTitulo")}</h1>
            <p>{t("inicio.vazioTexto")}</p>
          </div>
        )}

        {favoritos.length > 0 && (
          <Row title={t("inicio.favoritos")}>
            {favoritos.map((jogo) => (
              <GameCard key={jogo.id} grupo="favoritos" jogo={jogo} formato="wide" />
            ))}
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
