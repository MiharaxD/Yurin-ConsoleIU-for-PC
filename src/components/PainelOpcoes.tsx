import { useEffect } from "react";
import { FocusContext, setFocus, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { ActionButton } from "./ActionButton";
import { escolherOpcao, fecharOpcoes, useOpcoesAbertas, type Opcao } from "../navigation/opcoes";
import { interceptarVoltar } from "../navigation/telas";

// Painel lateral com as opções do item focado. Prende o foco; B/Esc ou Menu/Start fecham e devolvem o foco ao item.
export function PainelOpcoes() {
  const aberto = useOpcoesAbertas();
  if (!aberto) return null;
  return <Lista titulo={aberto.titulo} opcoes={aberto.opcoes} />;
}

function Lista({ titulo, opcoes }: { titulo: string; opcoes: Opcao[] }) {
  const { ref, focusKey } = useFocusable({ focusKey: "painel-opcoes", isFocusBoundary: true });

  useEffect(() => {
    setFocus(`opcao:${opcoes[0].id}`);
    return interceptarVoltar(() => (fecharOpcoes(), true));
  }, [opcoes]);

  return (
    <FocusContext.Provider value={focusKey}>
      <div className="painel-opcoes-fundo" onClick={fecharOpcoes} />
      <aside ref={ref} className="painel-opcoes" role="menu" aria-label={titulo}>
        <h2>{titulo}</h2>
        <div className="painel-opcoes-lista">
          {opcoes.map((opcao) => (
            <ActionButton
              key={opcao.id}
              focusKey={`opcao:${opcao.id}`}
              estilo="secundaria"
              label={opcao.rotulo}
              icon={opcao.icone}
              onSelect={() => escolherOpcao(opcao)}
            />
          ))}
        </div>
      </aside>
    </FocusContext.Provider>
  );
}
