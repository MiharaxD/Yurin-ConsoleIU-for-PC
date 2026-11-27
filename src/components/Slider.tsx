import { useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { tocar } from "../feedback/sons";

type Props = {
  label: string;
  valor: number;
  onChange: (valor: number) => void;
  min?: number;
  max?: number;
  /** Quanto muda a cada toque de esquerda/direita. */
  passo?: number;
  /** Texto do valor (ex.: "40%"). */
  texto?: string;
  focusKey?: string;
  disabled?: boolean;
};

// Linha com barra deslizante: esquerda/direita (controle e teclado) mudam o valor; o mouse arrasta a barra.
export function Slider({ label, valor, onChange, min = 0, max = 100, passo = 5, texto, focusKey, disabled }: Props) {
  const mudar = (novo: number) => {
    const limitado = Math.min(max, Math.max(min, novo));
    if (disabled || limitado === valor) return;
    onChange(limitado);
    tocar("mover");
  };
  const { ref, focused, focusSelf } = useFocusable({
    focusKey,
    onArrowPress: (direcao) => {
      if (direcao === "left" || direcao === "right") {
        mudar(valor + (direcao === "left" ? -passo : passo));
        return false;
      }
      return true;
    },
    onFocus: () => {
      tocar("mover");
      ref.current?.scrollIntoView({ block: "nearest", behavior: "smooth" });
    },
  });

  return (
    <div ref={ref} className={focused ? "slider focused" : "slider"} onMouseEnter={() => focusSelf()}>
      <span>{label}</span>
      <span className="slider-controle">
        <input
          type="range"
          tabIndex={-1}
          min={min}
          max={max}
          step={1}
          value={valor}
          disabled={disabled}
          aria-label={label}
          onChange={(e) => mudar(Number(e.target.value))}
          onMouseUp={(e) => e.currentTarget.blur()}
        />
        <span className="slider-valor">{texto ?? valor}</span>
      </span>
    </div>
  );
}
