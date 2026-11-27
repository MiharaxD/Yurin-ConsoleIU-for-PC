import type { ReactNode } from "react";
import { useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { confirmar, tocar } from "../feedback/sons";

type Props = {
  label: string;
  icon?: ReactNode;
  onSelect: () => void;
  focusKey?: string;
  disabled?: boolean;
  /** `primaria` (pílula clara, ação principal) ou `secundaria` (vidro). */
  estilo?: "primaria" | "secundaria";
  /** Marca a opção escolhida num grupo (ex.: tipo de arte). */
  ativo?: boolean;
};

// Botão em pílula. Mesmo foco dos cards.
export function ActionButton({ label, icon, onSelect, focusKey, disabled, estilo = "primaria", ativo }: Props) {
  const selecionar = () => {
    if (disabled) return;
    confirmar();
    onSelect();
  };
  const { ref, focused, focusSelf } = useFocusable({
    focusKey,
    onEnterPress: selecionar,
    onFocus: () => {
      tocar("mover");
      ref.current?.scrollIntoView({ block: "nearest", inline: "nearest", behavior: "smooth" });
    },
  });

  const classes = ["action", estilo, ativo && "ativo", focused && "focused"].filter(Boolean).join(" ");

  return (
    <button
      ref={ref}
      type="button"
      tabIndex={-1}
      className={classes}
      aria-disabled={disabled}
      aria-pressed={ativo}
      onMouseEnter={() => focusSelf()}
      onClick={selecionar}
    >
      {icon}
      <span>{label}</span>
    </button>
  );
}
