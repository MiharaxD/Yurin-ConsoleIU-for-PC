import { useCallback, useEffect, useRef, useState, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { listen } from "@tauri-apps/api/event";
import { FocusContext, setFocus, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import {
  AppWindow,
  ArrowLeftRight,
  CircleX,
  Gamepad2,
  House,
  Keyboard,
  Music,
  Pause,
  Play,
  Power,
  SkipBack,
  SkipForward,
  Undo2,
  Volume2,
  VolumeX,
  X,
} from "lucide-react";
import { ActionButton } from "../components/ActionButton";
import { Toggle } from "../components/Toggle";
import { ButtonHints } from "../components/ButtonHints";
import { SeletorJanelas, chaveDaJanela } from "./SeletorJanelas";
import { onAction } from "../input/actions";
import { recusar, tocar } from "../feedback/sons";
import { carregarConfig, useConfig, type ItemBarra } from "../settings/config";
import {
  abrirTeclado,
  controlarMidia,
  definirMouseVirtual,
  definirMudo,
  estadoAudio,
  fecharJanelaAnterior,
  fecharJogo,
  fecharMenuRapido,
  irParaYurin,
  listarJanelas,
  midiaAtual,
  perfilDaJanela,
  sessaoAtual,
  temNucleo,
  type AcaoMidia,
  type JanelaAberta,
  type Midia,
  type PerfilJanela,
  type SessaoAtual,
} from "../library/api";
import { formatarTempo } from "../library/formato";
import { textoDoErro } from "../i18n/erros";

const FECHAR_JOGO = "menu-fechar-jogo";
const CONFIRMAR = "menu-confirmar";
const chaveDaBarra = (item: ItemBarra) => `barra:${item}`;

/** Tela em que o menu abre: o núcleo manda "janelas" quando o Guia é segurado. */
type Tela = "menu" | "janelas";
// No navegador, `?menu&janelas` mostra o seletor de janelas.
const TELA_INICIAL: Tela = new URLSearchParams(location.search).has("janelas") ? "janelas" : "menu";

// Menu rápido: janela própria, transparente e sempre no topo, que o botão Guia abre sobre qualquer
// janela. Em camadas: hora no alto; cartões do que está em andamento (jogo, app da frente, mídia);
// embaixo, a barra de atalhos, cuja ordem e itens visíveis se escolhem em Configurações.
// Segurar o Guia abre direto o seletor de janelas, que também se abre pela barra.
export function QuickMenu() {
  const { t, i18n } = useTranslation();
  const { barra } = useConfig();
  const [sessao, setSessao] = useState<SessaoAtual | null>(null);
  const [perfil, setPerfil] = useState<PerfilJanela | null>(null);
  const [midia, setMidia] = useState<Midia | null>(null);
  const [mudo, setMudo] = useState(false);
  const [confirmando, setConfirmando] = useState(false);
  const [mensagem, setMensagem] = useState<string | null>(null);
  const [agora, setAgora] = useState(() => Date.now());
  const [tela, setTela] = useState<Tela>("menu");
  const [janelas, setJanelas] = useState<JanelaAberta[]>([]);
  // O seletor aberto pela barra volta ao menu com B; aberto pelo Guia, fecha.
  const doMenu = useRef(false);
  const { ref, focusKey } = useFocusable({ focusKey: "menu-rapido", isFocusBoundary: true });

  const itens = barra.ordem.filter((item) => !barra.ocultos.includes(item));

  // Cada abertura começa do zero: estado atual, sem confirmação pendente e foco no primeiro atalho.
  const preparar = useCallback(async (inicial: Tela) => {
    setConfirmando(false);
    setMensagem(null);
    setAgora(Date.now());
    doMenu.current = false;
    await carregarConfig().catch(() => undefined);
    if (inicial === "janelas") {
      await mostrarJanelas();
      return;
    }
    setTela("menu");
    const [atual, janela, tocando, audio] = await Promise.all([
      sessaoAtual().catch(() => null),
      perfilDaJanela().catch(() => null),
      midiaAtual().catch(() => null),
      estadoAudio().catch(() => null),
    ]);
    setSessao(atual);
    setPerfil(janela);
    setMidia(tocando);
    setMudo(audio?.mudo ?? false);
    // Depois do render com o estado novo (setTimeout também roda com a janela ainda oculta).
    window.setTimeout(focarPrimeiro);
  }, []);

  // Lido do DOM na hora: a barra pode ter mudado com a config recarregada nesta abertura.
  const focarPrimeiro = () => {
    const el = document.querySelector<HTMLElement>(".menu-barra [data-item]");
    setFocus(chaveDaBarra((el?.dataset.item as ItemBarra | undefined) ?? "yurin"));
  };

  useEffect(() => {
    void preparar(TELA_INICIAL);
    if (!temNucleo) return;
    const parar = listen<Tela>("menu-rapido-aberto", (e) => void preparar(e.payload));
    return () => void parar.then((fn) => fn());
  }, [preparar]);

  useEffect(() => {
    const relogio = window.setInterval(() => setAgora(Date.now()), 15_000);
    return () => window.clearInterval(relogio);
  }, []);

  useEffect(() => {
    if (confirmando) setFocus(CONFIRMAR);
  }, [confirmando]);

  // Mostra o seletor com o foco na segunda janela (a anterior à da frente), como no Alt+Tab.
  async function mostrarJanelas() {
    const lista = await listarJanelas().catch(() => []);
    setJanelas(lista);
    setTela("janelas");
    const alvo = lista[1] ?? lista[0];
    if (alvo) window.requestAnimationFrame(() => setFocus(chaveDaJanela(alvo.id)));
  }

  const fechar = useCallback(() => {
    tocar("voltar");
    void fecharMenuRapido();
  }, []);

  const cancelar = useCallback(() => {
    setConfirmando(false);
    setFocus(FECHAR_JOGO);
  }, []);

  // B / Esc cancela a confirmação ou fecha o menu; F1 fecha (o Guia é tratado no núcleo).
  useEffect(
    () =>
      onAction((acao) => {
        if (acao === "back") {
          if (tela === "janelas" && doMenu.current) {
            tocar("voltar");
            setTela("menu");
            window.requestAnimationFrame(() => setFocus(chaveDaBarra("janelas")));
          } else if (confirmando) {
            tocar("voltar");
            cancelar();
          } else fechar();
        } else if (acao === "menu") fechar();
      }),
    [confirmando, cancelar, fechar, tela],
  );

  const falhar = (erro: unknown) => {
    recusar();
    setMensagem(textoDoErro(erro));
  };

  const encerrarJogo = async () => {
    try {
      await fecharJogo();
      await irParaYurin();
    } catch (erro) {
      setConfirmando(false);
      falhar(erro);
      setFocus(FECHAR_JOGO);
    }
  };

  // Fecha o app da frente (ex.: uma página do Configurações do Windows) e volta ao Yurin.
  const fecharJanela = async () => {
    try {
      await fecharJanelaAnterior();
      await irParaYurin();
    } catch (erro) {
      falhar(erro);
    }
  };

  const alternarMouse = async (ligado: boolean) => {
    try {
      await definirMouseVirtual(ligado);
      setPerfil((p) => (p ? { ...p, mouseVirtual: ligado } : p));
    } catch (erro) {
      falhar(erro);
    }
  };

  const mudarMidia = async (acao: AcaoMidia) => {
    try {
      await controlarMidia(acao);
      if (acao === "alternar") setMidia((m) => (m ? { ...m, tocando: !m.tocando } : m));
      // A faixa nova demora um instante para aparecer nos controles do Windows.
      else window.setTimeout(() => void midiaAtual().then(setMidia).catch(() => undefined), 600);
    } catch (erro) {
      falhar(erro);
    }
  };

  const alternarMudo = async () => {
    try {
      await definirMudo(!mudo);
      setMudo(!mudo);
    } catch (erro) {
      falhar(erro);
    }
  };

  const data = new Date(agora);
  const hora = data.toLocaleTimeString(i18n.language, { hour: "2-digit", minute: "2-digit" });
  const dia = data.toLocaleDateString(i18n.language, { weekday: "long", day: "numeric", month: "long" });
  const jogando = sessao ? Math.max(0, Math.floor(agora / 1000) - sessao.desde) : 0;

  // Atalhos da barra: rótulo, ícone e ação de cada item.
  const atalhos: Record<ItemBarra, { rotulo: string; icone: ReactNode; acao: () => void }> = {
    voltar: {
      rotulo: t(sessao ? "menuRapido.voltarAoJogo" : "menuRapido.voltar"),
      icone: <Undo2 />,
      acao: () => void fecharMenuRapido(),
    },
    yurin: { rotulo: t("menuRapido.abrirYurin"), icone: <House />, acao: () => void irParaYurin() },
    janelas: {
      rotulo: t("menuRapido.trocarJanela"),
      icone: <ArrowLeftRight />,
      acao: () => {
        doMenu.current = true;
        void mostrarJanelas();
      },
    },
    teclado: { rotulo: t("menuRapido.teclado"), icone: <Keyboard />, acao: () => void abrirTeclado() },
    mudo: {
      rotulo: t(mudo ? "menuRapido.ativarSom" : "menuRapido.silenciar"),
      icone: mudo ? <VolumeX /> : <Volume2 />,
      acao: () => void alternarMudo(),
    },
  };

  const temCartoes = Boolean(sessao || perfil || midia);

  return (
    <div
      className="menu-rapido"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) fechar();
      }}
    >
      <FocusContext.Provider value={focusKey}>
        <div ref={ref} className="menu-painel" role="dialog" aria-label={t("menuRapido.titulo")}>
          <header className="menu-cabecalho">
            <span className="menu-hora">{hora}</span>
            <span className="menu-dia">{dia}</span>
          </header>

          {tela === "janelas" ? (
            <section className="menu-cartao menu-cartao-janelas">
              <SeletorJanelas janelas={janelas} />
            </section>
          ) : (
            <>
              {temCartoes && (
                <div className="menu-cartoes">
                  {sessao && (
                    <section className="menu-cartao" aria-label={t("menuRapido.jogandoAgora")}>
                      <span className="menu-rotulo">
                        <Gamepad2 aria-hidden /> {t("menuRapido.jogandoAgora")}
                      </span>
                      <strong className="menu-jogo">{sessao.titulo}</strong>
                      {confirmando ? (
                        <div role="alertdialog" aria-label={t("menuRapido.fecharJogo")} className="menu-confirmacao">
                          <p>{t("menuRapido.confirmarFechar", { titulo: sessao.titulo })}</p>
                          <div className="menu-cartao-acoes">
                            <ActionButton focusKey={CONFIRMAR} label={t("menuRapido.fecharJogo")} icon={<Power />} onSelect={encerrarJogo} />
                            <ActionButton estilo="secundaria" label={t("menuRapido.cancelar")} icon={<CircleX />} onSelect={cancelar} />
                          </div>
                        </div>
                      ) : (
                        <>
                          <span className="menu-rotulo">{t("menuRapido.jogandoHa", { tempo: formatarTempo(jogando) })}</span>
                          <div className="menu-cartao-acoes">
                            <ActionButton
                              focusKey={FECHAR_JOGO}
                              estilo="secundaria"
                              label={t("menuRapido.fecharJogo")}
                              icon={<Power />}
                              onSelect={() => setConfirmando(true)}
                            />
                          </div>
                        </>
                      )}
                    </section>
                  )}

                  {perfil && (
                    <section className="menu-cartao" aria-label={perfil.nome}>
                      <span className="menu-rotulo">
                        <AppWindow aria-hidden /> {t("menuRapido.appNaFrente")}
                      </span>
                      <strong className="menu-jogo">{perfil.nome}</strong>
                      <div className="menu-cartao-acoes vertical">
                        <Toggle
                          label={t("menuRapido.mouseVirtualCurto")}
                          ligado={perfil.mouseVirtual}
                          onChange={(ligado) => void alternarMouse(ligado)}
                        />
                        <ActionButton
                          estilo="secundaria"
                          label={t("menuRapido.fecharJanela")}
                          icon={<X />}
                          onSelect={() => void fecharJanela()}
                        />
                      </div>
                    </section>
                  )}

                  {midia && (
                    <section className="menu-cartao" aria-label={t("menuRapido.midiaTocando")}>
                      <span className="menu-rotulo">
                        <Music aria-hidden /> {t(midia.tocando ? "menuRapido.midiaTocando" : "menuRapido.midiaPausada")}
                      </span>
                      <strong className="menu-jogo">{midia.titulo}</strong>
                      {midia.artista && <span className="menu-rotulo">{midia.artista}</span>}
                      <div className="menu-cartao-acoes">
                        <ActionButton
                          estilo="secundaria"
                          soIcone
                          label={t("menuRapido.anterior")}
                          icon={<SkipBack />}
                          onSelect={() => void mudarMidia("anterior")}
                        />
                        <ActionButton
                          estilo="secundaria"
                          soIcone
                          label={t(midia.tocando ? "menuRapido.pausar" : "menuRapido.tocar")}
                          icon={midia.tocando ? <Pause /> : <Play />}
                          onSelect={() => void mudarMidia("alternar")}
                        />
                        <ActionButton
                          estilo="secundaria"
                          soIcone
                          label={t("menuRapido.proxima")}
                          icon={<SkipForward />}
                          onSelect={() => void mudarMidia("proxima")}
                        />
                      </div>
                    </section>
                  )}
                </div>
              )}

              <nav className="menu-barra" aria-label={t("menuRapido.barra")}>
                {itens.map((item) => (
                  <div key={item} className="menu-barra-item" data-item={item}>
                    <ActionButton
                      focusKey={chaveDaBarra(item)}
                      estilo="secundaria"
                      soIcone
                      label={atalhos[item].rotulo}
                      icon={atalhos[item].icone}
                      onSelect={atalhos[item].acao}
                    />
                    <span className="menu-barra-rotulo" aria-hidden>
                      {atalhos[item].rotulo}
                    </span>
                  </div>
                ))}
              </nav>
            </>
          )}

          {mensagem && (
            <p className="menu-mensagem" role="status">
              {mensagem}
            </p>
          )}

          <ButtonHints
            abas={false}
            voltar={
              confirmando ? "menuRapido.cancelar" : tela === "janelas" && doMenu.current ? "dicas.voltar" : "dicas.fechar"
            }
          />
        </div>
      </FocusContext.Provider>
    </div>
  );
}
