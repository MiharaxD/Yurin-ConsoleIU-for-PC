import { getConfig } from "../settings/config";
import { getInputDevice } from "../input/actions";
import { temNucleo, vibrarControle } from "../library/api";

// Sons curtos sintetizados (Web Audio), sem arquivos: todos próprios. Cada um tem timbre e contorno
// diferentes para ser reconhecido sem olhar: mover é um tique agudo e seco; confirmar, duas notas que
// sobem; voltar, duas notas que descem, mais suaves; erro, um zumbido grave repetido.
export type Som = "mover" | "confirmar" | "voltar" | "erro";

type Timbre = {
  onda: OscillatorType;
  /** Notas em Hz, tocadas em sequência. */
  freqs: number[];
  /** Duração de cada nota e intervalo até a próxima (s). */
  dur: number;
  passo: number;
  volume: number;
  /** Ataque (s): quanto maior, mais macio o início. */
  ataque: number;
  /** Corte de agudos (Hz), para ondas ásperas não ficarem estridentes. */
  corte?: number;
};

const TIMBRES: Record<Som, Timbre> = {
  mover: { onda: "triangle", freqs: [1320], dur: 0.028, passo: 0, volume: 0.045, ataque: 0.002 },
  confirmar: { onda: "sine", freqs: [660, 990], dur: 0.07, passo: 0.05, volume: 0.08, ataque: 0.004 },
  voltar: { onda: "triangle", freqs: [587, 392], dur: 0.08, passo: 0.06, volume: 0.06, ataque: 0.01 },
  erro: { onda: "square", freqs: [180, 180], dur: 0.07, passo: 0.1, volume: 0.05, ataque: 0.003, corte: 900 },
};

/** Vibração (força do motor forte e do fraco, 0 a 1, e duração em ms) para os sons que vibram. */
const VIBRACOES: Partial<Record<Som, { forte: number; fraco: number; ms: number }>> = {
  confirmar: { forte: 0.2, fraco: 0.5, ms: 60 },
  erro: { forte: 0.55, fraco: 0.2, ms: 110 },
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
  const ctx = audio;
  const { onda, freqs, dur, passo, volume, ataque, corte } = TIMBRES[som];
  const inicio = ctx.currentTime;
  freqs.forEach((freq, i) => {
    const t = inicio + i * passo;
    const osc = ctx.createOscillator();
    const ganho = ctx.createGain();
    osc.type = onda;
    osc.frequency.value = freq;
    ganho.gain.setValueAtTime(0.0001, t);
    ganho.gain.exponentialRampToValueAtTime(volume, t + ataque);
    ganho.gain.exponentialRampToValueAtTime(0.0001, t + dur);
    let saida: AudioNode = osc.connect(ganho);
    if (corte) {
      const filtro = ctx.createBiquadFilter();
      filtro.type = "lowpass";
      filtro.frequency.value = corte;
      saida = saida.connect(filtro);
    }
    saida.connect(ctx.destination);
    osc.start(t);
    osc.stop(t + dur);
  });
}

/** Vibração curta no controle (só quando o último dispositivo usado é um controle e a opção está ligada). */
export function vibrar(som: Som = "confirmar") {
  const padrao = VIBRACOES[som];
  if (!padrao || !getConfig().vibracao || getInputDevice() === "keyboard") return;
  const { forte, fraco, ms } = padrao;
  if (temNucleo) {
    void vibrarControle(forte, fraco, ms);
    return;
  }
  for (const pad of navigator.getGamepads()) {
    pad?.vibrationActuator?.playEffect("dual-rumble", { duration: ms, strongMagnitude: forte, weakMagnitude: fraco });
  }
}

export function confirmar() {
  tocar("confirmar");
  vibrar("confirmar");
}

/** Ação recusada (botão desativado, nada para abrir, falha): som de erro e vibração mais forte. */
export function recusar() {
  tocar("erro");
  vibrar("erro");
}
