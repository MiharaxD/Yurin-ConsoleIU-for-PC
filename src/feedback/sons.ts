import { getConfig } from "../settings/config";
import { getInputDevice } from "../input/actions";
import { temNucleo, vibrarControle } from "../library/api";

// Sons curtos sintetizados (Web Audio), sem arquivos: mover foco, confirmar e voltar.
export type Som = "mover" | "confirmar" | "voltar";

// Notas (Hz) e duração de cada som; "confirmar" sobe, "voltar" desce.
const NOTAS: Record<Som, { freqs: number[]; dur: number; volume: number }> = {
  mover: { freqs: [880], dur: 0.035, volume: 0.05 },
  confirmar: { freqs: [660, 990], dur: 0.06, volume: 0.08 },
  voltar: { freqs: [660, 440], dur: 0.06, volume: 0.07 },
};

/** Foco mudado por código (ao abrir uma tela) não toca som: só logo após uma entrada do usuário. */
const JANELA_ENTRADA_MS = 250;
let ultimaEntrada = 0;
let audio: AudioContext | null = null;

export function startFeedback() {
  const marcar = () => {
    ultimaEntrada = performance.now();
  };
  // Captura também os eventos sintéticos do controle.
  window.addEventListener("keydown", marcar, true);
  window.addEventListener("mouseover", marcar, true);
  window.addEventListener("mousedown", marcar, true);
}

export function tocar(som: Som) {
  if (!getConfig().sons) return;
  if (som === "mover" && performance.now() - ultimaEntrada > JANELA_ENTRADA_MS) return;
  audio ??= new AudioContext();
  const { freqs, dur, volume } = NOTAS[som];
  const inicio = audio.currentTime;
  freqs.forEach((freq, i) => {
    const t = inicio + i * dur;
    const osc = audio!.createOscillator();
    const ganho = audio!.createGain();
    osc.type = "sine";
    osc.frequency.value = freq;
    ganho.gain.setValueAtTime(volume, t);
    ganho.gain.exponentialRampToValueAtTime(0.0001, t + dur);
    osc.connect(ganho).connect(audio!.destination);
    osc.start(t);
    osc.stop(t + dur);
  });
}

/** Vibração leve no controle ao confirmar (só quando o último dispositivo usado é um controle). */
export function vibrar() {
  if (!getConfig().vibracao || getInputDevice() === "keyboard") return;
  if (temNucleo) {
    void vibrarControle(0.2, 0.5, 60);
    return;
  }
  for (const pad of navigator.getGamepads()) {
    pad?.vibrationActuator?.playEffect("dual-rumble", { duration: 60, strongMagnitude: 0.2, weakMagnitude: 0.5 });
  }
}

export function confirmar() {
  tocar("confirmar");
  vibrar();
}
