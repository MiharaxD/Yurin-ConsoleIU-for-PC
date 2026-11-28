import { isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { emitAction, setInputDevice, type InputDevice, type UiAction } from "./actions";
import { hideCursor } from "./mouse";

// Controle. No app (Tauri) o núcleo lê o controle pelo SDL3 e manda o evento "controle" (só com a
// janela em foco); no navegador (`npm run dev`) a Gamepad API faz o mesmo papel.
// Direções e "confirmar" viram teclas sintéticas para a navegação espacial; o resto vira ação.

export type Botao = "up" | "down" | "left" | "right" | "confirm" | UiAction;
type Controle = Exclude<InputDevice, "keyboard">;

const TECLAS: Partial<Record<Botao, string>> = {
  up: "ArrowUp",
  down: "ArrowDown",
  left: "ArrowLeft",
  right: "ArrowRight",
  confirm: "Enter",
};
const DIRECOES: Botao[] = ["up", "down", "left", "right"];

const REPETICAO_ATRASO_MS = 400;
const REPETICAO_INTERVALO_MS = 120;

function enviarTecla(type: "keydown" | "keyup", code: string) {
  window.dispatchEvent(new KeyboardEvent(type, { key: code, code, bubbles: true }));
}

const apertados = new Set<Botao>();
let repeticao = 0;

function pararRepeticao() {
  window.clearTimeout(repeticao);
  repeticao = 0;
}

/** Aperta ou solta um botão lógico. Segurar uma direção repete o movimento. */
function pressionar(botao: Botao, pressionado: boolean, dispositivo: Controle) {
  if (pressionado === apertados.has(botao)) return;
  const tecla = TECLAS[botao];

  if (!pressionado) {
    apertados.delete(botao);
    if (tecla) enviarTecla("keyup", tecla);
    if (DIRECOES.includes(botao)) pararRepeticao();
    return;
  }

  apertados.add(botao);
  hideCursor();
  setInputDevice(dispositivo);
  if (!tecla) {
    emitAction(botao as UiAction);
    return;
  }
  enviarTecla("keydown", tecla);
  if (DIRECOES.includes(botao)) {
    // Só uma direção por vez: a nova substitui a anterior.
    for (const outra of DIRECOES) if (outra !== botao && apertados.delete(outra)) enviarTecla("keyup", TECLAS[outra]!);
    pararRepeticao();
    const repetir = (atraso: number) => {
      repeticao = window.setTimeout(() => {
        enviarTecla("keydown", tecla);
        repetir(REPETICAO_INTERVALO_MS);
      }, atraso);
    };
    repetir(REPETICAO_ATRASO_MS);
  }
}

/** Solta tudo (janela perdeu o foco): nada fica repetindo sozinho. */
function soltarTudo() {
  for (const botao of [...apertados]) pressionar(botao, false, "xbox");
}

type EventoControle = { botao: Botao; pressionado: boolean; dispositivo: Controle };

function ouvirNucleo(evento: string) {
  const parar = listen<EventoControle>(evento, ({ payload }) =>
    pressionar(payload.botao, payload.pressionado, payload.dispositivo),
  );
  return () => void parar.then((fn) => fn());
}

// ---------- Navegador: Gamepad API (índices do "standard mapping") ----------
const BTN = { A: 0, B: 1, LB: 4, RB: 5, START: 9, UP: 12, DOWN: 13, LEFT: 14, RIGHT: 15, GUIA: 16 };
const LIMIAR_ANALOGICO = 0.5;

function lerNavegador() {
  let frame = 0;
  const loop = () => {
    const pad = navigator.getGamepads().find((p): p is Gamepad => p !== null && p.connected);
    if (pad) {
      const b = (i: number) => pad.buttons[i]?.pressed ?? false;
      const [x = 0, y = 0] = pad.axes;
      // 054c é o vendor ID da Sony.
      const dispositivo: Controle = /054c|playstation|dualsense|dualshock/i.test(pad.id) ? "playstation" : "xbox";
      const direcao: Botao | null =
        b(BTN.UP) || y < -LIMIAR_ANALOGICO
          ? "up"
          : b(BTN.DOWN) || y > LIMIAR_ANALOGICO
            ? "down"
            : b(BTN.LEFT) || x < -LIMIAR_ANALOGICO
              ? "left"
              : b(BTN.RIGHT) || x > LIMIAR_ANALOGICO
                ? "right"
                : null;
      for (const d of DIRECOES) pressionar(d, d === direcao, dispositivo);
      pressionar("confirm", b(BTN.A), dispositivo);
      pressionar("back", b(BTN.B), dispositivo);
      pressionar("tabPrev", b(BTN.LB), dispositivo);
      pressionar("tabNext", b(BTN.RB), dispositivo);
      pressionar("menu", b(BTN.GUIA), dispositivo);
      pressionar("opcoes", b(BTN.START), dispositivo);
    }
    frame = requestAnimationFrame(loop);
  };
  frame = requestAnimationFrame(loop);
  return () => cancelAnimationFrame(frame);
}

/** `evento`: "controle" na janela principal, "controle-menu" no menu rápido. */
export function startGamepadInput(evento = "controle") {
  window.addEventListener("blur", soltarTudo);
  const parar = isTauri() ? ouvirNucleo(evento) : lerNavegador();
  return () => {
    window.removeEventListener("blur", soltarTudo);
    parar();
  };
}
