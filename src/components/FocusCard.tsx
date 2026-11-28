import type { CSSProperties, ReactNode } from "react";
import { useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { confirmar, tocar } from "../feedback/sons";
import { useOpcoesDoItem, type ItemComOpcoes } from "../navigation/opcoes";

type Props = {
  label: string;
  icon?: ReactNode;
  onSelect: () => void;
  /** Chamado ao ganhar foco (ex.: trocar o fundo pela arte do jogo). */
  onFocus?: () => void;
  /** Classes extras além de `card` (ex.: `poster`). */
  variant?: string;
  style?: CSSProperties;
  focusKey?: string;
  /** Conteúdo próprio no lugar de ícone + rótulo; `label` continua como nome acessível. */
  children?: ReactNode;
  /** Opções do item (Menu/Start, F2 ou clique direito). */
  opcoes?: () => ItemComOpcoes;
};

// Card navegável por controle, teclado (setas + Enter) e mouse (passar por cima foca, clique seleciona).
// Ao ganhar foco, rola a fileira ou a grade até ele ficar visível.
export function FocusCard({ label, icon, onSelect, onFocus, variant, style, focusKey, children, opcoes }: Props) {
  const selecionar = () => {
    confirmar();
    onSelect();
  };
  const { ref, focused, focusSelf, focusKey: chave } = useFocusable({
    focusKey,
    onEnterPress: selecionar,
    onBlur: () => menu.aoSair(),
    onFocus: () => {
      tocar("mover");
      menu.aoFocar();
      onFocus?.();
      ref.current?.scrollIntoView({ block: "nearest", inline: "nearest", behavior: "smooth" });
    },
  });

  const menu = useOpcoesDoItem(chave, opcoes);
  const classes = ["card", variant, focused && "focused"].filter(Boolean).join(" ");

  return (
    <button
      ref={ref}
      type="button"
      tabIndex={-1}
      className={classes}
      style={style}
      aria-label={children ? label : undefined}
      onMouseEnter={() => focusSelf()}
      onClick={selecionar}
      onContextMenu={menu.aoClicarDireito}
    >
      {children ?? (
        <>
          {icon}
          <span>{label}</span>
        </>
      )}
    </button>
  );
}
