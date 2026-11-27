import { useCallback, useEffect, useRef, useState, useSyncExternalStore } from "react";
import { useTranslation } from "react-i18next";
import { listen } from "@tauri-apps/api/event";
import { ArrowBigUp, ArrowBigUpDash, ArrowLeft, ArrowRight, CornerDownLeft, Delete, Space } from "lucide-react";
import { getInputDevice, setInputDevice, subscribeInputDevice, type InputDevice } from "../input/actions";
import { digitar, fecharTeclado, teclaEspecial, temNucleo, type TeclaEspecial } from "../library/api";
import { COLUNAS, LINHAS, VARIANTES, caractere, colunaDe, teclaNaColuna, type Tecla } from "./layout";

// Teclado virtual: janela própria que não pega o foco; cada tecla vira `SendInput` na janela da frente.
// Controle: direcional/analógico movem, A digita (segurar abre os acentos), X apaga, Y espaço, LT segura
// o Shift, LB/RB movem o cursor do texto, Start dá Enter, B ou Select fecha. Mouse: clicar (segurar
// para acentos). Teclado físico (só na prévia do navegador): setas, Enter, Esc, Backspace e espaço.

const SEGURAR_MS = 450;
const REPETICAO_ATRASO_MS = 400;
const REPETICAO_INTERVALO_MS = 90;
const ECO_MAX = 48;

type Shift = "desligado" | "uma" | "fixo";
type Pos = { linha: number; indice: number };
type Botao =
  | "up" | "down" | "left" | "right" | "confirm" | "back" | "tabPrev" | "tabNext"
  | "oeste" | "norte" | "start" | "gatilhoEsq";
type EventoControle = { botao: Botao; pressionado: boolean; dispositivo: Exclude<InputDevice, "keyboard"> };

const GLIFOS: Record<InputDevice, { confirmar: string; voltar: string; apagar: string; espaco: string; shift: string; enter: string; cursor: string }> = {
  xbox: { confirmar: "A", voltar: "B", apagar: "X", espaco: "Y", shift: "LT", enter: "Menu", cursor: "LB / RB" },
  playstation: { confirmar: "✕", voltar: "○", apagar: "□", espaco: "△", shift: "L2", enter: "Options", cursor: "L1 / R1" },
  nintendo: { confirmar: "A", voltar: "B", apagar: "Y", espaco: "X", shift: "ZL", enter: "+", cursor: "L / R" },
  keyboard: { confirmar: "Enter", voltar: "Esc", apagar: "⌫", espaco: "␣", shift: "⇧", enter: "Enter", cursor: "← / →" },
};

const DIRECOES = { up: [-1, 0], down: [1, 0], left: [0, -1], right: [0, 1] } as const;

export function Teclado() {
  const { t } = useTranslation();
  const dispositivo = useSyncExternalStore(subscribeInputDevice, getInputDevice);
  const glifo = GLIFOS[dispositivo];

  const [pos, setPos] = useState<Pos>({ linha: 1, indice: 0 });
  const [shift, setShift] = useState<Shift>("desligado");
  const [gatilho, setGatilho] = useState(false);
  const [eco, setEco] = useState("");
  const [acentos, setAcentos] = useState<{ opcoes: string[]; indice: number } | null>(null);
  const [apertada, setApertada] = useState<string | null>(null);

  // Estado lido pelos ouvintes (que não são recriados a cada render).
  const estado = useRef({ pos, shift, gatilho, acentos });
  estado.current = { pos, shift, gatilho, acentos };
  const coluna = useRef(0);
  const segurar = useRef<{ timer: number; tecla: Tecla } | null>(null);
  const repeticao = useRef(0);

  const maiuscula = (s = estado.current) => s.shift !== "desligado" || s.gatilho;

  const zerar = useCallback(() => {
    setPos({ linha: 1, indice: 0 });
    coluna.current = 0;
    setShift("desligado");
    setGatilho(false);
    setEco("");
    setAcentos(null);
  }, []);

  const escrever = useCallback((texto: string) => {
    void digitar(texto);
    setEco((e) => (e + texto).slice(-ECO_MAX));
    setShift((s) => (s === "uma" ? "desligado" : s));
  }, []);

  const especial = useCallback((tecla: TeclaEspecial) => {
    void teclaEspecial(tecla);
    if (tecla === "apagar") setEco((e) => [...e].slice(0, -1).join(""));
    if (tecla === "enter") setEco("");
  }, []);

  /** Ativa uma tecla (A, clique ou soltar antes de abrir os acentos). */
  const ativar = useCallback(
    (tecla: Tecla) => {
      switch (tecla.tipo) {
        case "caractere":
          escrever(caractere(tecla, maiuscula()));
          break;
        case "espaco":
          escrever(" ");
          break;
        case "shift":
          setShift((s) => (s === "desligado" ? "uma" : s === "uma" ? "fixo" : "desligado"));
          break;
        default:
          especial(tecla.tipo);
      }
    },
    [escrever, especial],
  );

  const abrirAcentos = (tecla: Tecla) => {
    if (tecla.tipo !== "caractere") return false;
    const opcoes = VARIANTES[tecla.base];
    if (!opcoes) return false;
    const grandes = maiuscula();
    setAcentos({ opcoes: [...opcoes].map((c) => (grandes ? c.toLocaleUpperCase("pt-BR") : c)), indice: 0 });
    return true;
  };

  /** Começa a apertar: tecla com acentos espera para ver se é segurar; as outras ativam já. */
  const apertar = useCallback(
    (tecla: Tecla) => {
      setApertada(tecla.id);
      if (tecla.tipo === "caractere" && VARIANTES[tecla.base]) {
        window.clearTimeout(segurar.current?.timer);
        const timer = window.setTimeout(() => {
          if (segurar.current) abrirAcentos(segurar.current.tecla);
          segurar.current = null;
        }, SEGURAR_MS);
        segurar.current = { timer, tecla };
      } else ativar(tecla);
    },
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [ativar],
  );

  const soltar = useCallback(() => {
    setApertada(null);
    const s = segurar.current;
    if (!s) return;
    window.clearTimeout(s.timer);
    segurar.current = null;
    ativar(s.tecla);
  }, [ativar]);

  const mover = useCallback((dl: number, di: number) => {
    const { pos: atual, acentos: popup } = estado.current;
    if (popup) {
      if (di) setAcentos({ ...popup, indice: Math.min(popup.opcoes.length - 1, Math.max(0, popup.indice + di)) });
      return;
    }
    let nova: Pos;
    if (di) {
      const linha = LINHAS[atual.linha];
      nova = { linha: atual.linha, indice: (atual.indice + di + linha.length) % linha.length };
      coluna.current = colunaDe(linha, nova.indice);
    } else {
      const l = (atual.linha + dl + LINHAS.length) % LINHAS.length;
      nova = { linha: l, indice: teclaNaColuna(LINHAS[l], coluna.current) };
    }
    // Já vale para o próximo evento, mesmo antes de renderizar (repetição rápida).
    estado.current.pos = nova;
    setPos(nova);
  }, []);

  const pararRepeticao = () => {
    window.clearTimeout(repeticao.current);
    repeticao.current = 0;
  };

  const repetir = (acao: () => void) => {
    acao();
    pararRepeticao();
    const proxima = (atraso: number) => {
      repeticao.current = window.setTimeout(() => {
        acao();
        proxima(REPETICAO_INTERVALO_MS);
      }, atraso);
    };
    proxima(REPETICAO_ATRASO_MS);
  };

  const fechar = useCallback(() => {
    pararRepeticao();
    window.clearTimeout(segurar.current?.timer);
    segurar.current = null;
    void fecharTeclado();
  }, []);

  // Um botão lógico, venha do controle (núcleo) ou do teclado físico (prévia no navegador).
  const botao = useCallback(
    (b: Botao, pressionado: boolean) => {
      const popup = estado.current.acentos;
      if (b === "gatilhoEsq") return setGatilho(pressionado);
      if (!pressionado) {
        if (b === "confirm") soltar();
        if (b in DIRECOES || b === "oeste" || b === "tabPrev" || b === "tabNext") pararRepeticao();
        return;
      }
      if (b in DIRECOES) {
        const [dl, di] = DIRECOES[b as keyof typeof DIRECOES];
        return repetir(() => mover(dl, di));
      }
      if (popup) {
        if (b === "confirm") {
          escrever(popup.opcoes[popup.indice]);
          setAcentos(null);
        } else if (b === "back") setAcentos(null);
        return;
      }
      const { linha, indice } = estado.current.pos;
      switch (b) {
        case "confirm":
          return apertar(LINHAS[linha][indice]);
        case "back":
          return fechar();
        case "oeste":
          return repetir(() => especial("apagar"));
        case "norte":
          return escrever(" ");
        case "start":
          return especial("enter");
        case "tabPrev":
          return repetir(() => especial("esquerda"));
        case "tabNext":
          return repetir(() => especial("direita"));
      }
    },
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [apertar, soltar, mover, escrever, especial, fechar],
  );

  useEffect(() => {
    if (!temNucleo) return;
    const pararControle = listen<EventoControle>("controle-teclado", ({ payload }) => {
      if (payload.pressionado) setInputDevice(payload.dispositivo);
      botao(payload.botao, payload.pressionado);
    });
    const pararAbertura = listen("teclado-aberto", () => zerar());
    return () => {
      void pararControle.then((fn) => fn());
      void pararAbertura.then((fn) => fn());
    };
  }, [botao, zerar]);

  // Prévia no navegador: a janela real não pega o foco, então não recebe o teclado físico.
  useEffect(() => {
    if (temNucleo) return;
    const mapa: Record<string, Botao> = {
      ArrowUp: "up", ArrowDown: "down", ArrowLeft: "left", ArrowRight: "right",
      Enter: "confirm", Escape: "back", Backspace: "oeste", " ": "norte", Shift: "gatilhoEsq",
    };
    const tratar = (e: KeyboardEvent) => {
      const b = mapa[e.key];
      if (!b || (e.repeat && b !== "gatilhoEsq")) return;
      e.preventDefault();
      if (e.type === "keydown") setInputDevice("keyboard");
      botao(b, e.type === "keydown");
    };
    window.addEventListener("keydown", tratar);
    window.addEventListener("keyup", tratar);
    return () => {
      window.removeEventListener("keydown", tratar);
      window.removeEventListener("keyup", tratar);
    };
  }, [botao]);

  const grandes = shift !== "desligado" || gatilho;

  const rotulo = (tecla: Tecla) => {
    switch (tecla.tipo) {
      case "caractere":
        return caractere(tecla, grandes);
      case "espaco":
        return <Space aria-label={t("teclado.espaco")} />;
      case "apagar":
        return <Delete aria-label={t("teclado.apagar")} />;
      case "enter":
        return <CornerDownLeft aria-label={t("teclado.enter")} />;
      case "esquerda":
        return <ArrowLeft aria-label={t("teclado.esquerda")} />;
      case "direita":
        return <ArrowRight aria-label={t("teclado.direita")} />;
      case "shift":
        return shift === "fixo" ? (
          <ArrowBigUpDash aria-label={t("teclado.maiusculas")} />
        ) : (
          <ArrowBigUp aria-label={t("teclado.shift")} />
        );
      default:
        return null;
    }
  };

  return (
    <div className="teclado" onMouseDown={(e) => e.preventDefault()}>
      <div className="teclado-eco" aria-label={t("teclado.digitado")} aria-live="polite">
        <span>{eco}</span>
        <span className="teclado-cursor" aria-hidden />
      </div>

      <div className="teclado-grade" role="group" aria-label={t("teclado.titulo")} style={{ ["--colunas" as string]: COLUNAS }}>
        {LINHAS.map((linha, l) =>
          linha.map((tecla, i) => {
            const focada = !acentos && pos.linha === l && pos.indice === i;
            const ativa = tecla.tipo === "shift" && (shift !== "desligado" || gatilho);
            return (
              <button
                key={tecla.id}
                type="button"
                tabIndex={-1}
                className={["tecla", focada && "focada", ativa && "ativa", apertada === tecla.id && "apertada"]
                  .filter(Boolean)
                  .join(" ")}
                style={{ gridColumn: `span ${tecla.largura ?? 1}` }}
                title={tecla.tipo === "caractere" && VARIANTES[tecla.base] ? t("teclado.acentos") : undefined}
                onMouseEnter={() => {
                  coluna.current = colunaDe(linha, i);
                  setPos({ linha: l, indice: i });
                }}
                onPointerDown={() => {
                  setInputDevice("keyboard");
                  setPos({ linha: l, indice: i });
                  if (!estado.current.acentos) apertar(tecla);
                }}
                onPointerUp={soltar}
                onPointerLeave={() => {
                  if (segurar.current?.tecla.id === tecla.id) {
                    window.clearTimeout(segurar.current.timer);
                    segurar.current = null;
                    setApertada(null);
                  }
                }}
              >
                {rotulo(tecla)}
              </button>
            );
          }),
        )}
      </div>

      {acentos && (
        <div className="teclado-acentos" role="listbox" aria-label={t("teclado.acentosDe", { letra: acentos.opcoes[0] })}>
          {acentos.opcoes.map((c, i) => (
            <button
              key={c}
              type="button"
              tabIndex={-1}
              role="option"
              aria-selected={i === acentos.indice}
              className={`tecla${i === acentos.indice ? " focada" : ""}`}
              onMouseEnter={() => setAcentos({ ...acentos, indice: i })}
              onClick={() => {
                escrever(c);
                setAcentos(null);
              }}
            >
              {c}
            </button>
          ))}
        </div>
      )}

      <footer className="hints teclado-dicas">
        <span className="hint"><span className="glyph">{glifo.apagar}</span>{t("teclado.apagar")}</span>
        <span className="hint"><span className="glyph">{glifo.espaco}</span>{t("teclado.espaco")}</span>
        <span className="hint"><span className="glyph">{glifo.shift}</span>{t("teclado.shift")}</span>
        <span className="hint"><span className="glyph">{glifo.cursor}</span>{t("teclado.cursor")}</span>
        <span className="hint"><span className="glyph">{glifo.enter}</span>{t("teclado.enter")}</span>
        <span className="hint"><span className="glyph">{glifo.voltar}</span>{t("teclado.fechar")}</span>
      </footer>
    </div>
  );
}
