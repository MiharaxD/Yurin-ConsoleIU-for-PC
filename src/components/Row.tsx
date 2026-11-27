import type { ReactNode } from "react";
import { FocusContext, useFocusable } from "@noriginmedia/norigin-spatial-navigation";

type Props = {
  title?: string;
  /** `row` (fileira horizontal) ou `grid` (grade da Biblioteca). */
  layout?: "row" | "grid";
  children: ReactNode;
};

// Grupo de foco: ao voltar para a fileira ou grade, o foco retorna ao último card visitado.
export function Row({ title, layout = "row", children }: Props) {
  const { ref, focusKey } = useFocusable({ saveLastFocusedChild: true });

  return (
    <FocusContext.Provider value={focusKey}>
      {title && <h2 className="row-title">{title}</h2>}
      <div ref={ref} className={layout}>
        {children}
      </div>
    </FocusContext.Provider>
  );
}
