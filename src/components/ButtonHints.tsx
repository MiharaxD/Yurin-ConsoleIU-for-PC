import { useSyncExternalStore } from "react";
import { useTranslation } from "react-i18next";
import { getInputDevice, subscribeInputDevice, type InputDevice } from "../input/actions";

// Glifos por dispositivo: o último usado define o que aparece.
const GLYPHS: Record<InputDevice, { confirm: string; back: string; tabs: string }> = {
  xbox: { confirm: "A", back: "B", tabs: "LB / RB" },
  playstation: { confirm: "✕", back: "○", tabs: "L1 / R1" },
  nintendo: { confirm: "A", back: "B", tabs: "L / R" },
  keyboard: { confirm: "Enter", back: "Esc", tabs: "Q / E" },
};

type Props = {
  /** Mostra a dica de trocar aba (não faz sentido no menu rápido). */
  abas?: boolean;
  /** Chave do texto da dica de voltar. */
  voltar?: string;
};

export function ButtonHints({ abas = true, voltar = "dicas.voltar" }: Props) {
  const { t } = useTranslation();
  const device = useSyncExternalStore(subscribeInputDevice, getInputDevice);
  const glyph = GLYPHS[device];

  return (
    <footer className="hints">
      {abas && (
        <span className="hint">
          <span className="glyph">{glyph.tabs}</span>
          {t("dicas.trocarAba")}
        </span>
      )}
      <span className="hint">
        <span className="glyph">{glyph.back}</span>
        {t(voltar)}
      </span>
      <span className="hint">
        <span className="glyph">{glyph.confirm}</span>
        {t("dicas.selecionar")}
      </span>
    </footer>
  );
}
