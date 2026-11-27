import { useCallback, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { listen } from "@tauri-apps/api/event";
import { FocusContext, setFocus, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { ArrowLeftRight, CircleX, Gamepad2, House, Keyboard, Power, Undo2, X } from "lucide-react";
import { ActionButton } from "../components/ActionButton";
import { Toggle } from "../components/Toggle";
import { ButtonHints } from "../components/ButtonHints";
import { SeletorJanelas, chaveDaJanela } from "./SeletorJanelas";
import { onAction } from "../input/actions";
import { tocar } from "../feedback/sons";
import { carregarConfig } from "../settings/config";
import {
  abrirTeclado,
  definirMouseVirtual,
  fecharJanelaAnterior,
  fecharJogo,
  fecharMenuRapido,
  irParaYurin,
  listarJanelas,
  perfilDaJanela,
  sessaoAtual,
  temNucleo,
  type JanelaAberta,
  type PerfilJanela,
  type SessaoAtual,
} from "../library/api";
import { formatarTempo } from "../library/formato";
import { textoDoErro } from "../i18n/erros";

const PRIMEIRO = "menu-primeiro";
const FECHAR_JOGO = "menu-fechar-jogo";
const CONFIRMAR = "menu-confirmar";
const TROCAR = "menu-trocar-janela";

/** Tela em que o menu abre: o núcleo manda "janelas" quando o Guia é segurado. */
type Tela = "menu" | "janelas";
// No navegador, `?menu&janelas` mostra o seletor de janelas.
const TELA_INICIAL: Tela = new URLSearchParams(location.search).has("janelas") ? "janelas" : "menu";

// Menu rápido: janela própria, transparente e sempre no topo, que o botão Guia abre sobre qualquer
// janela. Mostra a hora e o jogo em andamento; volta para ele, abre o Yurin ou fecha o jogo. Sobre um
// app externo, liga ou desliga o mouse virtual nele (perfil de controle por app). Segurar o Guia abre
// direto o seletor de janelas, que também se abre por um botão do menu.
export function QuickMenu() {
  const { t, i18n } = useTranslation();
  const [sessao, setSessao] = useState<SessaoAtual | null>(null);
  const [perfil, setPerfil] = useState<PerfilJanela | null>(null);
  const [confirmando, setConfirmando] = useState(false);
  const [mensagem, setMensagem] = useState<string | null>(null);
  const [agora, setAgora] = useState(() => Date.now());
  const [tela, setTela] = useState<Tela>("menu");
  const [janelas, setJanelas] = useState<JanelaAberta[]>([]);
  // O seletor aberto pelo botão do menu volta ao menu com B; aberto pelo Guia, fecha.
  const doMenu = useRef(false);
  const { ref, focusKey } = useFocusable({ focusKey: "menu-rapido", isFocusBoundary: true });

  // Cada abertura começa do zero: sessão atual, sem confirmação pendente e foco no primeiro item.
  const preparar = useCallback(async (inicial: Tela) => {
    setConfirmando(false);
    setMensagem(null);
    setAgora(Date.now());
    void carregarConfig();
    doMenu.current = false;
    if (inicial === "janelas") {
      await mostrarJanelas();
      return;
    }
    setTela("menu");
    const [atual, janela] = await Promise.all([
      sessaoAtual().catch(() => null),
      perfilDaJanela().catch(() => null),
    ]);
    setSessao(atual);
    setPerfil(janela);
    setFocus(PRIMEIRO);
  }, []);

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
            window.requestAnimationFrame(() => setFocus(TROCAR));
          } else if (confirmando) {
            tocar("voltar");
            cancelar();
          } else fechar();
        } else if (acao === "menu") fechar();
      }),
    [confirmando, cancelar, fechar, tela],
  );

  const encerrarJogo = async () => {
    try {
      await fecharJogo();
      await irParaYurin();
    } catch (erro) {
      setConfirmando(false);
      setMensagem(textoDoErro(erro));
      setFocus(FECHAR_JOGO);
    }
  };

  // Fecha o app da frente (ex.: uma página do Configurações do Windows) e volta ao Yurin.
  const fecharJanela = async () => {
    try {
      await fecharJanelaAnterior();
      await irParaYurin();
    } catch (erro) {
      setMensagem(textoDoErro(erro));
    }
  };

  const alternarMouse = async (ligado: boolean) => {
    try {
      await definirMouseVirtual(ligado);
      setPerfil((p) => (p ? { ...p, mouseVirtual: ligado } : p));
    } catch (erro) {
      setMensagem(textoDoErro(erro));
    }
  };

  const data = new Date(agora);
  const hora = data.toLocaleTimeString(i18n.language, { hour: "2-digit", minute: "2-digit" });
  const dia = data.toLocaleDateString(i18n.language, { weekday: "long", day: "numeric", month: "long" });
  const jogando = sessao ? Math.max(0, Math.floor(agora / 1000) - sessao.desde) : 0;

  return (
    <div
      className="menu-rapido"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) fechar();
      }}
    >
      <FocusContext.Provider value={focusKey}>
        <aside ref={ref} className="menu-painel" aria-label={t("menuRapido.titulo")}>
          <header className="menu-cabecalho">
            <span className="menu-hora">{hora}</span>
            <span className="menu-dia">{dia}</span>
          </header>

          {tela === "menu" && sessao && (
            <section className="menu-sessao">
              <span className="menu-rotulo">
                <Gamepad2 aria-hidden /> {t("menuRapido.jogandoAgora")}
              </span>
              <strong className="menu-jogo">{sessao.titulo}</strong>
              <span className="menu-rotulo">{t("menuRapido.jogandoHa", { tempo: formatarTempo(jogando) })}</span>
            </section>
          )}

          {tela === "janelas" ? (
            <SeletorJanelas janelas={janelas} />
          ) : confirmando && sessao ? (
            <section className="menu-confirmacao" role="alertdialog" aria-label={t("menuRapido.fecharJogo")}>
              <p>{t("menuRapido.confirmarFechar", { titulo: sessao.titulo })}</p>
              <div className="menu-acoes">
                <ActionButton focusKey={CONFIRMAR} label={t("menuRapido.fecharJogo")} icon={<Power />} onSelect={encerrarJogo} />
                <ActionButton estilo="secundaria" label={t("menuRapido.cancelar")} icon={<CircleX />} onSelect={cancelar} />
              </div>
            </section>
          ) : (
            <nav className="menu-acoes">
              <ActionButton
                focusKey={PRIMEIRO}
                label={t(sessao ? "menuRapido.voltarAoJogo" : "menuRapido.voltar")}
                icon={<Undo2 />}
                onSelect={() => void fecharMenuRapido()}
              />
              <ActionButton
                estilo="secundaria"
                label={t("menuRapido.abrirYurin")}
                icon={<House />}
                onSelect={() => void irParaYurin()}
              />
              <ActionButton
                focusKey={TROCAR}
                estilo="secundaria"
                label={t("menuRapido.trocarJanela")}
                icon={<ArrowLeftRight />}
                onSelect={() => {
                  doMenu.current = true;
                  void mostrarJanelas();
                }}
              />
              <ActionButton
                estilo="secundaria"
                label={t("menuRapido.teclado")}
                icon={<Keyboard />}
                onSelect={() => void abrirTeclado()}
              />
              {perfil && (
                <Toggle
                  label={t("menuRapido.mouseVirtual", { app: perfil.nome })}
                  ligado={perfil.mouseVirtual}
                  onChange={(ligado) => void alternarMouse(ligado)}
                />
              )}
              {perfil && (
                <ActionButton
                  estilo="secundaria"
                  label={t("menuRapido.fecharJanela")}
                  icon={<X />}
                  onSelect={() => void fecharJanela()}
                />
              )}
              {sessao && (
                <ActionButton
                  focusKey={FECHAR_JOGO}
                  estilo="secundaria"
                  label={t("menuRapido.fecharJogo")}
                  icon={<Power />}
                  onSelect={() => setConfirmando(true)}
                />
              )}
            </nav>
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
        </aside>
      </FocusContext.Provider>
    </div>
  );
}
