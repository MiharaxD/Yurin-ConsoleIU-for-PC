import { useLayoutEffect, type ReactNode } from "react";
import { useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { confirmar, tocar } from "../feedback/sons";
import { useOpcoesDoItem, type ItemComOpcoes } from "../navigation/opcoes";

type Props = {
  focusKey: string;
  /** Nome acessível e título mostrado ao lado quando selecionado. */
  titulo: string;
  /** Linha de metadados ao lado do título (origem, tempo de jogo). */
  meta?: string;
  /** Arte quadrada (ícone ou capa recortada); sem ela, `fundo` pinta o ladrilho. */
  imagem?: string | null;
  fundo?: string;
  /** Conteúdo no lugar da arte (ex.: ícone de "Ver biblioteca"). */
  children?: ReactNode;
  /** Selecionado: maior e com título ao lado; continua assim enquanto o foco desce para o hub. */
  selecionado: boolean;
  esmaecido?: boolean;
  onFocus: (elemento: HTMLElement) => void;
  onSelect: () => void;
  opcoes?: () => ItemComOpcoes;
  /** Desvia uma seta (devolver `false` consome a seta). */
  onArrowPress?: (direcao: string) => boolean;
};

// Ladrilho da fileira principal do Início: quadrado pequeno; o selecionado cresce e mostra título e metadados.
export function GameTile({ focusKey, titulo, meta, imagem, fundo, children, selecionado, esmaecido, onFocus, onSelect, opcoes, onArrowPress }: Props) {
  const selecionar = () => {
    confirmar();
    onSelect();
  };
  const menu = useOpcoesDoItem(focusKey, opcoes);
  const { ref, focused, focusSelf } = useFocusable({
    focusKey,
    onEnterPress: selecionar,
    onArrowPress,
    onBlur: () => menu.aoSair(),
    onFocus: () => {
      tocar("mover");
      menu.aoFocar();
    },
  });

  // Depois do commit (tamanhos finais), a fileira rola para manter o ladrilho à esquerda.
  useLayoutEffect(() => {
    if (focused && ref.current) onFocus(ref.current);
  }, [focused]);

  const classes = ["ladrilho", selecionado && "selecionado", focused && "focused", esmaecido && "nao-instalado"]
    .filter(Boolean)
    .join(" ");

  return (
    <div className={classes}>
      <button
        ref={ref}
        type="button"
        tabIndex={-1}
        className="ladrilho-arte"
        style={imagem ? undefined : { background: fundo }}
        aria-label={titulo}
        onMouseEnter={() => focusSelf()}
        onClick={selecionar}
        onContextMenu={menu.aoClicarDireito}
      >
        {imagem ? <img src={imagem} alt="" loading="lazy" /> : (children ?? <span className="ladrilho-sigla">{titulo}</span>)}
      </button>
      <div className="ladrilho-info" aria-hidden={!selecionado}>
        <span className="ladrilho-titulo">{titulo}</span>
        {meta && <span className="ladrilho-meta">{meta}</span>}
      </div>
    </div>
  );
}
