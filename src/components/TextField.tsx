import { useRef } from "react";
import { useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { tocar } from "../feedback/sons";

type Props = {
  label: string;
  value: string;
  onChange: (valor: string) => void;
  /** Enter dentro do campo. */
  onEnter?: () => void;
  tipo?: "text" | "password";
  dica?: string;
  focusKey?: string;
};

// Campo de texto navegável: o foco espacial passa o foco do DOM ao <input> para digitar;
// esquerda/direita andam no texto, cima/baixo saem do campo.
export function TextField({ label, value, onChange, onEnter, tipo = "text", dica, focusKey }: Props) {
  const input = useRef<HTMLInputElement>(null);
  const { ref, focused, focusSelf } = useFocusable({
    focusKey,
    onEnterPress: () => onEnter?.(),
    onArrowPress: (direcao) => direcao === "up" || direcao === "down",
    onFocus: () => {
      tocar("mover");
      input.current?.focus({ preventScroll: true });
      ref.current?.scrollIntoView({ block: "nearest", behavior: "smooth" });
    },
    onBlur: () => input.current?.blur(),
  });

  return (
    <label ref={ref} className={focused ? "field focused" : "field"} onMouseDown={() => focusSelf()}>
      <span className="field-label">{label}</span>
      <input
        ref={input}
        type={tipo}
        value={value}
        spellCheck={false}
        autoComplete="off"
        onChange={(e) => onChange(e.target.value)}
      />
      {dica && <span className="field-dica">{dica}</span>}
    </label>
  );
}
