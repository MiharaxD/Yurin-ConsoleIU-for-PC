import type { ReactNode } from "react";
import { useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { confirmar, recusar, tocar } from "../feedback/sons";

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
  /** Só o ícone (ex.: "…"); `label` vira o nome acessível. */
  soIcone?: boolean;
  /** Desvia uma seta (devolver `false` consome a seta, como no useFocusable). */
  onArrowPress?: (direcao: string) => boolean;
};

// Botão em pílula. Mesmo foco dos cards.
export function ActionButton({ label, icon, onSelect, focusKey, disabled, estilo = "primaria", ativo, soIcone, onArrowPress }: Props) {
  const selecionar = () => {
    if (disabled) {
      recusar();
      return;
    }
    confirmar();
    onSelect();
  };
  const { ref, focused, focusSelf } = useFocusable({
    focusKey,
    onEnterPress: selecionar,
    onArrowPress,
    onFocus: () => {
      tocar("mover");
      ref.current?.scrollIntoView({ block: "nearest", inline: "nearest", behavior: "smooth" });
    },
  });

  const classes = ["action", estilo, ativo && "ativo", soIcone && "icone", focused && "focused"].filter(Boolean).join(" ");

  return (
    <button
      ref={ref}
      type="button"
      tabIndex={-1}
      className={classes}
      aria-disabled={disabled}
      aria-pressed={ativo}
      aria-label={soIcone ? label : undefined}
      title={soIcone ? label : undefined}
      onMouseEnter={() => focusSelf()}
      onClick={selecionar}
    >
      {icon}
      {!soIcone && <span>{label}</span>}
    </button>
  );
}
