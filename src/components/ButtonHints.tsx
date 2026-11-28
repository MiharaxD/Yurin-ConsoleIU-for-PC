import { useSyncExternalStore } from "react";
import { useTranslation } from "react-i18next";
import { getInputDevice, subscribeInputDevice, type InputDevice } from "../input/actions";
import { useTemOpcoes } from "../navigation/opcoes";

// Glifos do controle usado por último (tipo detectado pelo SDL3 no app, pela Gamepad API no navegador);
// com teclado ou mouse, as teclas. Servem só de dica de entrada, não de identidade visual.
const GLYPHS: Record<InputDevice, { confirm: string; back: string; tabs: string; opcoes: string }> = {
  xbox: { confirm: "A", back: "B", tabs: "LB / RB", opcoes: "☰" },
  playstation: { confirm: "✕", back: "○", tabs: "L1 / R1", opcoes: "☰" },
  nintendo: { confirm: "A", back: "B", tabs: "L / R", opcoes: "+" },
  keyboard: { confirm: "Enter", back: "Esc", tabs: "Q / E", opcoes: "F2" },
};

type Props = {
  /** Mostra a dica de trocar aba (não faz sentido no menu rápido). */
  abas?: boolean;
  /** Chave do texto da dica de voltar; `null` esconde (não há para onde voltar). */
  voltar?: string | null;
};

// Rodapé com só as ações válidas agora: "Opções" aparece quando o item focado tem opções.
export function ButtonHints({ abas = true, voltar = "dicas.voltar" }: Props) {
  const { t } = useTranslation();
  const device = useSyncExternalStore(subscribeInputDevice, getInputDevice);
  const temOpcoes = useTemOpcoes();
  const glyph = GLYPHS[device];

  const dicas: [string, string][] = [];
  if (abas) dicas.push([glyph.tabs, t("dicas.trocarAba")]);
  if (temOpcoes) dicas.push([glyph.opcoes, t("dicas.opcoes")]);
  if (voltar) dicas.push([glyph.back, t(voltar)]);
  dicas.push([glyph.confirm, t("dicas.selecionar")]);

  return (
    <footer className="hints">
      {dicas.map(([tecla, texto]) => (
        <span key={texto} className="hint">
          <span className="glyph">{tecla}</span>
          {texto}
        </span>
      ))}
    </footer>
  );
}
