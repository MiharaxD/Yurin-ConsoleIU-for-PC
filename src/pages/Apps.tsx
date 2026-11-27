import { useEffect } from "react";
import { useTranslation } from "react-i18next";
import { FocusContext, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { Plus } from "lucide-react";
import { ActionButton } from "../components/ActionButton";
import { GameCard } from "../components/GameCard";
import { Row } from "../components/Row";
import { abrirTela, focarInicial } from "../navigation/telas";
import { ehApp, useBiblioteca } from "../library/store";

// Aba Apps: programas adicionados à mão (não lê o Menu Iniciar), em ordem alfabética.
export function Apps() {
  const { t } = useTranslation();
  const { jogos } = useBiblioteca();
  const apps = jogos.filter(ehApp);
  const { ref, focusKey, focusSelf } = useFocusable({ focusKey: "apps", saveLastFocusedChild: true });

  useEffect(() => {
    focarInicial(focusSelf);
  }, [focusSelf]);

  return (
    <FocusContext.Provider value={focusKey}>
      <section ref={ref} className="page">
        <header className="page-header">
          <div>
            <h1>{t("apps.titulo")}</h1>
            <p>{t("apps.total", { count: apps.length })}</p>
          </div>
          <div className="acoes">
            <ActionButton
              focusKey="apps-adicionar"
              estilo="secundaria"
              label={t("apps.adicionar")}
              icon={<Plus />}
              onSelect={() => abrirTela({ tipo: "jogoManual", app: true })}
            />
          </div>
        </header>

        {apps.length > 0 ? (
          <Row layout="grid">
            {apps.map((app) => (
              <GameCard key={app.id} grupo="apps" jogo={app} formato="poster" />
            ))}
          </Row>
        ) : (
          <div className="empty">
            <h2>{t("apps.vazioTitulo")}</h2>
            <p>{t("apps.vazioTexto")}</p>
          </div>
        )}
      </section>
    </FocusContext.Provider>
  );
}
