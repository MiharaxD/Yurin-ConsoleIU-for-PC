import { useEffect, type ReactNode, type RefObject } from "react";
import { FocusContext, useFocusable } from "@noriginmedia/norigin-spatial-navigation";

type Props = {
  title?: string;
  /** `row` (fileira horizontal) ou `grid` (grade da Biblioteca). */
  layout?: "row" | "grid";
  children: ReactNode;
  /** Classe extra do contêiner (ex.: `fileira-principal`). */
  className?: string;
  /** Recebe o contêiner que rola (ex.: para a fileira principal rolar por conta própria). */
  containerRef?: RefObject<HTMLDivElement | null>;
};

// Grupo de foco: ao voltar para a fileira ou grade, o foco retorna ao último card visitado.
export function Row({ title, layout = "row", children, className, containerRef }: Props) {
  const { ref, focusKey } = useFocusable({ saveLastFocusedChild: true });
  useEffect(() => {
    if (containerRef) containerRef.current = ref.current;
  });

  return (
    <FocusContext.Provider value={focusKey}>
      {title && <h2 className="row-title">{title}</h2>}
      <div ref={ref} className={className ? `${layout} ${className}` : layout}>
        {children}
      </div>
    </FocusContext.Provider>
  );
}
