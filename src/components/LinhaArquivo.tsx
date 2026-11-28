import type { ReactNode } from "react";
import { useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { Ellipsis } from "lucide-react";
import { confirmar, tocar } from "../feedback/sons";
import { useOpcoesDoItem } from "../navigation/opcoes";

type Props = {
  focusKey: string;
  icone: ReactNode;
  nome: string;
  detalhe?: string;
  /** Item recortado esperando "Colar aqui". */
  apagado?: boolean;
  onSelect: () => void;
  /** Botão de opções à direita (e clique direito na linha). */
  onOpcoes?: () => void;
  rotuloOpcoes?: string;
};

function aoFocar(elemento: HTMLElement | null) {
  tocar("mover");
  elemento?.scrollIntoView({ block: "nearest", behavior: "smooth" });
}

function BotaoOpcoes({ rotulo, onSelect }: { rotulo?: string; onSelect: () => void }) {
  const selecionar = () => {
    confirmar();
    onSelect();
  };
  const { ref, focused, focusSelf } = useFocusable({ onEnterPress: selecionar, onFocus: () => aoFocar(ref.current) });
  return (
    <button
      ref={ref}
      type="button"
      tabIndex={-1}
      aria-label={rotulo}
      title={rotulo}
      className={focused ? "arquivo-opcoes focused" : "arquivo-opcoes"}
      onMouseEnter={() => focusSelf()}
      onClick={selecionar}
    >
      <Ellipsis />
    </button>
  );
}

// Linha da aba Arquivos: ícone, nome e detalhe (tamanho, data); opcionalmente um botão de opções ao lado.
export function LinhaArquivo({ focusKey, icone, nome, detalhe, apagado, onSelect, onOpcoes, rotuloOpcoes }: Props) {
  const selecionar = () => {
    confirmar();
    onSelect();
  };
  // Menu/Start, F2 e o clique direito abrem o mesmo painel do botão "…".
  const menu = useOpcoesDoItem(focusKey, onOpcoes && (() => ({ titulo: nome, abrir: onOpcoes })));
  const { ref, focused, focusSelf } = useFocusable({
    focusKey,
    onEnterPress: selecionar,
    onBlur: () => menu.aoSair(),
    onFocus: () => {
      menu.aoFocar();
      aoFocar(ref.current);
    },
  });
  const classes = ["arquivo", focused && "focused", apagado && "apagado"].filter(Boolean).join(" ");

  return (
    <div className="arquivo-linha">
      <button
        ref={ref}
        type="button"
        tabIndex={-1}
        className={classes}
        onMouseEnter={() => focusSelf()}
        onClick={selecionar}
        onContextMenu={(evento) => {
          if (!onOpcoes) return;
          focusSelf();
          menu.aoClicarDireito(evento);
        }}
      >
        {icone}
        <span className="arquivo-nome">{nome}</span>
        {detalhe && <span className="arquivo-detalhe">{detalhe}</span>}
      </button>
      {onOpcoes && <BotaoOpcoes rotulo={rotuloOpcoes} onSelect={onOpcoes} />}
    </div>
  );
}
